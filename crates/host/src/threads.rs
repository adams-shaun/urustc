//! Threads for the parts of one compilation that can run side by side.
//!
//! A build that runs many compilers hands out the processors as tokens of
//! GNU make's job server, which Cargo speaks too. A process owns one token
//! from its start; [`crew`] takes one more for each further thread, never
//! waits for one, and returns each as its thread ends. Without a job server
//! the machine's processors are the measure.

use crate::static_destructors;
#[cfg(any(test, all(target_os = "wasi", feature = "wasi-threads")))]
use std::any::Any;
#[cfg(any(test, all(target_os = "wasi", feature = "wasi-threads")))]
use std::cell::Cell;
#[cfg(all(target_os = "wasi", feature = "wasi-threads"))]
use std::marker::PhantomData;
#[cfg(any(test, all(target_os = "wasi", feature = "wasi-threads")))]
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::Mutex;
#[cfg(all(target_os = "wasi", feature = "wasi-threads"))]
use std::sync::OnceLock;
#[cfg(not(all(target_os = "wasi", feature = "wasi-threads")))]
use std::sync::atomic::AtomicU64;
use std::sync::atomic::{AtomicUsize, Ordering};
#[cfg(any(test, all(target_os = "wasi", feature = "wasi-threads")))]
use std::sync::{Condvar, PoisonError};
#[cfg(not(all(target_os = "wasi", feature = "wasi-threads")))]
use std::thread::Scope;

/// The most threads one compilation takes. The largest programs measured
/// gain nothing from more, which other compilers of the build can use.
const MOST: usize = 16;

/// A worker's stack, as large as the one the compilers give themselves:
/// passes recurse over the program's nesting. Only touched pages cost on
/// native hosts; on WASI linear memory is committed eagerly, so workers use
/// a smaller stack that still covers the WASI recursion budget.
const STACK: usize = if cfg!(target_os = "wasi") {
    8 << 20
} else {
    256 << 20
};

/// Whether this host has threads. A single-threaded WASI command does not,
/// and never tries to start one, whatever count it is asked for; a WASI
/// build with `wasi-threads` (`wasm32-wasip1-threads`) maps workers onto host
/// threads or browser Web Workers.
const STARTS_THREADS: bool = cfg!(any(not(target_os = "wasi"), feature = "wasi-threads"));

/// How many threads a compilation may use at once, its own included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Threads {
    most: u16,
    /// Whether each further thread needs the build's leave.
    asks: bool,
    /// Whether to use them however little there is to do.
    exact: bool,
}

impl Threads {
    /// The caller's thread alone.
    pub const ONE: Self = Self {
        most: 1,
        asks: false,
        exact: false,
    };

    /// `count` threads, whatever else the machine does and even where they
    /// do not pay.
    pub const fn exactly(count: u16) -> Self {
        if count < 2 || !STARTS_THREADS {
            return Self::ONE;
        }
        Self {
            most: count,
            asks: false,
            exact: true,
        }
    }

    /// Up to `count` threads, still respecting [`Threads::for_load`] so small
    /// phases stay on the calling thread.
    pub const fn up_to(count: u16) -> Self {
        if count < 2 || !STARTS_THREADS {
            return Self::ONE;
        }
        Self {
            most: count,
            asks: false,
            exact: false,
        }
    }

    /// What the build can spare: the job server's free tokens, or the
    /// machine's processors where there is no job server.
    pub fn spare() -> Self {
        if !STARTS_THREADS {
            return Self::ONE;
        }
        #[cfg(all(target_os = "wasi", feature = "wasi-threads"))]
        {
            let machine = std::thread::available_parallelism().map_or(1, usize::from);
            Self::up_to(machine.min(MOST) as u16)
        }
        #[cfg(not(all(target_os = "wasi", feature = "wasi-threads")))]
        {
            let machine = std::thread::available_parallelism().map_or(1, usize::from);
            let machine = machine.min(MOST);
            let (most, asks) = match job_server::found() {
                job_server::Found::Server(_) => (machine, true),
                job_server::Found::Closed => (1, false),
                job_server::Found::None => (machine, false),
            };
            Self {
                most: most as u16,
                asks,
                exact: false,
            }
        }
    }

