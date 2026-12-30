// SPDX-License-Identifier: Apache-2.0
//! Linux, macOS, WASI Preview 1 and Windows host process ABIs. These are host services only; no
//! C++ compiler implementation is linked. Foreign storage is never a Rust reference.
use super::tool_boundary::Arguments;
use std::ffi::{c_char, c_int, c_long, c_void};

/// Windows has none of these. Only the C and C++ tools need them, which do
/// not run there.
#[cfg(not(windows))]
mod posix;
#[cfg(not(windows))]
pub use posix::*;

#[repr(C)]
pub struct Timespec {
    pub sec: i64,
    pub nsec: c_long,
}

// SAFETY: libc signatures match glibc x86-64, with WASI-specific names and
// clock argument where the command entry path uses WASI libc.
// FILE stays opaque. Call sites establish pointer validity.
unsafe extern "C" {
    pub fn strtol(value: *const c_char, end: *mut *mut c_char, base: c_int) -> c_long;
    pub fn getenv(name: *const c_char) -> *mut c_char;
    fn malloc(size: usize) -> *mut c_void;
    pub fn perror(message: *const c_char);
    pub fn fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    pub fn fclose(file: *mut c_void) -> c_int;
    #[cfg_attr(target_os = "linux", link_name = "__isoc23_fscanf")]
    pub fn fscanf(file: *mut c_void, format: *const c_char, ...) -> c_int;
    #[cfg(not(any(target_os = "wasi", windows)))]
    pub fn clock_gettime(clock: c_int, ts: *mut Timespec) -> c_int;
    #[cfg(target_os = "wasi")]
    static _CLOCK_MONOTONIC: u8;
    #[cfg(target_os = "wasi")]
    fn clock_gettime(clock: *const u8, ts: *mut Timespec) -> c_int;
    pub fn fflush(file: *mut c_void) -> c_int;
    pub fn fputs(text: *const c_char, file: *mut c_void) -> c_int;
    #[cfg(not(windows))]
    #[cfg_attr(target_os = "macos", link_name = "__stdinp")]
    static mut stdin: *mut c_void;
    #[cfg(not(windows))]
    #[cfg_attr(target_os = "macos", link_name = "__stdoutp")]
    static mut stdout: *mut c_void;
    #[cfg(not(windows))]
    #[cfg_attr(target_os = "macos", link_name = "__stderrp")]
    static mut stderr: *mut c_void;
    #[cfg(windows)]
    fn __acrt_iob_func(number: u32) -> *mut c_void;
}

/// The C library's stream for one of the three standard descriptors.
#[derive(Clone, Copy)]
pub(crate) enum Standard {
    Input,
    Output,
    Error,
}

impl Standard {
    /// Its FILE, which the C library initializes before the program starts.
    #[inline(always)]
    pub(crate) fn file(self) -> *mut c_void {
        // SAFETY: this reads one pointer that the C library has set and that
        // no safe function of this crate changes.
        #[cfg(not(windows))]
        unsafe {
            match self {
                Self::Input => stdin,
                Self::Output => stdout,
                Self::Error => stderr,
            }
        }
        // SAFETY: the C library has a stream for each of the numbers 0 to 2.
        #[cfg(windows)]
        unsafe {
            __acrt_iob_func(self as u32)
        }
    }
}

/// The C library's `malloc`: null, or a block of at least `size` bytes that
/// the caller frees with `free` or keeps. Shared by every compat item that
/// reproduces a C-library request.
#[inline(always)]
pub fn host_malloc(size: usize) -> *mut c_void {
    // SAFETY: malloc has no precondition; every size is a valid argument.
    unsafe { malloc(size) }
}

/// libc functions that take and return only plain values: process ids and
/// groups, signals, sleep, sysconf queries, process exit and the errno
/// address. None reads or writes Rust memory or closes a descriptor, so each
/// has a safe wrapper below.
mod plain {
    use std::ffi::c_int;
    // SAFETY: signatures match the pinned glibc x86-64 ABI; every parameter
    // and result is a plain integer, a never-returning exit or the errno
    // address.
    unsafe extern "C" {
        #[cfg_attr(target_os = "macos", link_name = "__error")]
        #[cfg_attr(windows, link_name = "_errno")]
        pub fn __errno_location() -> *mut c_int;
        pub fn exit(status: c_int) -> !;
        pub fn _exit(status: c_int) -> !;
        pub fn abort() -> !;
    }
}

