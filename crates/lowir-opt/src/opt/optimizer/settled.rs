//! Passes that would find nothing to change if they ran again now.
use super::*;

/// Whether `pass`, which found nothing to change, still finds nothing after a
/// change by `by`. In a build of `core`, the runs that this leaves out changed
/// at most 1 body in 240, whichever the pass.
fn stays_settled(pass: Pass, by: Pass, dead_values: bool) -> bool {
    let one_of = |pass: Pass, among: &[Pass]| among.iter().any(|&p| std::ptr::eq(p, pass));
    if std::ptr::eq(pass, &FORWARD_MEMORY) {
        // Values that nothing needed say nothing about memory, and a simpler
        // address was the same address before.
        dead_values && std::ptr::eq(by, &REMOVE_DEAD_CODE) || std::ptr::eq(by, &SIMPLIFY_VALUES)
    } else if std::ptr::eq(pass, &SIMPLIFY_VALUES) {
        std::ptr::eq(by, &REMOVE_DEAD_CODE)
    } else if std::ptr::eq(pass, &THREAD_JUMPS) {
        // What a branch tests is known from the values of the ways to it.
        one_of(by, &[&SIMPLIFY_VALUES, &FORWARD_MEMORY])
    } else if std::ptr::eq(pass, &SPLIT_AGGREGATE_SLOTS) {
        // The accesses of the slots that are left stay what they were.
        one_of(
            by,
            &[
                &PROMOTE_SLOTS,
                &PROPAGATE_CONSTANTS,
                &REMOVE_DEAD_CODE,
                &SIMPLIFY_VALUES,
                &CLEANUP_CFG,
            ],
        )
    } else {
        false
    }
}

/// Another run of `pass` on the body as it is now would only report `reported`.
pub(super) fn settle(
    context: &mut FunctionContext,
    pass: Pass,
    reported: bool,
) -> Result<(), StringError> {
    let version = context.version;
    vector::push(
        &mut context.settled,
        Settled {
            pass: Some(pass),
            version,
            reported,
            lasting: true,
        },
    )?;
    Ok(())
}

/// Forgets what was settled about the body before `pass` changed it, except
/// where the change left nothing new to find.
pub(super) fn settle_after_change(
    context: &mut FunctionContext,
    pass: Pass,
) -> Result<(), StringError> {
    let dead_values = context.dead_values_only;
    let version = context.version;
    context.settled.retain_mut(|s| {
        let kept = !s.reported
            && s.lasting
            && s.version.wrapping_add(1) == version
            && s.pass.is_some_and(|p| stays_settled(p, pass, dead_values));
        s.version = version;
        kept
    });
    if std::ptr::eq(pass, &REMOVE_DEAD_CODE) {
        // One run removes all that nothing needs.
        settle(context, pass, false)?;
    } else if std::ptr::eq(pass, &SIMPLIFY_VALUES) || std::ptr::eq(pass, &FORWARD_MEMORY) {
        // One run finishes what it rewrites, and forwarding leaves little to a
        // second run at once. Without the values that nothing reads any more,
        // either may find more.
        settle(context, pass, false)?;
        if let Some(s) = context.settled.last_mut() {
            s.lasting = false;
        }
    }
    Ok(())
}
