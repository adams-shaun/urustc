// SPDX-License-Identifier: Apache-2.0
//! Processes, signals, limits, descriptors and folders as Unix has them. WASI's C library
//! declares them too, but no WASI command uses more than the descriptors.
use super::{_exit, ProcessArguments, Timespec, perror};
use std::ffi::{c_char, c_int, c_long, c_void};

#[repr(C)]
pub struct Dirent {
    pub ino: u64,
    pub off: i64,
    pub reclen: u16,
    #[cfg(target_os = "macos")]
    pub namlen: u16,
    pub kind: u8,
    #[cfg(target_os = "macos")]
    pub name: [c_char; 1024],
    #[cfg(not(target_os = "macos"))]
    pub name: [c_char; 256],
}
#[repr(C)]
#[derive(Default)]
pub struct Sigaction {
    pub handler: usize,
    #[cfg(not(target_os = "macos"))]
    pub mask: [u64; 16],
    #[cfg(target_os = "macos")]
    pub mask: u32,
    pub flags: c_int,
    #[cfg(not(target_os = "macos"))]
    pub restorer: usize,
}
pub const SIGCHLD: c_int = if cfg!(target_os = "macos") { 20 } else { 17 };
pub const SIGSTOP: c_int = if cfg!(target_os = "macos") { 17 } else { 19 };
pub const SA_SIGINFO: c_int = if cfg!(target_os = "macos") { 0x40 } else { 4 };
pub const SA_NOCLDSTOP: c_int = if cfg!(target_os = "macos") { 8 } else { 1 };
#[repr(C)]
pub struct Pollfd {
    pub fd: c_int,
    pub events: i16,
    pub revents: i16,
}
#[repr(C)]
pub struct Rlimit {
    pub current: u64,
    pub maximum: u64,
}
#[repr(C)]
#[derive(Default)]
pub struct Rusage {
    pub user: [i64; 2],
    pub system: [i64; 2],
    pub maxrss: i64,
    pub remaining: [i64; 13],
}
const _: () = assert!(std::mem::size_of::<Rlimit>() == 16);
const _: () = assert!(std::mem::size_of::<Rusage>() == 144);
const _: () = assert!(std::mem::offset_of!(Rusage, maxrss) == 32);
#[cfg(not(target_os = "macos"))]
const _: () = assert!(std::mem::size_of::<Dirent>() == 280);
#[cfg(target_os = "macos")]
const _: () = assert!(std::mem::size_of::<Sigaction>() == 16);
#[cfg(target_os = "linux")]
const _: () = assert!(std::mem::size_of::<Sigaction>() == 152);
#[cfg(not(target_os = "macos"))]
const _: () = assert!(std::mem::offset_of!(Sigaction, flags) == 136);