#[inline(always)]
pub fn __errno_location() -> *mut c_int {
    // SAFETY: plain-value libc call; see the plain module.
    unsafe { plain::__errno_location() }
}

#[inline(always)]
pub fn exit(status: c_int) -> ! {
    // SAFETY: plain-value libc call; see the plain module.
    unsafe { plain::exit(status) }
}

#[inline(always)]
pub fn _exit(status: c_int) -> ! {
    // SAFETY: plain-value libc call; see the plain module.
    unsafe { plain::_exit(status) }
}

#[inline(always)]
pub fn abort() -> ! {
    // SAFETY: plain-value libc call; see the plain module.
    unsafe { plain::abort() }
}

/// Arguments plus the extra initialized null slot required by execvp. Strings
/// and pointer slots are immutable during the borrow; no argv writes are needed
/// by the source compiler or execvp.
pub struct ProcessArguments<'a> {
    pub arguments: Arguments<'a>,
    argv: *const *const c_char,
}
impl<'a> ProcessArguments<'a> {
    /// # Safety
    /// argv names an initialized aligned null-terminated pointer array in one
    /// live allocation within isize::MAX bytes. It has at least max(argc,0) nonnull string slots before
    /// its final null. All nonnull slots name immutable NUL terminated strings
    /// live for 'a; no slots or strings change during 'a. A narrowed negative
    /// argc retains the full exec array but its C++ argc-controlled loops skip.
    pub unsafe fn from_raw(argc: c_int, argv: *const *const c_char) -> Self {
        Self {
            // SAFETY: the stronger caller contract includes Arguments' live,
            // aligned initialized max(argc,0) slots and immutable terminated strings.
            arguments: unsafe { Arguments::from_raw(argc, argv) },
            argv,
        }
    }
    pub fn exec_argv(&self) -> *const *const c_char {
        self.argv
    }
}

// The pinned GNU C++ headers redirect std::strtol to glibc's C23 entry,
// including binary prefixes in base zero. Keep the legacy entry separately
// for existing explicitly decimal consumers.
// SAFETY: exact glibc x86-64 ABI; callers supply a live terminated input and
// a distinct writable end-pointer slot, or null for an unused end pointer.
unsafe extern "C" {
    #[cfg_attr(target_os = "linux", link_name = "__isoc23_strtol")]
    #[cfg_attr(not(target_os = "linux"), link_name = "strtol")]
    pub fn strtol_c23(value: *const c_char, end: *mut *mut c_char, base: c_int) -> c_long;
}

/// This thread's errno.
#[inline(always)]
pub fn errno() -> c_int {
    // SAFETY: __errno_location returns this thread's live, aligned errno slot.
    unsafe { *__errno_location() }
}

/// Stores into the calling WASI thread's libc error slot.
#[cfg(all(target_arch = "wasm32", target_os = "wasi"))]
#[inline(always)]
pub fn set_errno(error: c_int) {
    // SAFETY: WASI libc returns the calling thread's live, aligned errno slot.
    // The write is synchronous and creates no reference or retained pointer.
    unsafe { __errno_location().write(error) };
}

#[cfg(any(all(target_arch = "wasm32", target_os = "wasi"), test))]
const WASI_HEAP_PAGE: usize = 65536;
#[cfg(any(all(target_arch = "wasm32", target_os = "wasi"), test))]
const WASI_ENOMEM: c_int = 48;

