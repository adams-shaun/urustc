//! Tasks that build on one another, tried on several threads and settled in
//! their order.
//!
//! A sequential loop over functions often needs, for one of them, only what
//! it made of a few others. Its tasks then run as soon as those are done,
//! while the result stays that of the loop: every task is *settled* in its
//! turn, one after the other, by whichever thread has the main state. A task
//! that cannot tell its result before its turn says so and is made then.

use crate::compat::threads::{Crew, Threads, crew};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// Which tasks need which: a task may need only earlier ones.
#[derive(Default)]
pub struct Needs {
    /// How many tasks each still waits for.
    missing: Vec<u32>,
    /// The tasks that wait for task `t` are
    /// `waiting[first[t]..first[t + 1]]`.
    first: Vec<u32>,
    waiting: Vec<u32>,
}

impl Needs {
    /// `count` tasks that need nothing.
    pub fn none(count: usize) -> Self {
        Self::new(count, &[])
    }

    /// Bottom-up critical-path weights: each task's own `weight` plus the
    /// maximum critical-path weight of any task that depends on it.
    pub fn critical_path_weights(&self, own: &[u32]) -> Vec<u32> {
        let count = self.missing.len();
        let mut cp = vec![0u32; count];
        for task in (0..count).rev() {
            let mut best = 0u32;
            for at in self.first[task]..self.first[task + 1] {
                let dep = self.waiting[at as usize] as usize;
                best = best.max(cp[dep]);
            }
            cp[task] = own.get(task).copied().unwrap_or(0).saturating_add(best);
        }
        cp
    }

    /// `count` tasks and the pairs of a task and an earlier one it needs. A
    /// pair may occur twice.
    pub fn new(count: usize, pairs: &[(u32, u32)]) -> Self {
        let mut needs = Self {
            missing: vec![0; count],
            first: vec![0; count + 1],
            waiting: vec![0; pairs.len()],
        };
        for &(task, earlier) in pairs {
            debug_assert!(earlier < task);
            needs.missing[task as usize] += 1;
            needs.first[earlier as usize + 1] += 1;
        }
        for at in 0..count {
            needs.first[at + 1] += needs.first[at];
        }
        let mut next = needs.first.clone();
        for &(task, earlier) in pairs {
            let place = &mut next[earlier as usize];
            needs.waiting[*place as usize] = task;
            *place += 1;
        }
        needs
    }
}

/// What a thread is to do next.
pub enum Job<M> {
    /// Try this task, whose needs are met, and say [`Hand::tried`].
    Try(usize),
    /// Settle this task, all earlier ones being settled, and say
    /// [`Hand::settled`]. If `again`, trying it did not do: make it now.
    Settle { task: usize, main: M, again: bool },
}

/// What came of trying a task.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Its result counts, and later tasks may use it.
    Made,
    /// It is to be made in its turn.
    Waits,
    /// It turned out to need this earlier task as well. It is tried again
    /// once that is done.
    Needs(usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Open,
    Tried,
    /// To be made in its turn.
    Waits,
}

struct Flow<M> {
    /// Ready tasks inside `[turn, turn + ahead)`, ordered by `(weight, Reverse(task))`.
    window: BinaryHeap<(u32, Reverse<u32>)>,
    /// Ready tasks at or beyond `turn + ahead`, earliest first.
    deferred: BinaryHeap<Reverse<u32>>,
    /// Per-task priority weight (empty means uniform weight 0 = earliest first).
    weights: Vec<u32>,
    /// Whether `task` is currently waiting in `window` (not yet popped).
    in_window: Vec<bool>,
    /// Number of live (unpopped) tasks in `window`.
    window_live: usize,
    states: Vec<State>,
    needs: Needs,
    /// By task: those tried in vain without it.
    late: BTreeMap<usize, Vec<u32>>,
    /// The first task that is not settled.
    turn: usize,
    /// The main state, unless a thread is settling.
    main: Option<M>,
    /// The threads that wait for a job.
    idle: usize,
    stopped: bool,
}