    /// The threads for work of the size `load`, of which a thread should
    /// have `each` to be worth its start.
    pub fn for_load(self, load: usize, each: usize) -> Self {
        if self.exact {
            return self;
        }
        match self.most().min(load / each) {
            0 | 1 => Self::ONE,
            most => Self {
                most: most as u16,
                ..self
            },
        }
    }

    /// The most threads there may be.
    pub fn most(self) -> usize {
        usize::from(self.most)
    }
}

impl Default for Threads {
    fn default() -> Self {
        Self::ONE
    }
}

/// The threads that help the caller of [`crew`].
#[cfg(not(all(target_os = "wasi", feature = "wasi-threads")))]
pub struct Crew<'scope, 'env> {
    scope: &'scope Scope<'scope, 'env>,
    work: &'env (dyn Fn() + Sync),
    threads: Threads,
    /// Threads yet to start.
    open: AtomicUsize,
    started: AtomicUsize,
    /// Earliest timestamp (ns) at which `grow` may poll the job server after a miss.
    next_poll_ns: AtomicU64,
}

#[cfg(not(all(target_os = "wasi", feature = "wasi-threads")))]
impl Crew<'_, '_> {
    /// Whether this crew still wants more workers from the job server.
    pub fn wants_tokens(&self) -> bool {
        self.threads.asks && self.open.load(Ordering::Relaxed) != 0
    }

    /// Starts every worker still wanted that the build has a token for.
    /// Cheap once all run; a build that is busy at first has tokens later.
    pub fn grow(&self) {
        if self.open.load(Ordering::Relaxed) == 0 {
            return;
        }
        if self.threads.asks {
            let now = crate::host_metrics::steady_now() as u64;
            let next = self.next_poll_ns.load(Ordering::Relaxed);
            if now < next {
                return;
            }
        }
        while self.open.load(Ordering::Relaxed) != 0 {
            let token = if self.threads.asks {
                match job_server::take() {
                    None => {
                        let now = crate::host_metrics::steady_now() as u64;
                        self.next_poll_ns
                            .store(now.saturating_add(2_000_000), Ordering::Relaxed);
                        return;
                    }
                    token => token,
                }
            } else {
                None
            };
            // The token's owner moves into the worker, or is dropped here
            // with the closure when no thread can start.
            let work = self.work;
            let started =
                std::thread::Builder::new()
                    .stack_size(STACK)
                    .spawn_scoped(self.scope, move || {
                        let _token = token;
                        // The thread's own storage goes back to its lists.
                        seated(&|| static_destructors::on_worker(work));
                    });
            if started.is_err() {
                self.open.store(0, Ordering::Relaxed);
                return;
            }
            self.open.fetch_sub(1, Ordering::Relaxed);
            self.started.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// The threads that help the caller of [`crew`] on WASI with `wasi-threads`,
/// backed by a persistent in-Wasm worker pool so each Web Worker is spawned
/// at most once per invocation and woken via Wasm atomic notify.
#[cfg(all(target_os = "wasi", feature = "wasi-threads"))]
pub struct Crew<'scope, 'env> {
    handle: pool::CrewHandle<'scope>,
    _env: PhantomData<&'env (dyn Fn() + Sync)>,
}

#[cfg(all(target_os = "wasi", feature = "wasi-threads"))]
impl Crew<'_, '_> {
    /// WASI builds do not use a POSIX job server.
    pub fn wants_tokens(&self) -> bool {
        false
    }

    /// Ensures the persistent worker pool has enough helpers (when called on
    /// the lead thread) and wakes workers for this crew's work.
    pub fn grow(&self) {
        self.handle.grow();
    }
}

/// Runs `lead` on this thread while up to `helpers` others run `work`, as
/// far as `threads` allows. `lead` starts them with [`Crew::grow`]. Returns
/// once all have finished; a worker's panic goes on here.
///
/// The passes keep scratch tables for the life of their thread, and which
/// functions a thread gets, after which others, differs from run to run. So
/// a function's result must never depend on what an earlier one has left in
/// a reused table, not even on its length or its capacity.
#[cfg(not(all(target_os = "wasi", feature = "wasi-threads")))]
pub fn crew<R>(
    threads: Threads,
    helpers: usize,
    work: &(dyn Fn() + Sync),
    lead: impl FnOnce(&Crew) -> R,
) -> R {
    std::thread::scope(|scope| {
        lead(&Crew {
            scope,
            work,
            threads,
            open: AtomicUsize::new(helpers.min(threads.most() - 1)),
            started: AtomicUsize::new(0),
            next_poll_ns: AtomicU64::new(0),
        })
    })
}

#[cfg(all(target_os = "wasi", feature = "wasi-threads"))]
pub fn crew<R>(
    threads: Threads,
    helpers: usize,
    work: &(dyn Fn() + Sync),
    lead: impl FnOnce(&Crew) -> R,
) -> R {
    pool::global().crew(threads, helpers, work, |handle| {
        lead(&Crew {
            handle,
            _env: PhantomData,
        })
    })
}

/// Shuts down and joins any persistent worker threads before process exit.
/// No-op on hosts that use per-phase scoped OS threads.
pub fn shutdown() {
    #[cfg(all(target_os = "wasi", feature = "wasi-threads"))]
    pool::global().shutdown();
}

/// Runs `lead` on this thread and `side` on one of its own meanwhile, or
/// after it if no thread can start. An error of `lead` is the result, and
/// `side` does not begin after one.
pub fn beside<A: Send, B, E>(
    threads: Threads,
    side: impl FnOnce() -> A + Send,
    lead: impl FnOnce() -> Result<B, E>,
) -> Result<(A, B), E> {
    const WHOLE: &str = "a panic goes on where the threads end";
    let side = Mutex::new(Some(side));
    let made = Mutex::new(None);
    let work = || {
        let side = side.lock().expect(WHOLE).take();
        if let Some(side) = side {
            let result = side();
            *made.lock().expect(WHOLE) = Some(result);
        }
    };
    let led = crew(threads, 1, &work, |crew| {
        crew.grow();
        let led = lead()?;
        // If no helper started or none claimed `side` before `lead` returned,
        // run it directly here; otherwise `side` was already taken and this is
        // a no-op before `crew` joins the helper.
        work();
        Ok(led)
    })?;
    let made = made.into_inner().expect(WHOLE);
    Ok((made.expect("one of the threads ran it"), led))
}

/// Runs a worker with the compiler's own allocator where the process uses it.
#[cfg(any(
    all(target_os = "linux", target_pointer_width = "64"),
    all(target_arch = "wasm32", target_os = "wasi", feature = "wasi-threads")
))]
fn seated(work: &(dyn Fn() + Sync)) {
    crate::thread_arena::on_worker(work);
}