#[cfg(any(all(target_arch = "wasm32", target_os = "wasi"), test))]
#[inline(always)]
fn wasi_sbrk_step(
    position_slot: &std::sync::atomic::AtomicUsize,
    increment: isize,
    mut current_pages: impl FnMut() -> usize,
    mut grow_pages: impl FnMut(usize) -> usize,
    mut report_errno: impl FnMut(c_int),
) -> Option<usize> {
    use std::sync::atomic::Ordering::Relaxed;
    let mut position = position_slot.load(Relaxed);
    if position == 0 {
        position = current_pages().wrapping_mul(WASI_HEAP_PAGE);
        position_slot.store(position, Relaxed);
    }
    if increment == 0 {
        return Some(position);
    }
    if increment < 0 || !(increment as usize).is_multiple_of(WASI_HEAP_PAGE) {
        return None;
    }
    let amount = increment as usize;
    if amount > usize::MAX - position {
        report_errno(WASI_ENOMEM);
        return Some(usize::MAX);
    }
    let needed = position + amount;
    let pages = current_pages();
    let available = pages as u64 * WASI_HEAP_PAGE as u64;
    if needed as u64 > available {
        let required = (needed as u64 - available).div_ceil(WASI_HEAP_PAGE as u64) as usize;
        let mut extra = (pages / 4).clamp(1, 256);
        if extra < required {
            extra = required;
        }
        let mut result = grow_pages(extra);
        if result == usize::MAX && extra != required {
            result = grow_pages(required);
        }
        if result == usize::MAX {
            report_errno(WASI_ENOMEM);
            return Some(usize::MAX);
        }
    }
    position_slot.store(needed, Relaxed);
    Some(position)
}

/// Grow the WASI bump heap in response to an `sbrk` request.
#[cfg(all(target_arch = "wasm32", target_os = "wasi"))]
#[inline(always)]
pub fn wasi_sbrk(increment: isize) -> *mut c_void {
    // Under `wasm32-wasip1-threads`, concurrent threads may grow the heap
    // simultaneously. `std::sync::Mutex` on WASI threads uses an
    // allocation-free atomic futex.
    #[cfg(feature = "wasi-threads")]
    static HEAP: std::sync::Mutex<()> = std::sync::Mutex::new(());
    #[cfg(feature = "wasi-threads")]
    let _lock = HEAP
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    static POSITION: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let Some(addr) = wasi_sbrk_step(
        &POSITION,
        increment,
        core::arch::wasm32::memory_size::<0>,
        core::arch::wasm32::memory_grow::<0>,
        set_errno,
    ) else {
        std::process::abort();
    };
    std::ptr::with_exposed_provenance_mut(addr)
}

/// Current WASI bump-heap break address without growing reserved memory.
#[cfg(all(target_arch = "wasm32", target_os = "wasi"))]
#[inline(always)]
pub fn wasi_heap_break() -> usize {
    wasi_sbrk(0).addr()
}

#[cfg(all(target_arch = "wasm32", target_os = "wasi"))]
// SAFETY: this is the sole linked definition of WASI libc's sbrk ABI.
// It preserves the original signed increment and raw break address.
#[unsafe(no_mangle)]
pub extern "C" fn sbrk(increment: isize) -> *mut c_void {
    wasi_sbrk(increment)
}

#[cfg(all(target_arch = "wasm32", target_os = "wasi"))]
// SAFETY: this preserves the snapshot hook's exact C ABI and export name.
// A zero-increment query cannot grow reserved memory.
#[unsafe(no_mangle)]
pub extern "C" fn __cppgm_wasi_heap_break() -> usize {
    wasi_heap_break()
}

/// getenv(name), viewed for the duration of f. The environment is only
/// read here; setenv stays an unsafe fn whose callers exclude concurrent
/// readers, as std::env does.
#[inline]
pub fn with_env<R>(name: &std::ffi::CStr, f: impl FnOnce(Option<&std::ffi::CStr>) -> R) -> R {
    // SAFETY: name is a live terminated string; getenv retains no pointer.
    let value = unsafe { getenv(name.as_ptr()) };
    f(if value.is_null() {
        None
    } else {
        // SAFETY: a nonnull getenv result is a live terminated environment
        // string, unchanged while no setenv runs (setenv's caller contract).
        Some(unsafe { std::ffi::CStr::from_ptr(value) })
    })
}