// SAFETY: libc signatures match glibc x86-64. DIR stays opaque. Call sites establish
// pointer and descriptor validity.
unsafe extern "C" {
    pub fn setenv(name: *const c_char, value: *const c_char, replace: c_int) -> c_int;
    pub fn opendir(path: *const c_char) -> *mut c_void;
    pub fn dirfd(dir: *mut c_void) -> c_int;
    #[cfg_attr(
        all(target_os = "macos", target_arch = "x86_64"),
        link_name = "readdir$INODE64"
    )]
    pub fn readdir(dir: *mut c_void) -> *mut Dirent;
    pub fn closedir(dir: *mut c_void) -> c_int;
    pub fn fcntl(fd: c_int, command: c_int, ...) -> c_int;
    pub fn close(fd: c_int) -> c_int;
    pub fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    pub fn dup2(fd: c_int, target: c_int) -> c_int;
    pub fn sigaction(sig: c_int, action: *const Sigaction, old: *mut Sigaction) -> c_int;
    pub fn sigemptyset(mask: *mut [u64; 16]) -> c_int;
    pub fn sigaddset(mask: *mut [u64; 16], sig: c_int) -> c_int;
    pub fn sigprocmask(how: c_int, mask: *const [u64; 16], old: *mut [u64; 16]) -> c_int;
    pub fn pselect(
        n: c_int,
        read: *mut c_void,
        write: *mut c_void,
        error: *mut c_void,
        delay: *const Timespec,
        mask: *const [u64; 16],
    ) -> c_int;
    pub fn pipe(fds: *mut c_int) -> c_int;
    pub fn read(fd: c_int, data: *mut c_void, size: usize) -> isize;
    pub fn write(fd: c_int, data: *const c_void, size: usize) -> isize;
    pub fn getrlimit(resource: c_int, limit: *mut Rlimit) -> c_int;
    pub fn setrlimit(resource: c_int, limit: *const Rlimit) -> c_int;
    pub fn wait4(pid: c_int, status: *mut c_int, options: c_int, usage: *mut Rusage) -> c_int;
    // usage names exclusive, live Rusage storage for this call.
    #[cfg(not(target_os = "wasi"))]
    pub(crate) fn getrusage(who: c_int, usage: *mut Rusage) -> c_int;
    pub fn fork() -> c_int;
    pub fn waitpid(pid: c_int, status: *mut c_int, options: c_int) -> c_int;
    #[cfg(target_os = "linux")]
    pub fn syscall(number: c_long, ...) -> c_long;
    pub fn poll(fds: *mut Pollfd, count: usize, timeout: c_int) -> c_int;
    pub fn execvp(file: *const c_char, argv: *const *const c_char) -> c_int;
}

/// The functions here that take and return only plain values.
mod plain {
    use std::ffi::{c_int, c_long};
    // SAFETY: signatures match the pinned glibc x86-64 ABI; every parameter
    // and result is a plain integer.
    unsafe extern "C" {
        pub fn getpgid(pid: c_int) -> c_int;
        pub fn sysconf(name: c_int) -> c_long;
        pub fn setpgid(pid: c_int, group: c_int) -> c_int;
        pub fn kill(pid: c_int, sig: c_int) -> c_int;
        pub fn usleep(us: u32) -> c_int;
    }
}

#[inline(always)]
pub fn getpgid(pid: c_int) -> c_int {
    // SAFETY: plain-value libc call; see the plain module.
    unsafe { plain::getpgid(pid) }
}

#[inline(always)]
pub fn sysconf(name: c_int) -> c_long {
    #[cfg(target_os = "macos")]
    let name = if name == 30 { 29 } else { name };
    // SAFETY: plain-value libc call; see the plain module.
    unsafe { plain::sysconf(name) }
}

#[inline(always)]
pub fn setpgid(pid: c_int, group: c_int) -> c_int {
    // SAFETY: plain-value libc call; see the plain module.
    unsafe { plain::setpgid(pid, group) }
}

#[inline(always)]
pub fn kill(pid: c_int, sig: c_int) -> c_int {
    // SAFETY: plain-value libc call; see the plain module.
    unsafe { plain::kill(pid, sig) }
}

#[inline(always)]
pub fn usleep(us: u32) -> c_int {
    // SAFETY: plain-value libc call; see the plain module.
    unsafe { plain::usleep(us) }
}

/// waitpid(pid, status, options), with status written when given.
#[inline]
pub fn wait_pid(pid: c_int, status: Option<&mut c_int>, options: c_int) -> c_int {
    let status = status.map_or(std::ptr::null_mut(), std::ptr::from_mut);
    // SAFETY: status is null or an exclusive live c_int for the call.
    unsafe { waitpid(pid, status, options) }
}

/// sigemptyset(mask).
#[inline]
pub fn empty_signal_set(mask: &mut [u64; 16]) -> c_int {
    // SAFETY: mask is an exclusive live sigset_t-sized buffer.
    unsafe { sigemptyset(mask) }
}