#[cfg(not(any(
    all(target_os = "linux", target_pointer_width = "64"),
    all(target_arch = "wasm32", target_os = "wasi", feature = "wasi-threads")
)))]
fn seated(work: &(dyn Fn() + Sync)) {
    work();
}

/// Persistent in-process worker pool designed for `wasm32-wasip1-threads`
/// browser Web Workers (and unit-tested on native hosts):
///
/// - Each helper Web Worker is spawned via `wasi:thread-spawn` at most once
///   per compiler invocation (strictly from the lead thread, which owns the
///   browser `MessageChannel` ports), eliminating per-phase stack allocation,
///   JS dispatch latency, and `pool.js` slot-reuse races.
/// - Workers stay seated in `thread_arena` and keep `static_destructors`
///   scratch pools warm until [`Pool::shutdown`] joins them before exit.
/// - Nested crews (such as `beside` running codegen on a helper while the lead
///   publishes metadata) dispatch directly through the same shared-memory
///   queue without nested `wasi:thread-spawn` calls, and a waiting caller at a
///   shallower depth helps drain deeper nested tasks as soon as its own lead
///   work finishes.
#[cfg(any(test, all(target_os = "wasi", feature = "wasi-threads")))]
mod pool {
    #[cfg(all(target_os = "wasi", feature = "wasi-threads"))]
    use super::OnceLock;
    use super::{
        Any, AssertUnwindSafe, AtomicUsize, Cell, Condvar, Mutex, Ordering, PoisonError, STACK,
        Threads, catch_unwind, resume_unwind, seated, static_destructors,
    };
    use std::thread::JoinHandle;

