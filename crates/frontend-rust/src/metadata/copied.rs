//! Which of a provider's concrete functions an optimized client compiles
//! again for its direct calls ([`super::HEAD_COPIED`]), so that its
//! optimizer sees their bodies. The provider's own procedure stays: a
//! function pointer or a vtable takes its address, and an unoptimized
//! client calls it.
//!
//! `#[inline(always)]` and `#[inline]` ask for it, `#[inline(never)]`
//! refuses it. Without a hint, a function is copied when it is small enough
//! that its call costs about what its body does ([`small`]).
//!
//! A `#[cold]` function is meant to stay out of the way of the code around
//! its call, and is copied only when no call is left in it. The usual one is
//! empty: its call marks a rare path, and would cost more there than
//! anything it stands for, since every value that lives across it goes to
//! memory.

use crate::bodies::{Bodies, Rvalue, Term};
use crate::lints::linkage::{HINT_ALWAYS, HINT_COLD, HINT_INLINE, HINT_NEVER};
use crate::names::NONE;
use crate::types::ty::{TyKind, Types};

/// The most values and blocks an unhinted function's body has.
const VALUES: usize = 32;
const BLOCKS: usize = 12;
/// The same for one without a loop and with few calls: a `match` that looks
/// something up has several blocks for each arm.
const MATCH_VALUES: usize = 64;
const MATCH_BLOCKS: usize = 64;
const MATCH_CALLS: usize = 3;
/// The most calls of one that passes closures of its own, and what each of
/// those has at most.
const CLOSURE_CALLS: usize = 4;
const CLOSURE_VALUES: usize = 16;
const CLOSURE_BLOCKS: usize = 4;
const CLOSURE_INNER_CALLS: usize = 1;
/// The most calls it makes, when it is not cold.
const CALLS: usize = 6;

/// Whether clients compile body `at` for their direct calls of its
/// function, whose attributes give `hints`.
pub(super) fn copied(types: &Types, b: &Bodies, at: usize, hints: u8) -> bool {
    let has = |hint| hints & hint != 0;
    if has(HINT_NEVER) || has(HINT_ALWAYS) {
        return !has(HINT_NEVER);
    }
    match has(HINT_COLD) {
        true => small(types, b, at, 0),
        false => has(HINT_INLINE) || small(types, b, at, CALLS),
    }
}

/// Whether these blocks have neither a loop nor a suspension.
fn acyclic(b: &Bodies, blocks: std::ops::Range<usize>) -> bool {
    let n = blocks.len();
    if n == 0 {
        return true;
    }
    let slice = &b.blocks[blocks];
    // 0 = unvisited, 1 = active on DFS stack, 2 = finished.
    let mut color = [0u8; MATCH_BLOCKS];
    let mut stack = [(0u32, 0u8); MATCH_BLOCKS];
    let mut top = 0usize;
    for start in 0..n {
        if color[start] != 0 {
            continue;
        }
        color[start] = 1;
        stack[top] = (start as u32, 0);
        top += 1;
        while top > 0 {
            let (blk, step) = stack[top - 1];
            let next_target = match slice[blk as usize].term {
                Term::Jump(t) | Term::FalseEdge { real: t, .. } => (step == 0).then_some(t),
                Term::Branch { then, els, .. } => match step {
                    0 => Some(then),
                    1 => Some(els),
                    _ => None,
                },
                Term::Unwind {
                    next,
                    cleanup,
                    resume,
                }
                | Term::Cleanup {
                    next,
                    cleanup,
                    resume,
                } => match step {
                    0 => Some(next),
                    1 => Some(cleanup),
                    2 => Some(resume),
                    _ => None,
                },
                Term::Return(_) | Term::Unreachable | Term::Resume | Term::Open => None,
                Term::Suspend { .. } | Term::Cancelled => return false,
            };
            let Some(target) = next_target else {
                color[blk as usize] = 2;
                top -= 1;
                continue;
            };
            stack[top - 1].1 = step + 1;
            if target == NONE {
                continue;
            }
            let ti = target as usize;
            if ti >= n || color[ti] == 1 {
                return false;
            }
            if color[ti] == 0 {
                color[ti] = 1;
                stack[top] = (target, 0);
                top += 1;
            }
        }
    }
    true
}

