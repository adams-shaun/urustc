# Reuse type facts across C++ translation units

Two clients include the same header. Can you avoid resolving a type twice and still let each client own its types? Implement the small table in **src/preamble_facts.rs** using safe Rust. Run the seven tests with a Rust toolchain and no network access.

```sh
cargo test --offline --locked
```

The starter compiles. It declines every lookup, so the tests for actual reuse fail. You only need to edit the one file. The optional C++ integration lab at the end is independent of the Rust exercise.

## First predict the result

Suppose a shared header declares these types and objects.

```cpp
typedef unsigned long long Word;
typedef const unsigned int Count;
extern Client value;
```

In one source file, `Client` is an alias for `char`. In another, it is an alias for `double`. Each file also owns a separate type table and a different set of source locations.

The first two sequences consist of keywords. A successful answer can travel as a fundamental type tag, qualifiers and declaration flags. The second client looks up the tag in **its own** type table, applies the qualifiers and creates its own alias. The third declaration depends on name lookup. Reusing the first client's answer for it could change object size and calling convention.

## Your contract

The supplied test adapter plays the parts of the parser and semantic analyzer. It passes keyword IDs after macro expansion. The caller selects one language, dialect and target, and creates a fresh table for that invocation. The caller checks declarations and records a fact only after successful resolution.

1. Implement `Key::new`. Accept one to four nonzero byte IDs. Reject an empty or longer sequence, zero, or any `None`. A `None` represents something requiring local analysis, such as an alias name, a class definition or an operand. Preserve order, length and repetitions exactly in at most four bytes. The resolver must still see a repeated specifier that makes a declaration invalid.
2. Implement `TypeFacts::default`, `lookup` and `remember`. Start empty. A hit returns every bit of the last stored `TypeFact` for that exact key. A zero base tag and an all-zero fact are valid. Each immediate read after a write must succeed. Overwriting the same key replaces the entire answer. Keep tables independent.
3. Use up to 2,048 bytes of fixed inline storage. Keep the table safe to share between threads. Use no heap, global table, locks or unsafe code. You may evict a colliding key. An eviction must result in a miss. Storing only a hash can silently substitute a different type.
4. Repeated clients asking only for the same valid sequence should invoke resolution once. Return a portable fact. The client supplies its own type handles, location, name bindings and diagnostics.

One possible design uses a single `AtomicU64` per slot. Decide what marks an empty slot, how an index is chosen and which bits prove that a candidate entry belongs to this request. Explain why reading one complete record suffices. No other data should depend on a successful lookup to become visible.

## How the tests grade you

| Check | Bug it catches |
|---|---|
| Reject unsupported keys | Dropping a name or truncating a long sequence |
| Preserve sequence identity | Treating `long` and `long long` as equal |
| Round trip all fields | Losing a qualifier, a declaration flag or a zero value |
| Separate invocations | Leaking the first client's configuration |
| Insert 4,096 distinct keys | Accepting a collision as a hit |
| Replay eight clients | Always missing, resolving twice or retaining a local handle |
| Check representation | Exceeding the storage budget or losing thread safety |

For your review, supply one counterexample to an invalid key and explain which work still occurs after a hit. A time threshold is unnecessary for these tests.

## Optional integration lab for compiler students

Use a Linux x86-64 build of the C++ driver with multi-input `-c`, `-MD` and GNU C++11 support. The script only uses the Python standard library and a temporary directory.

```sh
python3 check_clients.py /path/to/urc
```

The script compiles two clients separately and in both orders at O0 and O3. It compares object bytes and dependency files and checks an invalid third client's diagnostic. Try replacing the second client's alias with the first client's alias and inspect the changed object. The runner checks each batch against its own controls.

Use the exercise in stages as you work through the C++ handouts.

| Stage | What to implement or verify |
|---|---|
| PA4, preprocessing | Remember successful angle searches with the directory index. Test a repeated include, a missing header and `#include_next`. Keep guards and macros local. |
| PA5, syntax | Reuse clean source token spans only for matching source bytes and lexical settings. Check offsets after an inactive branch, line splices and remapped lines. Re-intern names in each unit. |
| PA6, types and lookup | Use the table above after preprocessing. Vary a macro that expands to a keyword sequence. Keep aliases, dependent names, attributes and diagnostic locations local. |
| PA27, host objects | Run the two input orders and the separate controls. Change packing, a typedef and a macro independently. Compare dependency files as well as objects. |
| PA36, performance | Measure one, two, eight and 32 clients with and without a shared header. Hold inputs and compiler binaries fixed. Calibrate with two control runs, then use ABBA and BAAB. Record instructions, elapsed time, peak memory, misses and hits. Verify output equality before comparing costs. |

**Extension.** Design a cache for an entire typed preamble. List which includes, failed searches, macros, pragmas, source positions, declarations and target settings must agree before import. Show one example in which the same header bytes yield different types. A whole preamble needs a separate proof of compatibility beyond this exercise.