    #[derive(Clone, Copy)]
    struct ErasedWork(*const (dyn Fn() + Sync + 'static));

    // SAFETY: `ErasedWork` points to a `Sync` closure whose owner blocks in
    // `TaskGuard::drop` until every worker that claimed this task has returned
    // from invoking it.
    unsafe impl Send for ErasedWork {}
    // SAFETY: the underlying closure is `Sync` and remains live until `finish`
    // observes `active == 0`.
    unsafe impl Sync for ErasedWork {}

    struct Task {
        work: ErasedWork,
        depth: u32,
        /// Unclaimed worker slots for this task.
        remaining: usize,
        /// Workers currently executing `work`.
        active: usize,
        /// First panic captured from a worker running this task.
        panic: Option<Box<dyn Any + Send>>,
    }

    #[derive(Default)]
    struct State {
        tasks: Vec<Option<Task>>,
        spawned: usize,
        capped: bool,
        shutting_down: bool,
        handles: Vec<JoinHandle<()>>,
    }

    pub(super) struct Pool {
        state: Mutex<State>,
        work_ready: Condvar,
        task_done: Condvar,
    }

    thread_local! {
        /// True on pool worker threads (which cannot call `wasi:thread-spawn`
        /// in browser hosts where only the lead worker owns child ports).
        static IN_WORKER: Cell<bool> = const { Cell::new(false) };
        /// Current crew nesting depth on this thread (0 at top level).
        static DEPTH: Cell<u32> = const { Cell::new(0) };
    }

    #[cfg(all(target_os = "wasi", feature = "wasi-threads"))]
    pub(super) fn global() -> &'static Pool {
        static POOL: OnceLock<Pool> = OnceLock::new();
        POOL.get_or_init(Pool::new)
    }

    pub(super) struct CrewHandle<'a> {
        pool: Option<&'a Pool>,
        task_id: usize,
        want: usize,
        pool_target: usize,
        grown: AtomicUsize,
    }