/// Whether the function of type `callee`, which gets a closure, is short and
/// has no loop. The client compiles it too. One without a body in this crate
/// counts as short.
fn short_helper(b: &Bodies, callee: TyKind) -> bool {
    let TyKind::FnItem { def, .. } = callee else {
        return false;
    };
    let functions = &b.bodies[..b.functions];
    let at = functions.partition_point(|body| body.def < def);
    if functions.get(at).is_none_or(|body| body.def != def) {
        return true;
    }
    let [_, values, _, blocks, _] = b.ranges(at);
    values.len() <= VALUES && blocks.len() <= BLOCKS && acyclic(b, blocks)
}

/// Whether closure `closure_id` of body `at`'s function is tiny and passes no
/// function itself.
fn tiny_local_closure(types: &Types, b: &Bodies, at: usize, closure_id: u32) -> bool {
    let owner = b.bodies[at].def;
    let Some(c_at) = (at + 1..b.bodies.len())
        .take_while(|&k| b.bodies[k].def == owner && b.bodies[k].closure != NONE)
        .find(|&k| b.bodies[k].closure == closure_id)
    else {
        return false;
    };
    let [_, values, _, blocks, _] = b.ranges(c_at);
    if values.len() > CLOSURE_VALUES || blocks.len() > CLOSURE_BLOCKS {
        return false;
    }
    let mut calls = 0;
    b.values[values.clone()].iter().all(|v| {
        let Rvalue::Call { args, .. } = v.rvalue else {
            return true;
        };
        calls += 1;
        let first = args as usize + 1;
        let passed = &b.args[first..first + b.args[args as usize] as usize];
        calls <= CLOSURE_INNER_CALLS
            && !passed.iter().any(|&arg| {
                matches!(
                    types.kind(b.values[values.start + arg as usize].ty),
                    TyKind::FnItem { .. } | TyKind::Closure { .. } | TyKind::Function { .. }
                )
            })
    })
}

/// Whether the work a client would repeat for body `at` is small: a few
/// values and blocks, and `most` calls. A call that passes a function or a
/// closure brings the helper that takes it, and all it calls, into the
/// client, however short the call is. So that is only small with a tiny
/// closure and a short helper.
fn small(types: &Types, b: &Bodies, at: usize, most: usize) -> bool {
    let [_, values, _, blocks, _] = b.ranges(at);
    let compact = values.len() <= VALUES && blocks.len() <= BLOCKS;
    if !compact && (values.len() > MATCH_VALUES || blocks.len() > MATCH_BLOCKS) {
        return false;
    }
    let mut calls = 0;
    let mut has_closure = false;
    let ok = b.values[values.clone()].iter().all(|v| {
        let Rvalue::Call { callee, args, .. } = v.rvalue else {
            return true;
        };
        calls += 1;
        if calls > most {
            return false;
        }
        let first = args as usize + 1;
        let passed = &b.args[first..first + b.args[args as usize] as usize];
        passed.iter().all(
            |&arg| match types.kind(b.values[values.start + arg as usize].ty) {
                TyKind::Closure { id, .. } if compact && most > 0 => {
                    has_closure = true;
                    let callee = types.kind(b.values[values.start + callee as usize].ty);
                    short_helper(b, callee) && tiny_local_closure(types, b, at, id)
                }
                TyKind::FnItem { .. } | TyKind::Closure { .. } | TyKind::Function { .. } => false,
                _ => true,
            },
        )
    });
    if !ok {
        return false;
    }
    if compact {
        !has_closure || calls <= CLOSURE_CALLS
    } else {
        calls <= MATCH_CALLS && !has_closure && acyclic(b, blocks)
    }
}

#[cfg(test)]
mod tests {
    use super::copied;
    use crate::bodies::BodyKind;
    use crate::configuration::Config;
    use crate::expand::{expand_crate, tests::Memory};
    use crate::names::RootSource;
    use urc_common::compat::threads::Threads;