/// perror(message).
#[inline]
pub fn perror_cstr(message: &std::ffi::CStr) {
    // SAFETY: message is a live terminated string; perror retains no pointer.
    unsafe { perror(message.as_ptr()) }
}

/// perror for a message held with its terminator in a byte slice.
#[inline]
pub fn perror_terminated(message_with_nul: &[u8]) {
    assert!(message_with_nul.last() == Some(&0));
    // SAFETY: the slice is live and ends in NUL, so perror's read stays inside it.
    unsafe { perror(message_with_nul.as_ptr().cast()) }
}

/// strtol(value, &end, base), with end given as a byte offset into value.
#[inline]
pub fn strtol_cstr(value: &std::ffi::CStr, base: c_int) -> (c_long, usize) {
    let mut end = std::ptr::null_mut();
    // SAFETY: value is a live terminated string and end an exclusive local;
    // strtol stores in end a pointer into value, at most its terminator.
    let parsed = unsafe { strtol(value.as_ptr(), &mut end, base) };
    (parsed, end.cast_const().addr() - value.as_ptr().addr())
}

/// The pinned C23 strtol call on a byte range with a final NUL. In contrast
/// to converting to CStr, an interior NUL needs no scan or copy before libc.
#[inline]
pub fn strtol_c23_terminated(value: &[u8], base: c_int) -> (c_long, usize) {
    assert!(value.last() == Some(&0), "unterminated strtol input");
    let first = value.as_ptr().cast();
    let mut last = std::ptr::null_mut();
    // SAFETY: the final NUL bounds libc's input read. Its distinct local
    // end pointer remains inside the same live range upon return.
    unsafe {
        let parsed = strtol_c23(first, &mut last, base);
        (parsed, last.offset_from(first) as usize)
    }
}

/// The time since the first call by the clock 1, which only goes forward.
#[cfg(windows)]
pub fn clock_time(clock: c_int, ts: &mut Timespec) -> c_int {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    assert_eq!(clock, 1);
    let passed = START.get_or_init(std::time::Instant::now).elapsed();
    *ts = Timespec {
        sec: passed.as_secs() as i64,
        nsec: passed.subsec_nanos() as c_long,
    };
    0
}

/// clock_gettime(clock, ts).
#[cfg(not(windows))]
#[inline]
pub fn clock_time(clock: c_int, ts: &mut Timespec) -> c_int {
    #[cfg(target_os = "macos")]
    let clock = if clock == 1 { 6 } else { clock };
    // WASI libc uses an opaque clock object, not the Linux integer ID.
    #[cfg(target_os = "wasi")]
    let clock = {
        assert_eq!(clock, 1);
        std::ptr::addr_of!(_CLOCK_MONOTONIC)
    };
    // SAFETY: ts is an exclusive live timespec for the call.
    unsafe { clock_gettime(clock, ts) }
}

/// The C-stream part of the source's fflush(NULL), before Rust stdout flush.
#[inline(always)]
pub fn flush_all_c_streams() -> c_int {
    // SAFETY: the null argument makes libc operate only on its live FILE list.
    unsafe { fflush(std::ptr::null_mut()) }
}

/// The already initialized C runner inputs. They have no ownership of the
/// FILEs and only the original stdout capability can select its later view.
pub struct ProcessEntry<'a> {
    args: ProcessArguments<'a>,
    streams: (
        super::borrowed_stdio::BorrowedFile,
        super::borrowed_stdio::BorrowedStdout,
        super::borrowed_stdio::BorrowedFile,
    ),
}

impl<'a> ProcessEntry<'a> {
    /// # Safety
    /// The C entry's argc and argv meet ProcessArguments::from_raw. The
    /// initialized FILEs stay live and unreplaced throughout their use.
    #[inline(always)]
    pub unsafe fn borrow(argc: c_int, argv: *const *const c_char) -> Self {
        // SAFETY: the entry contract supplies libc's immutable argv and
        // ensures the borrowed standard FILE identities stay live.
        unsafe {
            Self {
                args: ProcessArguments::from_raw(argc, argv),
                streams: super::borrowed_stdio::borrow_standard_streams(),
            }
        }
    }