    impl CrewHandle<'_> {
        pub(super) fn grow(&self) {
            let Some(pool) = self.pool else {
                return;
            };
            if self.grown.swap(1, Ordering::Relaxed) != 0 {
                return;
            }
            pool.activate(self.task_id, self.want, self.pool_target);
        }
    }

    impl Pool {
        pub(super) fn new() -> Self {
            Self {
                state: Mutex::new(State::default()),
                work_ready: Condvar::new(),
                task_done: Condvar::new(),
            }
        }

        fn lock(&self) -> std::sync::MutexGuard<'_, State> {
            self.state.lock().unwrap_or_else(PoisonError::into_inner)
        }

        #[cfg(test)]
        pub(super) fn spawned_count(&self) -> usize {
            self.lock().spawned
        }

        pub(super) fn crew<R>(
            &self,
            threads: Threads,
            helpers: usize,
            work: &(dyn Fn() + Sync),
            lead: impl FnOnce(CrewHandle<'_>) -> R,
        ) -> R {
            let pool_target = threads.most().saturating_sub(1);
            let want = helpers.min(pool_target);
            if want == 0 {
                return lead(CrewHandle {
                    pool: None,
                    task_id: 0,
                    want: 0,
                    pool_target: 0,
                    grown: AtomicUsize::new(1),
                });
            }
            let my_depth = DEPTH.get();
            // SAFETY: `TaskGuard::drop` unconditionally waits until every
            // worker executing this task has finished (`active == 0`) and
            // clears `remaining = 0` before returning or unwinding, so `work`
            // strictly outlives every dereference of `erased`.
            let erased = ErasedWork(unsafe {
                std::mem::transmute::<*const (dyn Fn() + Sync), *const (dyn Fn() + Sync + 'static)>(
                    work as *const _,
                )
            });
            let task_id = {
                let mut state = self.lock();
                if state.shutting_down {
                    state.shutting_down = false;
                }
                let task = Task {
                    work: erased,
                    depth: my_depth,
                    remaining: 0,
                    active: 0,
                    panic: None,
                };
                if let Some(slot) = state.tasks.iter().position(Option::is_none) {
                    state.tasks[slot] = Some(task);
                    slot
                } else {
                    let slot = state.tasks.len();
                    state.tasks.push(Some(task));
                    slot
                }
            };
            struct TaskGuard<'a> {
                pool: &'a Pool,
                task_id: usize,
                my_depth: u32,
                panic: Option<Box<dyn Any + Send>>,
            }
            impl Drop for TaskGuard<'_> {
                fn drop(&mut self) {
                    self.panic = self.pool.finish(self.task_id, self.my_depth);
                }
            }
            let guard = TaskGuard {
                pool: self,
                task_id,
                my_depth,
                panic: None,
            };
            let result = lead(CrewHandle {
                pool: Some(self),
                task_id,
                want,
                pool_target,
                grown: AtomicUsize::new(0),
            });
            let worker_panic = {
                let panic = self.finish(task_id, my_depth);
                // Prevent `Drop` from calling `finish` a second time.
                std::mem::forget(guard);
                panic
            };
            if let Some(payload) = worker_panic {
                resume_unwind(payload);
            }
            result
        }

        fn activate(&self, task_id: usize, want: usize, pool_target: usize) {
            let mut to_spawn = 0;
            {
                let state = self.lock();
                if !IN_WORKER.get() && !state.capped && state.spawned < pool_target {
                    to_spawn = pool_target - state.spawned;
                }
            }
            // Spawn outside the lock so workers can start immediately without
            // contending with `wasi:thread-spawn` / `pthread_create`.
            let mut new_handles = Vec::with_capacity(to_spawn);
            let mut failed = false;
            for _ in 0..to_spawn {
                let pool_addr = self as *const Pool as usize;
                let spawned = std::thread::Builder::new()
                    .stack_size(STACK)
                    .spawn(move || {
                        IN_WORKER.set(true);
                        // SAFETY: the pool is static or, in the tests, joins this
                        // thread as it is dropped, so the pointer is valid for the
                        // thread's entire lifetime.
                        let pool = unsafe { &*(pool_addr as *const Pool) };
                        seated(&|| static_destructors::on_worker(|| pool.worker_loop()));
                    });
                match spawned {
                    Ok(handle) => new_handles.push(handle),
                    Err(_) => {
                        failed = true;
                        break;
                    }
                }
            }
            let mut state = self.lock();
            if !new_handles.is_empty() {
                state.spawned += new_handles.len();
                state.handles.extend(new_handles);
            }
            if failed {
                state.capped = true;
            }
            let publish = if IN_WORKER.get() {
                // An inner crew can be helped by remaining idle workers plus
                // any outer waiting caller (e.g. lead after `publish` returns).
                want
            } else {
                want.min(state.spawned)
            };
            if let Some(task) = state.tasks.get_mut(task_id).and_then(Option::as_mut) {
                task.remaining = publish;
            }
            drop(state);
            if publish != 0 {
                self.work_ready.notify_all();
                // Wake any outer waiting caller (e.g. lead waiting on `beside`)
                // so it can immediately help this deeper nested task.
                self.task_done.notify_all();
            }
        }

        fn run_task_slot(&self, task_id: usize, work: ErasedWork, task_depth: u32) {
            let prev_depth = DEPTH.replace(task_depth + 1);
            let outcome = catch_unwind(AssertUnwindSafe(|| {
                // SAFETY: caller incremented `task.active` before releasing the
                // pool lock, and `finish` waits for `active == 0` before
                // releasing the closure's stack frame.
                unsafe { (&*work.0)() };
            }));
            DEPTH.set(prev_depth);
            let mut state = self.lock();
            let mut became_zero = false;
            if let Some(task) = state.tasks.get_mut(task_id).and_then(Option::as_mut) {
                if let Err(payload) = outcome
                    && task.panic.is_none()
                {
                    task.panic = Some(payload);
                }
                task.active -= 1;
                became_zero = task.active == 0;
            }
            drop(state);
            if became_zero {
                self.task_done.notify_all();
            }
        }

        fn worker_loop(&self) {
            loop {
                let claimed = {
                    let mut state = self.lock();
                    loop {
                        // Prefer the deepest ready task so nested inner crews
                        // (e.g. optimization inside `beside`) get full workers.
                        let pick = state
                            .tasks
                            .iter()
                            .enumerate()
                            .filter_map(|(id, slot)| {
                                slot.as_ref()
                                    .filter(|t| t.remaining > 0)
                                    .map(|t| (t.depth, id))
                            })
                            .max_by_key(|&(depth, _)| depth);
                        if let Some((_, id)) = pick {
                            let task = state.tasks[id].as_mut().unwrap();
                            task.remaining -= 1;
                            task.active += 1;
                            break Some((id, task.work, task.depth));
                        }
                        if state.shutting_down {
                            break None;
                        }
                        state = self
                            .work_ready
                            .wait(state)
                            .unwrap_or_else(PoisonError::into_inner);
                    }
                };
                match claimed {
                    Some((id, work, depth)) => self.run_task_slot(id, work, depth),
                    None => return,
                }
            }
        }

        fn finish(&self, task_id: usize, my_depth: u32) -> Option<Box<dyn Any + Send>> {
            let mut state = self.lock();
            if let Some(task) = state.tasks.get_mut(task_id).and_then(Option::as_mut) {
                task.remaining = 0;
            }
            loop {
                let active = state
                    .tasks
                    .get(task_id)
                    .and_then(Option::as_ref)
                    .map_or(0, |t| t.active);
                if active == 0 {
                    let panic = state
                        .tasks
                        .get_mut(task_id)
                        .and_then(Option::take)
                        .and_then(|t| t.panic);
                    return panic;
                }
                // While waiting for our workers to finish, help drain any
                // strictly deeper nested task (`depth > my_depth`). Because
                // depth strictly increases along every help edge, no cycle is
                // possible.
                let nested = state
                    .tasks
                    .iter()
                    .enumerate()
                    .filter_map(|(id, slot)| {
                        slot.as_ref()
                            .filter(|t| id != task_id && t.depth > my_depth && t.remaining > 0)
                            .map(|t| (t.depth, id))
                    })
                    .max_by_key(|&(depth, _)| depth);
                if let Some((_, other_id)) = nested {
                    let other = state.tasks[other_id].as_mut().unwrap();
                    other.remaining -= 1;
                    other.active += 1;
                    let (work, depth) = (other.work, other.depth);
                    drop(state);
                    self.run_task_slot(other_id, work, depth);
                    state = self.lock();
                    continue;
                }
                state = self
                    .task_done
                    .wait(state)
                    .unwrap_or_else(PoisonError::into_inner);
            }
        }

        pub(super) fn shutdown(&self) {
            let handles = {
                let mut state = self.lock();
                state.shutting_down = true;
                state.spawned = 0;
                state.capped = false;
                std::mem::take(&mut state.handles)
            };
            self.work_ready.notify_all();
            for handle in handles {
                let _ = handle.join();
            }
        }
    }

    /// The workers hold a pointer to the pool, so they end before it does.
    impl Drop for Pool {
        fn drop(&mut self) {
            self.shutdown();
        }
    }
}