/// sigaddset(mask, sig).
#[inline]
pub fn add_signal(mask: &mut [u64; 16], sig: c_int) -> c_int {
    // SAFETY: mask is an exclusive live sigset_t-sized buffer.
    unsafe { sigaddset(mask, sig) }
}

/// sigprocmask(how, mask, old). Changing the signal mask touches no Rust
/// memory beyond the two buffers.
#[inline]
pub fn signal_mask(how: c_int, mask: Option<&[u64; 16]>, old: Option<&mut [u64; 16]>) -> c_int {
    #[cfg(target_os = "macos")]
    let how = how + 1;
    let mask = mask.map_or(std::ptr::null(), std::ptr::from_ref);
    let old = old.map_or(std::ptr::null_mut(), std::ptr::from_mut);
    // SAFETY: mask and old are null or live sigset_t-sized buffers, old
    // exclusive, for the call.
    unsafe { sigprocmask(how, mask, old) }
}

/// An open DIR stream that only close() releases; dropping it leaks the
/// stream, as a C++ DIR* does when an exception skips closedir.
pub struct Directory {
    dir: std::ptr::NonNull<c_void>,
}

impl Directory {
    /// opendir(path); None where opendir returns null.
    #[inline]
    pub fn open(path: &std::ffi::CStr) -> Option<Self> {
        // SAFETY: path is a live terminated string; opendir retains no pointer.
        std::ptr::NonNull::new(unsafe { opendir(path.as_ptr()) }).map(|dir| Self { dir })
    }

    /// readdir(dir): the next entry, valid until the next call or close.
    #[inline]
    pub fn next_entry(&mut self) -> Option<&Dirent> {
        // SAFETY: the stream is open until close consumes self; the
        // exclusive borrow excludes concurrent use. A nonnull entry stays
        // valid until the next readdir or closedir, which the returned
        // borrow of self excludes.
        unsafe { readdir(self.dir.as_ptr()).as_ref() }
    }

    /// dirfd(dir).
    #[inline]
    pub fn descriptor(&self) -> c_int {
        // SAFETY: the stream is open until close consumes self.
        unsafe { dirfd(self.dir.as_ptr()) }
    }

    /// closedir(dir).
    #[inline]
    pub fn close(self) -> c_int {
        // SAFETY: the stream is open, and consuming self ends every use.
        unsafe { closedir(self.dir.as_ptr()) }
    }
}

impl Dirent {
    /// The entry's name, up to its terminator.
    #[inline]
    pub fn name_cstr(&self) -> &std::ffi::CStr {
        // SAFETY: c_char and u8 have the same size and alignment, and the
        // name array is initialized readdir storage borrowed with self.
        let bytes =
            unsafe { std::slice::from_raw_parts(self.name.as_ptr().cast::<u8>(), self.name.len()) };
        std::ffi::CStr::from_bytes_until_nul(bytes).unwrap()
    }
}

/// poll(fds, fds.len(), timeout).
#[inline]
pub fn poll_fds(fds: &mut [Pollfd], timeout: c_int) -> c_int {
    // SAFETY: fds is an exclusive live array of fds.len() pollfd records.
    unsafe { poll(fds.as_mut_ptr(), fds.len(), timeout) }
}

/// wait4(pid, status, options, usage).
#[inline]
pub fn wait_pid_usage(pid: c_int, status: &mut c_int, options: c_int, usage: &mut Rusage) -> c_int {
    // SAFETY: status and usage are exclusive live records for the call.
    unsafe { wait4(pid, status, options, usage) }
}

/// pselect(0, NULL, NULL, NULL, delay, mask): sleep for delay with mask.
#[inline]
pub fn pselect_sleep(delay: &Timespec, mask: &[u64; 16]) -> c_int {
    let null = std::ptr::null_mut();
    // SAFETY: no descriptor sets; delay and mask are live records for the call.
    unsafe { pselect(0, null, null, null, delay, mask) }
}

