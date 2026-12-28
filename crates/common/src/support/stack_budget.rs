#[cfg(not(target_os = "wasi"))]
use crate::compat::resource::{RLIM_INFINITY, RLIMIT_STACK, read_limit};

/// The bytes that nested input may take before a phase refuses it: three
/// quarters of the stack's limit. The rest is for the callers, for what a phase
/// does between two checks and for the error.
///
/// A compiler can need twice the frames of another one for the same functions,
/// and 512 nested `constexpr` calls have to fit in any case.
pub fn stack_budget_bytes() -> usize {
    #[cfg(target_os = "wasi")]
    {
        4usize << 20
    }
    #[cfg(not(target_os = "wasi"))]
    {
        let kFallback: usize = (4u32 << 20) as usize;
        let kCap: usize = (256u32 << 20) as usize;
        let Some(limit) = read_limit(RLIMIT_STACK) else {
            return kFallback;
        };
        if limit.rlim_cur == RLIM_INFINITY || limit.rlim_cur / 4 * 3 > kCap as u64 {
            return kCap;
        }
        (limit.rlim_cur / 4 * 3) as usize
    }
}

pub fn stack_bytes_used(base: usize, here: usize) -> usize {
    base.abs_diff(here)
}