    #[inline(always)]
    pub fn into_parts(
        self,
    ) -> (
        ProcessArguments<'a>,
        (
            super::borrowed_stdio::BorrowedFile,
            super::borrowed_stdio::BorrowedStdout,
            super::borrowed_stdio::BorrowedFile,
        ),
    ) {
        (self.args, self.streams)
    }
}

/// Write the original header and optional length-error message, then abort.
#[inline(always)]
pub fn abort_after_stderr<'a>(
    header: &std::ffi::CStr,
    payload: impl FnOnce() -> Option<&'a std::ffi::CStr>,
) -> ! {
    // SAFETY: process stderr is live, and each C string is terminated
    // and borrowed only until its write returns. Abort does not return.
    unsafe {
        let errors = Standard::Error.file();
        fputs(header.as_ptr(), errors);
        if let Some(message) = payload() {
            fputs(message.as_ptr(), errors);
            fputs(c"\n".as_ptr(), errors);
        }
        abort()
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
// SAFETY: host libc provides the synchronous strerror ABI.
unsafe extern "C" {
    fn strerror(error: c_int) -> *mut c_char;
}

/// Copy the host's error string for `errno` while serializing access to
/// libc's `strerror` static buffer across threads.
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[inline]
pub fn with_host_error_text<R>(errno: c_int, copy: impl FnOnce(&[u8]) -> R) -> R {
    static STRERROR_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = STRERROR_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    // SAFETY: STRERROR_LOCK serializes every caller of libc's `strerror`
    // within this process, and the callback synchronously visits the returned
    // NUL-terminated bytes before the lock is released.
    let bytes = unsafe { std::ffi::CStr::from_ptr(strerror(errno)) }.to_bytes();
    copy(bytes)
}

/// Allocate the runner's fixed emergency block and install its first free
/// entry. The owner keeps the result for process lifetime.
#[inline(always)]
pub fn reserve_emergency_block<const BYTES: usize>() -> *mut c_void {
    const { assert!(BYTES >= 2 * size_of::<usize>()) }
    let block = host_malloc(BYTES).cast::<usize>();
    if !block.is_null() {
        // SAFETY: the fresh allocation fits the two aligned header words.
        // The volatile writes make this request observable before main.
        unsafe {
            block.write_volatile(BYTES);
            block.add(1).write_volatile(0);
        }
    }
    block.cast()
}

#[cfg(not(any(miri, windows)))]
const EMERGENCY_POOL_BYTES: usize = 73_728;

#[used]
static EMERGENCY_POOL: std::sync::atomic::AtomicPtr<c_void> =
    std::sync::atomic::AtomicPtr::new(std::ptr::null_mut());

#[cfg(not(any(miri, windows)))]
extern "C" fn reserve_emergency_pool() {
    let block = reserve_emergency_block::<EMERGENCY_POOL_BYTES>();
    if block.is_null() {
        return;
    }
    EMERGENCY_POOL.store(block, std::sync::atomic::Ordering::Relaxed);
}

#[cfg(not(any(miri, windows)))]
#[used]
// SAFETY: the ELF or Mach-O initialization section holds pointers to functions the C runtime calls once at
// start-up with (argc, argv, envp); the entry is a C-ABI function that takes
// no arguments, which the x86-64 calling convention permits, and it neither
// unwinds nor relies on Rust runtime initialization.
#[cfg_attr(target_os = "macos", unsafe(link_section = "__DATA,__mod_init_func"))]
#[cfg_attr(not(target_os = "macos"), unsafe(link_section = ".init_array"))]
static EMERGENCY_POOL_INITIALIZER: extern "C" fn() = reserve_emergency_pool;

/// Anchor the emergency-pool codegen unit in tool binaries so `.init_array`
/// runs the pre-main reservation before any compiler allocation.
#[inline(never)]
pub fn retain_emergency_pool() {
    let _ = std::hint::black_box(&EMERGENCY_POOL);
    #[cfg(all(target_arch = "wasm32", target_os = "wasi"))]
    {
        let _ = std::hint::black_box(sbrk as extern "C" fn(isize) -> *mut c_void);
        let _ = std::hint::black_box(__cppgm_wasi_heap_break as extern "C" fn() -> usize);
    }
}

/// Builder for a null-terminated `argv` array borrowing NUL-terminated strings
/// for lifetime `'a`, matching `vector::push` power-of-two capacity growth so
/// allocation-failure probes observe identical allocation counts.
pub struct TerminatedArgv<'a> {
    ptrs: Vec<*const c_char>,
    _borrow: std::marker::PhantomData<&'a [u8]>,
}

impl<'a> Default for TerminatedArgv<'a> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> TerminatedArgv<'a> {
    pub fn new() -> Self {
        Self {
            ptrs: Vec::new(),
            _borrow: std::marker::PhantomData,
        }
    }

    fn push_raw(&mut self, ptr: *const c_char) -> Result<(), std::collections::TryReserveError> {
        if self.ptrs.len() == self.ptrs.capacity() {
            let next = if self.ptrs.capacity() == 0 {
                1
            } else {
                self.ptrs.capacity().saturating_mul(2)
            };
            self.ptrs.try_reserve_exact(next - self.ptrs.len())?;
        }
        self.ptrs.push(ptr);
        Ok(())
    }

    /// Push one NUL-terminated byte slice (e.g. `ByteString::as_bytes_with_nul()`).
    pub fn push_terminated(
        &mut self,
        bytes_with_nul: &'a [u8],
    ) -> Result<(), std::collections::TryReserveError> {
        assert!(bytes_with_nul.last() == Some(&0));
        self.push_raw(bytes_with_nul.as_ptr().cast())
    }

    /// Push one `&CStr`.
    pub fn push_cstr(
        &mut self,
        s: &'a std::ffi::CStr,
    ) -> Result<(), std::collections::TryReserveError> {
        self.push_raw(s.as_ptr())
    }

    /// Append the final `NULL` sentinel and seal the `argv` array.
    pub fn finish(mut self) -> Result<FinishedArgv<'a>, std::collections::TryReserveError> {
        self.push_raw(std::ptr::null())?;
        Ok(FinishedArgv {
            ptrs: self.ptrs,
            _borrow: std::marker::PhantomData,
        })
    }
}