struct Schedule<M> {
    flow: Mutex<Flow<M>>,
    changed: Condvar,
    /// How far ahead of the turn a task may be tried.
    ahead: usize,
}

impl<M> Schedule<M> {
    fn flow(&self) -> MutexGuard<'_, Flow<M>> {
        self.flow.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn admit_window(&self, flow: &mut Flow<M>) {
        let limit = flow.turn.saturating_add(self.ahead);
        while let Some(&Reverse(task)) = flow.deferred.peek() {
            if (task as usize) < limit {
                flow.deferred.pop();
                let t = task as usize;
                let w = flow.weight(t);
                flow.in_window[t] = true;
                flow.window_live += 1;
                flow.window.push((w, Reverse(task)));
            } else {
                break;
            }
        }
    }

    fn push_ready(&self, flow: &mut Flow<M>, task: u32) {
        let t = task as usize;
        if t < flow.turn.saturating_add(self.ahead) {
            let w = flow.weight(t);
            flow.in_window[t] = true;
            flow.window_live += 1;
            flow.window.push((w, Reverse(task)));
        } else {
            flow.deferred.push(Reverse(task));
        }
    }

    fn pop_ready(&self, flow: &mut Flow<M>) -> Option<usize> {
        if flow.window_live == 0 {
            return None;
        }
        // Always prioritize the current head-of-line `turn` so settling never stalls.
        if flow.turn < flow.in_window.len() && flow.in_window[flow.turn] {
            flow.in_window[flow.turn] = false;
            flow.window_live -= 1;
            return Some(flow.turn);
        }
        while let Some((_, Reverse(task))) = flow.window.pop() {
            let t = task as usize;
            if flow.in_window[t] {
                flow.in_window[t] = false;
                flow.window_live -= 1;
                return Some(t);
            }
        }
        None
    }

    fn has_ready(&self, flow: &Flow<M>) -> bool {
        flow.window_live != 0
    }

    /// Wakes idle threads when jobs are available.
    fn tell(&self, flow: MutexGuard<'_, Flow<M>>) {
        let ready_jobs = usize::from(flow.may_settle()) + flow.window_live;
        let idle = flow.idle;
        drop(flow);
        if idle != 0 && ready_jobs != 0 {
            if idle > 1 && ready_jobs > 1 {
                self.changed.notify_all();
            } else {
                self.changed.notify_one();
            }
        }
    }
}

impl<M> Flow<M> {
    #[inline]
    fn weight(&self, task: usize) -> u32 {
        self.weights.get(task).copied().unwrap_or(0)
    }

    fn may_settle(&self) -> bool {
        let state = self.states.get(self.turn);
        self.main.is_some() && state.is_some_and(|&state| state != State::Open)
    }

    /// Whether later tasks may use this one.
    fn is_done(&self, task: usize) -> bool {
        task < self.turn || self.states[task] == State::Tried
    }

    /// The tasks that need `task` have one need less.
    fn release(&mut self, task: usize, schedule: &Schedule<M>) {
        let late = self.late.remove(&task).unwrap_or_default();
        for next in late {
            schedule.push_ready(self, next);
        }
        for at in self.needs.first[task]..self.needs.first[task + 1] {
            let next = self.needs.waiting[at as usize];
            let missing = &mut self.needs.missing[next as usize];
            *missing -= 1;
            if *missing == 0 {
                schedule.push_ready(self, next);
            }
        }
    }
}

/// A thread's access to the tasks.
pub struct Hand<'a, M> {
    schedule: &'a Schedule<M>,
    /// On the calling thread, those it can still get help from.
    grow: &'a dyn Fn(),
    wants_tokens: &'a dyn Fn() -> bool,
}