/// The job server of the build this process is part of.
#[cfg(not(all(target_os = "wasi", feature = "wasi-threads")))]
mod job_server {
    use std::ffi::OsString;
    use std::sync::OnceLock;

    pub(super) enum Found {
        /// No build says how many jobs run.
        None,
        /// A build runs jobs side by side but lent this process none.
        Closed,
        Server(Server),
    }

    /// The token that lets one thread run, returned when it is dropped.
    pub(super) struct Token(u8);

    impl Drop for Token {
        fn drop(&mut self) {
            if let Found::Server(server) = found() {
                server.give(self.0);
            }
        }
    }

    pub(super) fn found() -> &'static Found {
        static FOUND: OnceLock<Found> = OnceLock::new();
        FOUND.get_or_init(|| {
            ["CARGO_MAKEFLAGS", "MAKEFLAGS", "MFLAGS"]
                .into_iter()
                .filter_map(std::env::var_os)
                .find_map(|flags: OsString| address(flags.to_str()?).map(open))
                .unwrap_or(Found::None)
        })
    }

    /// A free token, if there is one now.
    pub(super) fn take() -> Option<Token> {
        match found() {
            Found::Server(server) => server.take().map(Token),
            _ => None,
        }
    }

    /// Where make's flags say the job server is; the last word counts.
    pub(super) fn address(flags: &str) -> Option<&str> {
        flags
            .split_ascii_whitespace()
            .filter_map(|flag| {
                flag.strip_prefix("--jobserver-auth=")
                    .or_else(|| flag.strip_prefix("--jobserver-fds="))
            })
            .next_back()
    }

    fn open(address: &str) -> Found {
        Server::open(address).map_or(Found::Closed, Found::Server)
    }

    #[cfg(target_os = "linux")]
    pub(super) use pipe::Server;

    #[cfg(target_os = "linux")]
    mod pipe {
        use std::fs::{File, OpenOptions};
        use std::io::{Read, Write};
        use std::os::unix::fs::{FileTypeExt, OpenOptionsExt};

        const O_NONBLOCK: i32 = 0o4000;

        pub(in super::super) struct Server {
            read: File,
            write: File,
        }

        impl Server {
            /// `fifo:PATH`, or the two descriptors `R,W` of a pipe. Either
            /// is opened anew: only a description of our own may be set not
            /// to block, since the build's other processes share theirs.
            pub(super) fn open(address: &str) -> Option<Self> {
                let (read, write) = match address.strip_prefix("fifo:") {
                    Some(path) => (path.to_owned(), path.to_owned()),
                    None => {
                        let (read, write) = address.split_once(',')?;
                        let path = |descriptor: &str| {
                            let descriptor: u32 = descriptor.parse().ok()?;
                            Some(format!("/proc/self/fd/{descriptor}"))
                        };
                        (path(read)?, path(write)?)
                    }
                };
                let open = |path: &str, options: &mut OpenOptions| {
                    let is_pipe = std::fs::metadata(path).ok()?.file_type().is_fifo();
                    is_pipe
                        .then(|| options.custom_flags(O_NONBLOCK).open(path).ok())
                        .flatten()
                };
                Some(Self {
                    read: open(&read, OpenOptions::new().read(true))?,
                    write: open(&write, OpenOptions::new().write(true))?,
                })
            }

            pub(super) fn take(&self) -> Option<u8> {
                let mut token = [0];
                matches!((&self.read).read(&mut token), Ok(1)).then_some(token[0])
            }

            pub(super) fn give(&self, token: u8) {
                // The pipe held this byte before, so it has room; a server
                // that is gone needs it no more.
                let _ = (&self.write).write_all(&[token]);
            }
        }
    }

    /// Elsewhere a build's tokens are out of reach: none is taken.
    #[cfg(not(target_os = "linux"))]
    pub(super) struct Server(std::convert::Infallible);

    #[cfg(not(target_os = "linux"))]
    impl Server {
        fn open(_: &str) -> Option<Self> {
            None
        }
        fn take(&self) -> Option<u8> {
            match self.0 {}
        }
        fn give(&self, _: u8) {
            match self.0 {}
        }
    }

    #[cfg(all(test, target_os = "linux", not(miri)))]
    mod tests {
        use super::{Server, address};
        use std::io::pipe;
        use std::os::fd::AsRawFd;

        #[test]
        fn the_last_address_counts() {
            let flags = "-j --jobserver-fds=3,4 --jobserver-auth=5,6 -- X=1";
            assert_eq!(address(flags), Some("5,6"));
            assert_eq!(address(" -j8 --jobserver-auth=fifo:/a"), Some("fifo:/a"));
            assert_eq!(address("w -k"), None);
        }

        #[test]
        fn tokens_are_taken_without_waiting_and_returned() {
            let (read, write) = pipe().unwrap();
            let both = format!("{},{}", read.as_raw_fd(), write.as_raw_fd());
            let server = Server::open(&both).unwrap();
            assert_eq!(server.take(), None);
            server.give(b'x');
            server.give(b'y');
            assert_eq!(server.take(), Some(b'x'));
            assert_eq!(server.take(), Some(b'y'));
            assert_eq!(server.take(), None);
            assert!(Server::open("-2,-2").is_none());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Threads, beside, crew};
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn a_crew_ends_before_its_caller_goes_on() {
        let runs = AtomicUsize::new(0);
        let work = || {
            runs.fetch_add(1, Ordering::Relaxed);
        };
        crew(Threads::exactly(4), 8, &work, |crew| crew.grow());
        assert_eq!(runs.load(Ordering::Relaxed), 3);
        crew(Threads::ONE, 8, &work, |crew| crew.grow());
        assert_eq!(runs.load(Ordering::Relaxed), 3);
    }

    #[test]
    fn what_runs_beside_the_caller_comes_after_it_on_one_thread() {
        let order = Mutex::new(Vec::new());
        let note = |what| order.lock().unwrap().push(what);
        let lead = |result: Result<(), ()>| {
            note("lead");
            result
        };
        let made = beside(Threads::ONE, || note("side"), || lead(Ok(())));
        assert_eq!(made, Ok(((), ())));
        assert_eq!(*order.lock().unwrap(), ["lead", "side"]);
        // Nothing needs the other's result after an error.
        let made = beside(Threads::ONE, || note("side"), || lead(Err(())));
        assert_eq!(made, Err(()));
        assert_eq!(*order.lock().unwrap(), ["lead", "side", "lead"]);
    }

    #[test]
    fn the_caller_leads_what_runs_at_the_same_time() {
        // Each waits for the other.
        let both = std::sync::Barrier::new(2);
        let here = std::thread::current().id();
        let run = |answer| {
            both.wait();
            (answer, std::thread::current().id() == here)
        };
        let lead = |fails| match fails {
            false => Ok(run(2)),
            true => Err(run(2)),
        };
        let made = beside(Threads::exactly(2), || run(1), || lead(false));
        assert_eq!(made, Ok(((1, false), (2, true))));
        let made = beside(Threads::exactly(2), || run(1), || lead(true));
        assert_eq!(made, Err((2, true)));
    }

    #[test]
    fn up_to_respects_load_thresholds() {
        let budget = Threads::up_to(8);
        assert_eq!(budget.most(), 8);
        assert_eq!(budget.for_load(10, 100), Threads::ONE);
        assert_eq!(budget.for_load(250, 100).most(), 2);
        assert_eq!(budget.for_load(10_000, 100).most(), 8);
        assert_eq!(Threads::up_to(1), Threads::ONE);
    }

    #[test]
    #[cfg_attr(miri, ignore = "spawns OS threads with 256 MiB stack")]
    fn persistent_pool_reuses_workers_supports_nested_crews_and_shuts_down() {
        let pool = super::pool::Pool::new();
        // Run 12 consecutive phases with 4 threads; only 3 workers should ever spawn.
        for round in 0..12usize {
            let next = AtomicUsize::new(0);
            let done = AtomicUsize::new(0);
            let work = || {
                while next.fetch_add(1, Ordering::Relaxed) < 64 {
                    done.fetch_add(1, Ordering::Relaxed);
                }
            };
            pool.crew(Threads::exactly(4), 64, &work, |crew| {
                crew.grow();
                work();
            });
            assert_eq!(done.load(Ordering::Relaxed), 64, "round {round}");
            assert_eq!(pool.spawned_count(), 3);
        }

        // Nested crew: outer `beside`-like task runs on a worker while lead
        // finishes quickly and then joins the inner crew via work-helping.
        let inner_threads = Mutex::new(std::collections::HashSet::new());
        let lead_id = std::thread::current().id();
        let outer_barrier = std::sync::Barrier::new(2);
        let inner_barrier = std::sync::Barrier::new(4);
        let outer_work = || {
            outer_barrier.wait();
            let inner_work = || {
                inner_threads
                    .lock()
                    .unwrap()
                    .insert(std::thread::current().id());
                inner_barrier.wait();
            };
            pool.crew(Threads::exactly(4), 3, &inner_work, |crew| {
                crew.grow();
                inner_work();
            });
        };
        pool.crew(Threads::exactly(4), 1, &outer_work, |crew| {
            crew.grow();
            outer_barrier.wait();
            // Returning here lets the waiting lead join `inner_work` (4th barrier participant!).
        });
        let seen = inner_threads.into_inner().unwrap();
        assert_eq!(seen.len(), 4);
        assert!(seen.contains(&lead_id));
        assert_eq!(pool.spawned_count(), 3);

        // Worker panic propagates to the caller and leaves the pool usable.
        let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let barrier = std::sync::Barrier::new(2);
            let boom = || {
                barrier.wait();
                panic!("worker boom");
            };
            pool.crew(Threads::exactly(2), 1, &boom, |crew| {
                crew.grow();
                barrier.wait();
            });
        }));
        assert!(panicked.is_err());

        // Shutdown joins all workers and resets cleanly for reuse.
        pool.shutdown();
        assert_eq!(pool.spawned_count(), 0);
        let ok = AtomicUsize::new(0);
        let barrier = std::sync::Barrier::new(2);
        let work = || {
            ok.fetch_add(1, Ordering::Relaxed);
            barrier.wait();
        };
        pool.crew(Threads::exactly(2), 1, &work, |crew| {
            crew.grow();
            barrier.wait();
        });
        assert_eq!(ok.load(Ordering::Relaxed), 1);
        pool.shutdown();
    }
}