/// pipe(fds): two new descriptors.
#[inline]
pub fn new_pipe(fds: &mut [c_int; 2]) -> c_int {
    // SAFETY: fds is an exclusive live array of two ints for pipe to fill.
    unsafe { pipe(fds.as_mut_ptr()) }
}

/// The pidfd_open system call (434 on x86-64 Linux): a new descriptor.
#[inline]
pub fn pidfd_open(pid: c_int) -> c_long {
    #[cfg(target_os = "linux")]
    // SAFETY: integer arguments only; the call creates a new descriptor.
    unsafe {
        syscall(434, pid, 0i32)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = pid;
        -1
    }
}

/// open(path, flags, mode): a new descriptor.
#[inline]
pub fn open_path(path_with_nul: &[u8], flags: c_int, mode: u32) -> c_int {
    #[cfg(target_os = "macos")]
    let flags = (flags & !(64 | 512)) | ((flags & 64) << 4) | (flags & 512);
    assert!(path_with_nul.last() == Some(&0));
    // SAFETY: the slice is live and ends in NUL, so open's read of the path
    // stays inside it; mode is passed as the promoted variadic argument.
    unsafe { open(path_with_nul.as_ptr().cast(), flags, mode) }
}

/// getrlimit(resource, limit).
#[inline]
pub fn get_limit(resource: c_int, limit: &mut Rlimit) -> c_int {
    // SAFETY: limit is an exclusive live rlimit record for the call.
    unsafe { getrlimit(resource, limit) }
}

/// setrlimit(resource, limit).
#[inline]
pub fn set_limit(resource: c_int, limit: &Rlimit) -> c_int {
    // SAFETY: limit is a live rlimit record for the call.
    unsafe { setrlimit(resource, limit) }
}

/// sigaction(sig, NULL, current): read the disposition without changing it.
#[inline]
pub fn query_signal_action(sig: c_int, current: &mut Sigaction) -> c_int {
    // SAFETY: a null new action installs nothing; current is an exclusive
    // live record for libc to fill.
    unsafe { sigaction(sig, std::ptr::null(), current) }
}

fn initialize_mask(action: &mut Sigaction) {
    #[cfg(target_os = "macos")]
    {
        action.mask = 0;
    }
    #[cfg(not(target_os = "macos"))]
    empty_signal_set(&mut action.mask);
}

/// Reset sig to SIG_DFL with an empty mask and no flags, as the C++ does
/// with a zeroed sigaction record, sigemptyset and sigaction.
#[inline]
pub fn default_signal_action(sig: c_int) -> c_int {
    let mut reset = Sigaction::default();
    initialize_mask(&mut reset);
    // SAFETY: SIG_DFL (handler 0) installs no code address; reset is a live
    // initialized record.
    unsafe { sigaction(sig, &reset, std::ptr::null_mut()) }
}

mod directories {
    use std::ffi::{c_char, c_int};
    // SAFETY: pinned glibc signatures. Callers pass live terminated paths;
    // mkdtemp rewrites its template's trailing XXXXXX in place.
    unsafe extern "C" {
        pub fn mkdtemp(template: *mut c_char) -> *mut c_char;
        pub fn rmdir(path: *const c_char) -> c_int;
    }
}

/// rmdir(path).
#[inline]
pub fn remove_directory(path: &std::ffi::CStr) -> c_int {
    // SAFETY: path is a live terminated string; rmdir retains no pointer.
    unsafe { directories::rmdir(path.as_ptr()) }
}

/// mkdtemp(template), with the template held with its terminator in an
/// exclusive byte slice; true where mkdtemp succeeds.
#[inline]
pub fn make_temporary_directory(template_with_nul: &mut [u8]) -> bool {
    assert!(template_with_nul.last() == Some(&0));
    // SAFETY: the slice is exclusive, live and ends in NUL, so mkdtemp's
    // read and in-place rewrite of the template stay inside it.
    !unsafe { directories::mkdtemp(template_with_nul.as_mut_ptr().cast()) }.is_null()
}