    fn is_copied(source: &str, name: &str) -> bool {
        let root = RootSource {
            text: source.into(),
            path: "<stdin>".into(),
            identity: None,
        };
        let expanded = expand_crate(
            root,
            "<anon>".into(),
            &mut Memory::default(),
            &Config::course(&[]),
            None,
            Default::default(),
            &[],
        )
        .unwrap_or_else(|_| panic!("crate expands"));
        let expanded: &'static _ = Box::leak(Box::new(expanded));
        let k = &expanded.krate;
        let (typed, _) = crate::types::check_crate(
            expanded,
            (false, true),
            (false, false, false, false),
            |_, _, _, _, _| Ok(None),
            &mut |_, _| Ok(()),
            (None, (false, false)),
            Threads::ONE,
        )
        .unwrap_or_else(|_| panic!("crate checks"));
        let views = (
            false,
            crate::bodies::Outline::None,
            crate::bodies::Edges::None,
        );
        let (bodies, _) = crate::bodies::build_crate_with(
            (k, &expanded.state),
            &typed,
            None,
            (None, &Default::default()),
            views,
        );
        let at = bodies
            .bodies
            .iter()
            .position(|body| {
                matches!(body.kind, BodyKind::Function { .. })
                    && k.name(k.defs[body.def as usize].name) == name
            })
            .expect("function body");
        copied(&typed.types, &bodies, at, 0)
    }

    #[test]
    fn acyclic_match_getter_is_copied_but_loop_is_not() {
        let source = "
pub enum Zone { A, B, C, D, E, F, G, H, I, J }
pub fn helper(x: u8) -> u8 { x + 1 }
pub fn zone_kind(z: Zone) -> u8 {
    match z {
        Zone::A => 1, Zone::B => 2, Zone::C => 3,
        Zone::D => 4, Zone::E => 5, Zone::F => 6,
        Zone::G => 7, Zone::H => 8, Zone::I => 9,
        Zone::J => 10,
    }
}
pub fn zone_slot(z: Zone, base: u8) -> u8 {
    match z {
        Zone::A => 1, Zone::B => 2, Zone::C => 3,
        Zone::D => helper(base),
        Zone::E => 5, Zone::F => 6,
        _ => helper(base) + 1,
    }
}
pub fn looping(mut n: u32) -> u32 {
    let mut s = 0;
    while n > 0 {
        let x = match n & 7 {
            0 => 1, 1 => 2, 2 => 3, 3 => 4, 4 => 5, 5 => 6, _ => 7,
        };
        s += x;
        n -= 1;
    }
    s
}
pub fn heavy_match(z: Zone, base: u8) -> u8 {
    match z {
        Zone::A => helper(base),
        Zone::B => helper(base + 1),
        Zone::C => helper(base + 2),
        Zone::D => helper(base + 3),
        _ => helper(base + 4),
    }
}
";
        assert!(is_copied(source, "zone_kind"));
        assert!(is_copied(source, "zone_slot"));
        assert!(!is_copied(source, "looping"));
        assert!(!is_copied(source, "heavy_match"));
    }

    #[test]
    fn tiny_local_closure_wrapper_is_copied_but_large_closure_is_not() {
        let source = "
pub fn apply<F: FnOnce(u32) -> u32>(x: u32, f: F) -> u32 { f(x) }
pub fn tiny_wrapper(x: u32) -> u32 {
    apply(x, |v| v + 1)
}
pub fn repeat<F: Fn(u32) -> u32>(mut x: u32, f: F) -> u32 {
    while x < 100 { x = f(x); }
    x
}
pub fn wrapper_of_loop(x: u32) -> u32 {
    repeat(x, |v| v + 1)
}
pub fn big_closure_wrapper(x: u32) -> u32 {
    apply(x, |v| {
        let a = v + 1;
        let b = a * 3;
        let c = b ^ 5;
        let d = c + a;
        let e = d * 7;
        let f = e ^ b;
        let g = f + c;
        let h = g * 11;
        h + d + e + f + g
    })
}
";
        assert!(is_copied(source, "tiny_wrapper"));
        assert!(!is_copied(source, "wrapper_of_loop"));
        assert!(!is_copied(source, "big_closure_wrapper"));
    }
}