impl<M> Hand<'_, M> {
    /// The next job, waiting for one if need be; None once all tasks are
    /// settled or one could not be.
    pub fn next(&self) -> Option<Job<M>> {
        (self.grow)();
        let mut flow = self.schedule.flow();
        loop {
            if flow.stopped || flow.turn == flow.states.len() {
                return None;
            }
            if flow.may_settle()
                && let Some(main) = flow.main.take()
            {
                let job = Job::Settle {
                    task: flow.turn,
                    main,
                    again: flow.states[flow.turn] == State::Waits,
                };
                self.schedule.tell(flow);
                return Some(job);
            }
            if let Some(task) = self.schedule.pop_ready(&mut flow) {
                self.schedule.tell(flow);
                return Some(Job::Try(task));
            }
            flow.idle += 1;
            if (self.wants_tokens)() {
                let (guard, _) = self
                    .schedule
                    .changed
                    .wait_timeout(flow, Duration::from_millis(5))
                    .unwrap_or_else(PoisonError::into_inner);
                flow = guard;
                flow.idle -= 1;
                drop(flow);
                (self.grow)();
                flow = self.schedule.flow();
            } else {
                flow = (self.schedule.changed.wait(flow)).unwrap_or_else(PoisonError::into_inner);
                flow.idle -= 1;
            }
        }
    }

    /// The task was tried.
    pub fn tried(&self, task: usize, outcome: Outcome) {
        let mut flow = self.schedule.flow();
        match outcome {
            Outcome::Made => {
                flow.states[task] = State::Tried;
                flow.release(task, self.schedule);
            }
            Outcome::Waits => flow.states[task] = State::Waits,
            Outcome::Needs(other) if flow.is_done(other) => {
                self.schedule.push_ready(&mut flow, task as u32);
            }
            Outcome::Needs(other) => {
                debug_assert!(other < task);
                flow.late.entry(other).or_default().push(task as u32);
            }
        }
        self.schedule.tell(flow);
    }

    /// Finishes settling `task` and, if the immediately following task is
    /// already ready to settle, keeps `main` on this thread and returns it
    /// directly without bouncing `main` to another core.
    pub fn settled_or_next(&self, task: usize, main: M, done: bool, go_on: bool) -> Option<Job<M>> {
        let mut flow = self.schedule.flow();
        debug_assert!(flow.turn == task);
        if done {
            flow.turn += 1;
            if flow.states[task] == State::Waits {
                flow.release(task, self.schedule);
            }
            self.schedule.admit_window(&mut flow);
        }
        flow.stopped |= !done || !go_on;
        if !flow.stopped && flow.turn < flow.states.len() && flow.states[flow.turn] != State::Open {
            let next_task = flow.turn;
            let again = flow.states[next_task] == State::Waits;
            // Wake idle workers if newly admitted tasks entered the window.
            if flow.idle != 0 && self.schedule.has_ready(&flow) {
                self.schedule.tell(flow);
            }
            return Some(Job::Settle {
                task: next_task,
                main,
                again,
            });
        }
        flow.main = Some(main);
        if flow.stopped || flow.turn == flow.states.len() {
            drop(flow);
            self.schedule.changed.notify_all();
        } else {
            self.schedule.tell(flow);
        }
        None
    }

    /// The task is settled if `done`; else it is the first that is not. No
    /// other job is given out unless the threads shall `go_on`.
    pub fn settled(&self, task: usize, main: M, done: bool, go_on: bool) {
        let mut flow = self.schedule.flow();
        debug_assert!(flow.turn == task);
        flow.main = Some(main);
        if done {
            flow.turn += 1;
            if flow.states[task] == State::Waits {
                flow.release(task, self.schedule);
            }
            self.schedule.admit_window(&mut flow);
        }
        flow.stopped |= !done || !go_on;
        if flow.stopped || flow.turn == flow.states.len() {
            drop(flow);
            self.schedule.changed.notify_all();
        } else {
            self.schedule.tell(flow);
        }
    }
}

/// Ends the schedule for the other threads when one of them panics.
struct End<'a, M>(&'a Schedule<M>);

impl<M> Drop for End<'_, M> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.0.flow().stopped = true;
            self.0.changed.notify_all();
        }
    }
}