/// The host link driver's own terminated argv. All three child operations
/// borrow this storage. The parent retains it through its wait and error path.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub struct ForkExecPlan<'a> {
    argv: Vec<*const c_char>,
    program: &'a std::ffi::CStr,
    slash: Option<usize>,
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
impl<'a> ForkExecPlan<'a> {
    pub fn new<T>(
        command: &'a [T],
        path_prefix: impl Fn(&'a T) -> &'a std::ffi::CStr,
    ) -> Result<Self, std::collections::TryReserveError> {
        let mut argv = Vec::new();
        argv.try_reserve_exact(command.len() + 1)?;
        for arg in command {
            argv.push(path_prefix(arg).as_ptr());
        }
        argv.push(std::ptr::null());
        let program = path_prefix(&command[0]);
        let slash = program.to_bytes().iter().rposition(|&byte| byte == b'/');
        Ok(Self {
            argv,
            program,
            slash,
        })
    }

    /// Return the host PID or the original negative fork failure. The child
    /// never returns into Rust compiler policy.
    pub fn start(&mut self) -> c_int {
        // SAFETY: the compiler starts the child from this synchronous command
        // boundary. The child gets the already initialized private argv and
        // uses only the fixed libc exec and error sequence below. No Rust
        // destructor or callback can run in the child.
        let pid = unsafe { fork() };
        if pid != 0 {
            return pid;
        }
        // SAFETY: the owner has one pointer per live terminated argument and a
        // final null. The first pointer can advance only inside the same
        // terminated first argument. No pointer leaves the child; execvp or
        // _exit ends it before a Rust borrow or an allocation can be retained.
        unsafe {
            execvp(self.argv[0], self.argv.as_ptr());
            if std::io::Error::last_os_error().raw_os_error() == Some(2)
                && let Some(slash) = self.slash
                && slash + 1 < self.program.to_bytes().len()
            {
                self.argv[0] = self.argv[0].add(slash + 1);
                execvp(self.argv[0], self.argv.as_ptr());
            }
            perror(self.argv[0]);
            _exit(127);
        }
    }
}

/// Safe descriptor query `fcntl(fd, F_GETFD)` (command 1 on Linux x86-64).
#[inline]
pub fn fcntl_getfd(fd: c_int) -> c_int {
    // SAFETY: F_GETFD (1) takes no third argument and validates integer `fd`.
    unsafe { fcntl(fd, 1) }
}

/// Safe descriptor flags update `fcntl(fd, F_SETFD, flags)` (command 2).
#[inline]
pub fn fcntl_setfd(fd: c_int, flags: c_int) -> c_int {
    // SAFETY: F_SETFD (2) takes one promoted `c_int` flags argument.
    unsafe { fcntl(fd, 2, flags) }
}

/// Safe file status flags update `fcntl(fd, F_SETFL, flags)` (command 4).
#[inline]
pub fn fcntl_setfl(fd: c_int, flags: c_int) -> c_int {
    #[cfg(target_os = "macos")]
    let flags = if flags == 2048 { 4 } else { flags };
    // SAFETY: F_SETFL (4) takes one promoted `c_int` flags argument.
    unsafe { fcntl(fd, 4, flags) }
}

/// Safe `close(fd)` wrapper for integer descriptors owned by the test runner.
#[inline]
pub fn close_fd(fd: c_int) -> c_int {
    // SAFETY: integer descriptor call; kernel validates `fd` and closes once.
    unsafe { close(fd) }
}

/// Safe `dup2(old, new)` wrapper for integer descriptors.
#[inline]
pub fn dup2_fd(old: c_int, new: c_int) -> c_int {
    // SAFETY: integer descriptor call; kernel validates both descriptors.
    unsafe { dup2(old, new) }
}

/// Safe `read(fd, buf)` into an exclusive initialized byte slice.
#[inline]
pub fn read_fd(fd: c_int, buf: &mut [u8]) -> isize {
    // SAFETY: `buf` is an exclusive live writable slice of `buf.len()` bytes.
    unsafe { read(fd, buf.as_mut_ptr().cast(), buf.len()) }
}

/// Safe `write(fd, buf)` from a readable byte slice.
#[inline]
pub fn write_fd(fd: c_int, buf: &[u8]) -> isize {
    // SAFETY: `buf` is a live readable slice of `buf.len()` bytes.
    unsafe { write(fd, buf.as_ptr().cast(), buf.len()) }
}

/// Install a non-capturing `extern "C" fn(c_int)` signal handler with an empty
/// signal mask and optional saved previous `Sigaction`.
#[inline]
pub fn install_signal_handler(
    sig: c_int,
    handler: extern "C" fn(c_int),
    flags: c_int,
    old: Option<&mut Sigaction>,
) -> c_int {
    let mut action = Sigaction {
        handler: handler as usize,
        flags,
        ..Default::default()
    };
    initialize_mask(&mut action);
    let old_ptr = match old {
        Some(slot) => slot as *mut Sigaction,
        None => std::ptr::null_mut(),
    };
    // SAFETY: `action` is a live initialized `Sigaction` referencing a static
    // `extern "C"` function with no captures; `old_ptr` is null or exclusive.
    unsafe { sigaction(sig, &action, old_ptr) }
}

/// Restore a previously saved `Sigaction` for `sig`.
#[inline]
pub fn restore_signal_action(sig: c_int, prev: &Sigaction) -> c_int {
    // SAFETY: `prev` is a live initialized `Sigaction` previously returned by
    // `sigaction`; libc reads it synchronously during this call.
    unsafe { sigaction(sig, prev, std::ptr::null_mut()) }
}

/// `pselect(0, NULL, NULL, NULL, delay, mask)` with optional signal mask.
#[inline]
pub fn pselect_sleep_opt(delay: &Timespec, mask: Option<&[u64; 16]>) -> c_int {
    let null = std::ptr::null_mut();
    let mask_ptr = match mask {
        Some(m) => m as *const [u64; 16],
        None => std::ptr::null(),
    };
    // SAFETY: no descriptor sets; `delay` is live and `mask_ptr` is null or live.
    unsafe { pselect(0, null, null, null, delay, mask_ptr) }
}

/// Process fork wrapper for the single-threaded test runner boundary.
#[inline]
pub fn fork_process() -> c_int {
    // SAFETY: tool runner is single-threaded at fork boundaries; matches `ForkExecPlan`.
    unsafe { fork() }
}

/// Safe `setenv(key, value, replace)` with NUL-terminated slices.
#[inline]
pub fn set_env_terminated(key_with_nul: &[u8], val_with_nul: &[u8], replace: c_int) -> c_int {
    assert!(key_with_nul.last() == Some(&0));
    assert!(val_with_nul.last() == Some(&0));
    // SAFETY: both slices are live and NUL-terminated; `setenv` copies synchronously.
    unsafe {
        setenv(
            key_with_nul.as_ptr().cast(),
            val_with_nul.as_ptr().cast(),
            replace,
        )
    }
}

/// Run `execvp(argv[0], argv)` followed by `perror(argv[0])` on failure.
#[inline]
pub fn exec_and_perror(argv: &ProcessArguments<'_>) {
    let ptr = argv.exec_argv();
    assert!(!ptr.is_null());
    // SAFETY: `ProcessArguments` guarantees a non-empty live null-terminated
    // pointer array whose first element is a live NUL-terminated string.
    unsafe {
        let first = *ptr;
        assert!(!first.is_null());
        execvp(first, ptr);
        perror(first);
    }
}
