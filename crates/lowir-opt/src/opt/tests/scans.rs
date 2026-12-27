//! What the optimizer finds out by reading all functions, with one thread and
//! with several.

use super::parse_program;
use crate::call_graph_h::{CallGraph, build_call_graph, prune_unreachable};
use crate::compat::byte_string::ByteString;
use crate::compat::threads::Threads;
use crate::interprocedural_cpp::propagate_cold_functions;
use crate::interprocedural_h::scalarize_private_snapshots;
use crate::lowir_program_h::Program;
use crate::lowir_text_writer_cpp::write_program;

/// One thread, and more of them than there is work.
const THREADS: [Threads; 2] = [Threads::ONE, Threads::exactly(8)];

/// Enough functions between those of a test that threads share them.
fn others() -> String {
    (0..300)
        .map(|f| {
            format!(
                "function @other{f}(%n : i64) -> i64 {{\n  block ^entry:\n    \
                 %r = call i64 @other{}(%n)\n    return i64 %r\n}}\n",
                (f * 7 + 5) % 300
            )
        })
        .collect()
}

fn text(program: &Program) -> String {
    let mut text = ByteString::new();
    write_program(program, &mut text).unwrap();
    String::from_utf8(text.as_bytes().to_vec()).unwrap()
}

#[test]
fn an_alias_observes_the_function_it_stands_for() {
    let source = format!(
        r#"
declare function @second() -> i64 [binding=internal, object=second_name]
declare function @apply(%f : ptr) -> i64

function @target() -> i64 [binding=internal, object=first_name] {{
  block ^entry:
    return i64 1
}}
{}
function @user() -> i64 {{
  block ^entry:
    %r = call i64 @apply(@second)
    return i64 %r
}}

function @unused() -> i64 [binding=internal] {{
  block ^entry:
    return i64 2
}}

alias object second_name = @target
"#,
        others()
    );
    let [one, several] = THREADS.map(|threads| {
        let mut program = parse_program(&source);
        let mut graph = CallGraph::default();
        build_call_graph(&program, &mut graph, false, threads).unwrap();
        assert_eq!(
            graph.observed[0], 1,
            "only `user` names `target`, by its alias"
        );
        let found = format!(
            "{:?}",
            (
                (&graph.functions, &graph.callees, &graph.callee_first),
                (&graph.calls_in, &graph.callers_in, &graph.observed),
                (&graph.recursive, &graph.bottom_up),
            )
        );
        let removed =
            prune_unreachable(&mut program, &mut Default::default(), false, true, threads).unwrap();
        assert_eq!(removed, 1);
        let left = text(&program);
        assert!(left.contains("function @target("), "{left}");
        assert!(!left.contains("@unused"), "{left}");
        (found, left)
    });
    assert!(one == several);
}

#[test]
fn a_function_turns_cold_after_its_callees() {
    // Each of the chain is rare only because the one below it is. `left` and
    // `right` call each other, and `mixed` can return.
    let mut source = String::from(
        r#"
declare function @stop() -> void [cold=yes]

function @mixed(%n : i64) -> void {
  block ^entry:
    %some = cmp gt i64 %n, 0
    branch %some, ^rare, ^usual
  block ^rare:
    call void @chain0()
    return void
  block ^usual:
    return void
}
function @left() -> void {
  block ^entry:
    call void @right()
    return void
}
function @right() -> void {
  block ^entry:
    call void @left()
    call void @chain9()
    return void
}
"#,
    );
    for f in 0..100 {
        source.push_str(&format!(
            "function @chain{f}() -> void {{\n  block ^entry:\n    \
             call void @chain{}()\n    return void\n}}\n",
            f + 1
        ));
    }
    source.push_str(
        "function @chain100() -> void {\n  block ^entry:\n    call void @stop()\n    \
         return void\n}\n",
    );
    source.push_str(&others());
    let [one, several] = THREADS.map(|threads| {
        let mut program = parse_program(&source);
        assert!(propagate_cold_functions(&mut program, threads).unwrap());
        let found = text(&program);
        let cold = |name: &str| {
            let head = found.split_once(&format!("function @{name}(")).unwrap().1;
            head.lines().next().unwrap().contains("cold=yes")
        };
        for f in 0..=100 {
            assert!(cold(&format!("chain{f}")), "chain{f}");
        }
        assert!(cold("right"));
        assert!(!cold("mixed"));
        assert!(!cold("other0"));
        found
    });
    assert!(one == several);
}

#[test]
fn the_fields_a_reader_loads_are_passed_by_all_of_its_callers() {
    let mut source = String::from(
        r#"
function @reader(%p : ptr, %n : i64) -> i64 [binding=internal] {
  block ^entry:
    %a = load i64 %p
    %at = index i8 %p, 16
    %b = load i64 %at
    %c = binary add i64 %a, %b
    %r = binary add i64 %c, %n
    return i64 %r
}
"#,
    );
    for caller in 0..3 {
        source.push_str(&others().replace("@other", &format!("@set{caller}_")));
        source.push_str(&format!(
            r#"
function @caller{caller}(%n : i64) -> i64 {{
  slot $s : obj<24x8>
  block ^entry:
    %p = addr $s
    store i64 %n, %p
    %q = index i8 %p, 16
    store i64 {caller}, %q
    %m = call i64 @set{caller}_0(%n)
    %r = call i64 @reader(%p, %m)
    return i64 %r
}}
"#
        ));
    }
    let [one, several] = THREADS.map(|threads| {
        let mut program = parse_program(&source);
        let mut visited = 0;
        let changed = scalarize_private_snapshots(&mut program, threads, |_, _, _| {
            visited += 1;
            Ok(())
        });
        assert!(changed.unwrap());
        assert_eq!(visited, 4, "the reader and its callers");
        let found = text(&program);
        let reader = found.split_once("function @reader(").unwrap().1;
        assert!(!reader.lines().next().unwrap().contains("ptr"), "{reader}");
        found
    });
    assert!(one == several);
}