/// Sealed null-terminated `argv` array borrowing its argument strings for `'a`.
pub struct FinishedArgv<'a> {
    ptrs: Vec<*const c_char>,
    _borrow: std::marker::PhantomData<&'a [u8]>,
}

impl<'a> FinishedArgv<'a> {
    /// Number of argument entries (excluding the trailing `NULL` slot).
    pub fn arg_count(&self) -> usize {
        self.ptrs.len().saturating_sub(1)
    }

    /// Total pointer slots including the trailing `NULL` sentinel.
    pub fn raw_len(&self) -> usize {
        self.ptrs.len()
    }

    /// Borrow as a safe [`ProcessArguments`] with the C++ `i32` narrowing cast on argc.
    pub fn as_process_arguments(&self) -> ProcessArguments<'_> {
        let argc = self.arg_count() as c_int;
        // SAFETY: `FinishedArgv` holds `arg_count()` nonnull pointers to live
        // immutable NUL-terminated `'a` strings followed by an explicit null slot.
        unsafe { ProcessArguments::from_raw(argc, self.ptrs.as_ptr()) }
    }
}

#[cfg(test)]
mod wasi_heap_tests {
    use super::{WASI_ENOMEM, WASI_HEAP_PAGE, wasi_sbrk_step};
    use std::cell::Cell;
    use std::ffi::c_int;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn wasi_sbrk_query_growth_fallback_and_oom() {
        let pos = AtomicUsize::new(0);
        let pages = Cell::new(16usize);
        let limit = Cell::new(22usize);
        let last_errno = Cell::new(0 as c_int);
        let grow_calls = std::cell::RefCell::new(Vec::<usize>::new());

        let call = |inc: isize| {
            wasi_sbrk_step(
                &pos,
                inc,
                || pages.get(),
                |delta| {
                    grow_calls.borrow_mut().push(delta);
                    let cur = pages.get();
                    if cur + delta <= limit.get() {
                        pages.set(cur + delta);
                        cur
                    } else {
                        usize::MAX
                    }
                },
                |e| last_errno.set(e),
            )
            .expect("valid increment")
        };

        // Zero increment initializes position from initial memory_size without growing.
        assert_eq!(call(0), 16 * WASI_HEAP_PAGE);
        assert!(grow_calls.borrow().is_empty());

        // Growing by 1 page requests extra = pages / 4 = 4 pages (16 -> 20).
        assert_eq!(call(WASI_HEAP_PAGE as isize), 16 * WASI_HEAP_PAGE);
        assert_eq!(*grow_calls.borrow(), vec![4]);
        assert_eq!(pages.get(), 20);
        assert_eq!(call(0), 17 * WASI_HEAP_PAGE);

        // Next 3 pages fit within already-grown memory without calling memory_grow.
        assert_eq!(call((3 * WASI_HEAP_PAGE) as isize), 17 * WASI_HEAP_PAGE);
        assert_eq!(grow_calls.borrow().len(), 1);
        assert_eq!(call(0), 20 * WASI_HEAP_PAGE);

        // At 20 pages, extra = 5 exceeds limit (22), so fallback grows exact required = 2.
        assert_eq!(call((2 * WASI_HEAP_PAGE) as isize), 20 * WASI_HEAP_PAGE);
        assert_eq!(*grow_calls.borrow(), vec![4, 5, 2]);
        assert_eq!(pages.get(), 22);
        assert_eq!(call(0), 22 * WASI_HEAP_PAGE);

        // Exceeding limit completely sets ENOMEM and leaves break unchanged.
        assert_eq!(call(WASI_HEAP_PAGE as isize), usize::MAX);
        assert_eq!(last_errno.get(), WASI_ENOMEM);
        assert_eq!(call(0), 22 * WASI_HEAP_PAGE);
    }