/// Runs `work` on up to `threads` threads, this one included, until the
/// tasks are settled in their order or one of them cannot be. No task more
/// than `ahead` after the turn is tried. Returns the main state and the
/// number of tasks that are settled.
pub fn in_turn<M: Send>(
    threads: Threads,
    needs: Needs,
    ahead: usize,
    main: M,
    work: &(dyn Fn(&Hand<'_, M>) + Sync),
) -> (M, usize) {
    in_turn_weighted(threads, needs, Vec::new(), ahead, main, work)
}

/// Like [`in_turn`], but dispatches ready tasks inside the `ahead` window by
/// descending `weights` (while always giving `turn` first priority).
pub fn in_turn_weighted<M: Send>(
    threads: Threads,
    needs: Needs,
    weights: Vec<u32>,
    ahead: usize,
    main: M,
    work: &(dyn Fn(&Hand<'_, M>) + Sync),
) -> (M, usize) {
    let count = needs.missing.len();
    let ahead = ahead.max(1);
    let mut window = BinaryHeap::new();
    let mut deferred = BinaryHeap::new();
    let mut in_window = vec![false; count];
    let mut window_live = 0usize;
    for (task, &missing) in needs.missing.iter().enumerate() {
        if missing == 0 {
            if task < ahead {
                let w = weights.get(task).copied().unwrap_or(0);
                in_window[task] = true;
                window_live += 1;
                window.push((w, Reverse(task as u32)));
            } else {
                deferred.push(Reverse(task as u32));
            }
        }
    }
    let schedule = Schedule {
        flow: Mutex::new(Flow {
            window,
            deferred,
            weights,
            in_window,
            window_live,
            states: vec![State::Open; count],
            needs,
            late: BTreeMap::new(),
            turn: 0,
            main: Some(main),
            idle: 0,
            stopped: false,
        }),
        changed: Condvar::new(),
        ahead,
    };
    let run = |grow: &dyn Fn(), wants_tokens: &dyn Fn() -> bool| {
        let _end = End(&schedule);
        work(&Hand {
            schedule: &schedule,
            grow,
            wants_tokens,
        });
    };
    crew(
        threads,
        count.saturating_sub(1),
        &|| run(&|| {}, &|| false),
        |crew: &Crew| run(&|| crew.grow(), &|| crew.wants_tokens()),
    );
    let flow = schedule.flow.into_inner();
    let flow = flow.unwrap_or_else(PoisonError::into_inner);
    (flow.main.expect("the main state is back"), flow.turn)
}

#[cfg(test)]
mod tests {
    use super::{Job, Needs, Outcome, in_turn};
    use crate::compat::threads::Threads;
    use std::sync::atomic::{AtomicU64, Ordering};

    /// Each task's number is made of those of the tasks it needs, and every
    /// tenth one's also of the sum over all earlier tasks.
    fn run(threads: u16, stop: usize) -> (Vec<u64>, usize) {
        const COUNT: usize = 600;
        let needed = |task: usize| {
            let of = [task / 2, task / 3 + 1, task.wrapping_sub(5)];
            of.into_iter().filter(move |&other| other < task)
        };
        // Every seventh task finds out only when it is tried.
        let mut pairs = Vec::new();
        for task in (0..COUNT).filter(|task| !task.is_multiple_of(7)) {
            pairs.extend(needed(task).map(|other| (task as u32, other as u32)));
        }
        let numbers: Vec<AtomicU64> = (0..COUNT).map(|_| AtomicU64::new(0)).collect();
        let make = |task: usize| {
            let steps = if task.is_multiple_of(50) { 40_000 } else { 100 };
            let start = std::hint::black_box((0..steps).sum::<u64>()) / steps;
            needed(task).fold(start + task as u64, |sum, other| {
                let number = numbers[other].load(Ordering::Relaxed);
                assert!(number != 0, "{task} needs {other}");
                sum.wrapping_mul(31).wrapping_add(number)
            }) | 1
        };
        in_turn(
            Threads::exactly(threads),
            Needs::new(COUNT, &pairs),
            100,
            Vec::new(),
            &|hand| {
                while let Some(job) = hand.next() {
                    match job {
                        Job::Try(task) => {
                            let missing =
                                |&other: &usize| numbers[other].load(Ordering::Relaxed) == 0;
                            let outcome = if task % 10 == 7 {
                                Outcome::Waits
                            } else if let Some(other) = needed(task).find(missing) {
                                assert!(task.is_multiple_of(7));
                                Outcome::Needs(other)
                            } else {
                                numbers[task].store(make(task), Ordering::Relaxed);
                                Outcome::Made
                            };
                            hand.tried(task, outcome);
                        }
                        Job::Settle {
                            task,
                            mut main,
                            again,
                        } => {
                            assert_eq!((main.len(), again), (task, task % 10 == 7));
                            if again {
                                let sum = main.iter().fold(0u64, |sum, n| sum.wrapping_add(*n));
                                numbers[task].store(make(task) ^ (sum << 1), Ordering::Relaxed);
                            }
                            let done = task != stop;
                            if done {
                                main.push(numbers[task].load(Ordering::Relaxed));
                            }
                            hand.settled(task, main, done, true);
                        }
                    }
                }
            },
        )
    }

    #[test]
    fn tasks_settle_in_order_on_any_number_of_threads() {
        let one = run(1, usize::MAX);
        assert_eq!((one.0.len(), one.1), (600, 600));
        for threads in [2, 8] {
            assert_eq!(run(threads, usize::MAX), one);
            assert_eq!(run(threads, 321), (one.0[..321].to_vec(), 321));
        }
    }

    #[test]
    fn weighted_and_sticky_settle_match_single_thread() {
        const COUNT: usize = 400;
        let needed = |task: usize| {
            [task / 2, task.wrapping_sub(3)]
                .into_iter()
                .filter(move |&other| other < task)
        };
        let mut pairs = Vec::new();
        for task in 0..COUNT {
            pairs.extend(needed(task).map(|other| (task as u32, other as u32)));
        }
        let own_weights: Vec<u32> = (0..COUNT)
            .map(|t| {
                if t % 29 == 0 {
                    500
                } else {
                    (t % 17) as u32 + 1
                }
            })
            .collect();
        let run_weighted = |threads: u16, stop: usize| {
            let needs = Needs::new(COUNT, &pairs);
            let cp = needs.critical_path_weights(&own_weights);
            let numbers: Vec<AtomicU64> = (0..COUNT).map(|_| AtomicU64::new(0)).collect();
            super::in_turn_weighted(
                Threads::exactly(threads),
                needs,
                cp,
                64,
                Vec::new(),
                &|hand| {
                    while let Some(job) = hand.next() {
                        match job {
                            Job::Try(task) => {
                                let outcome = if task % 11 == 5 {
                                    Outcome::Waits
                                } else {
                                    let val = needed(task).fold(task as u64 + 1, |acc, o| {
                                        acc.wrapping_mul(13)
                                            .wrapping_add(numbers[o].load(Ordering::Relaxed))
                                    }) | 1;
                                    numbers[task].store(val, Ordering::Relaxed);
                                    Outcome::Made
                                };
                                hand.tried(task, outcome);
                            }
                            Job::Settle {
                                mut task,
                                mut main,
                                mut again,
                            } => loop {
                                assert_eq!((main.len(), again), (task, task % 11 == 5));
                                if again {
                                    let sum = main.iter().fold(0u64, |a, b| a.wrapping_add(*b));
                                    numbers[task].store((sum ^ task as u64) | 1, Ordering::Relaxed);
                                }
                                let done = task != stop;
                                if done {
                                    main.push(numbers[task].load(Ordering::Relaxed));
                                }
                                match hand.settled_or_next(task, main, done, true) {
                                    Some(Job::Settle {
                                        task: nt,
                                        main: nm,
                                        again: na,
                                    }) => {
                                        task = nt;
                                        main = nm;
                                        again = na;
                                    }
                                    _ => break,
                                }
                            },
                        }
                    }
                },
            )
        };
        let one = run_weighted(1, usize::MAX);
        assert_eq!(one.1, COUNT);
        for threads in [2, 8] {
            assert_eq!(run_weighted(threads, usize::MAX), one);
            assert_eq!(run_weighted(threads, 173), (one.0[..173].to_vec(), 173));
        }
    }
}
