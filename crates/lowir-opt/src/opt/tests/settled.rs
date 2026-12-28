use super::parse_program;
use crate::dead_code_cpp::REMOVE_DEAD_CODE;
use crate::memory_forwarding_cpp::FORWARD_MEMORY;
use crate::optimizer_cpp::run_pass;
use crate::optimizer_h::OptimizerStats;
use crate::passes_h::with_function_context;

#[test]
fn forwarding_stays_settled_while_only_dead_values_go() {
    let mut program = parse_program(
        "
function @twice(%p : ptr, %x : i64) -> i64 {
  block ^entry:
    store i64 %x, %p
    %y = load i64 %p
    %dead = binary add i64 %y, 1
    return i64 %y
}",
    );
    let mut stats = OptimizerStats::default();
    with_function_context(&mut program, 0, &mut stats, 3, |c| {
        let settled = |c: &crate::passes_h::FunctionContext, pass| {
            c.settled
                .iter()
                .any(|s| s.pass.is_some_and(|p| std::ptr::eq(p, pass)) && s.version == c.version)
        };
        assert!(run_pass(c, &FORWARD_MEMORY, c"forward").unwrap());
        assert!(settled(c, &FORWARD_MEMORY));
        // Its own change is no proof that it would find nothing later.
        assert!(run_pass(c, &REMOVE_DEAD_CODE, c"dead").unwrap());
        assert!(!settled(c, &FORWARD_MEMORY));
        assert!(!run_pass(c, &FORWARD_MEMORY, c"forward").unwrap());
        assert!(settled(c, &FORWARD_MEMORY));
    });
}