    #[test]
    fn wasi_sbrk_caps_extra_and_checks_overflow() {
        let pos = AtomicUsize::new(0);
        let pages = Cell::new(2000usize);
        let grow_calls = std::cell::RefCell::new(Vec::<usize>::new());
        let last_errno = Cell::new(0 as c_int);

        // pages = 2000 -> pages / 4 = 500, capped at 256.
        let prev = wasi_sbrk_step(
            &pos,
            WASI_HEAP_PAGE as isize,
            || pages.get(),
            |delta| {
                grow_calls.borrow_mut().push(delta);
                let cur = pages.get();
                pages.set(cur + delta);
                cur
            },
            |e| last_errno.set(e),
        );
        assert_eq!(prev, Some(2000 * WASI_HEAP_PAGE));
        assert_eq!(*grow_calls.borrow(), vec![256]);

        // Overflow check sets ENOMEM without calling grow.
        let high = AtomicUsize::new(usize::MAX - WASI_HEAP_PAGE + 1);
        let res = wasi_sbrk_step(
            &high,
            WASI_HEAP_PAGE as isize,
            || 0,
            |_| panic!("must not grow on overflow"),
            |e| last_errno.set(e),
        );
        assert_eq!(res, Some(usize::MAX));
        assert_eq!(last_errno.get(), WASI_ENOMEM);
    }

    #[test]
    fn wasi_sbrk_rejects_negative_and_unaligned_increments() {
        let pos = AtomicUsize::new(WASI_HEAP_PAGE);
        assert_eq!(
            wasi_sbrk_step(
                &pos,
                -(WASI_HEAP_PAGE as isize),
                || 1,
                |_| unreachable!(),
                |_| unreachable!(),
            ),
            None
        );
        assert_eq!(
            wasi_sbrk_step(&pos, 128, || 1, |_| unreachable!(), |_| unreachable!()),
            None
        );
    }
}
