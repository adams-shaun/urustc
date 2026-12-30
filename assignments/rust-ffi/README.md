# Foreign interfaces

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-ffi/tests/) · [187 cases](../../validation/suite/rust-ffi/tests/manifest.json)

Use [rust-unsafe-semantics](../rust-unsafe-semantics/README.md)'s unsafe checking and
[rust-crate-metadata](../rust-crate-metadata/README.md)'s declaration identities to call C code and make
Rust declarations available to it. Use Rust 1.101.0, edition 2024, on
Linux x86-64 with checked arithmetic and aborting panics.

[The rust-ffi manifest](../../validation/suite/rust-ffi/tests/manifest.json) covers the local C ABI, foreign
imports, exact linkage, exported storage, callbacks, and calls with
variadic arguments. rust-frontend-acceptance carries the broader foreign representation and
cross-crate metadata contracts.

## Callable signatures and safety

Retain a function's ABI, safety, and variadic status as separate typed facts.
An explicit `extern` without an ABI string selects C. Foreign items inherit
their block's ABI and default safety, with the explicit safety permitted by
their declaration. Check calls and function-pointer coercions with the selected
ABI, signature, safety, and lifetime constraints. A C method or pointer does
not gain const-call permission from its spelling.

On Linux x86-64, [`extern "system"`](../../validation/suite/rust-ffi/tests/spec/named-sysv/system.rs)
uses the same register and stack convention as C. Keep the two ABIs
distinct in trait selection and [pointer coercions](../../validation/suite/rust-ffi/tests/spec/named-sysv/system-as-c.rs).
Preserve the spelling and unwind permission in library metadata.
rust-cargo-builds also checks metadata for `win64` and `efiapi`, which pass their
arguments [as 64-bit Windows does](#the-convention-of-64-bit-windows).

Since Rust 1.101 a safe function of [any convention](../../validation/suite/rust-ffi/tests/spec/hosted-callable-conventions/main.rs) implements
`Fn`, `FnMut` and `FnOnce`, as an item and as a pointer. The trait's method has Rust's
convention, so its body has to call the function by the function's own. Unsafe and
variadic functions implement none of these traits, and a closure still coerces only to a
pointer with Rust's convention.

An external block [names a convention](../../validation/suite/rust-ffi/tests/spec/hosted-external-block-conventions/main.rs)
even if it is empty or has only statics. Check that the convention exists, that the
target has it and that the crate asked for the feature it needs.

For variadic C calls, apply normal coercions to fixed parameters and check
extra arguments independently. Require the applicable C promotions at the
source boundary. For example, pass an `f64` in place of an `f32` variadic
argument. Preserve left-to-right evaluation, borrow and move obligations,
and the argument classification for direct and indirect calls.
[Every C convention](../../validation/suite/rust-ffi/tests/spec/hosted-variadic-conventions/main.rs)
takes a variadic tail, `"system"` and the unwinding forms included, and
stays a type of its own.

A [function you define](../../validation/suite/rust-ffi/tests/spec/hosted-variadic-definitions/main.rs)
with a tail is `unsafe extern "C"` or `"C-unwind"`, and the tail has a pattern
(`_: ...`). Other conventions are left to naked functions, whose
assembly finds the arguments itself. The tail takes a pattern even in a
function that is [configured out](../../validation/suite/rust-ffi/tests/spec/hosted-removed-variadic-functions/main.rs):
the parser reports it, at the crate's levels. A variadic method
[keeps its trait from having objects](../../validation/suite/rust-ffi/tests/spec/hosted-variadic-method-object-reject/main.rs)
unless it asks for `Self: Sized`.

A program that aborts on a panic can call a function that unwinds, such as one
of `extern "C-unwind"`. The caller's table then names the personality routine
of `std`, so a library built to abort has to export that routine too.

## Symbols and storage

For [a standalone executable](../../validation/suite/rust-ffi/tests/spec/bindings/program.rs), give
compiler-private functions, instances and data internal binding. Include
private mutable statics. Preserve the entry point, declarations and exact
export names for functions and data. A library can have downstream Rust
callers. Keep its exported definitions available to them.

The `object_view` manifest option asks for `--emit-lowir --object-view`.
Show the bindings used by `--emit-object` before native optimization.
Plain `--emit-lowir` keeps its ordinary course view.

Use typed symbol identities for foreign imports and Rust definitions. Apply
`link_name`, `unsafe(no_mangle)`, and `unsafe(export_name)` to select exact
linker names. A name can come from a macro: a forwarded literal or expression,
or a macro call such as `concat!`, is expanded before linkage reads it, and it
must produce one string literal. Compatible declarations can refer to the same
symbol. Reject
incompatible signatures, conflicting bodies, and function/global kind
collisions. An exported definition remains a lowering root even when
ordinary Rust calls do not reach it. If its result is an `impl Trait` or it is an
`async fn`, that name is of [one function](../../validation/suite/rust-ffi/tests/spec/hosted-exported-opaque/main.rs)
all the same, called with the hidden type's layout. As anybody may call it by
name, `#[inline]` has no use there, and `unused_attributes` says so.

The libraries call `memcpy`, `memmove`, `memset`, `memcmp`, `bcmp` and `strlen`
by name, and std also `malloc`, `realloc`, `free`, `exit`, `open`, `read`,
`write` and `close`. Compare every definition and declaration of
[these symbols](../../validation/suite/rust-ffi/tests/spec/hosted-runtime-symbols/main.rs)
with C's signature. A different convention, number of parameters or variadic
tail, or a missing result, reports `invalid_runtime_symbol_definitions`, an
error by default. Any other difference is the warning
`suspicious_runtime_symbol_definitions`. The names of std's symbols are free in
a crate that does not link it. For a declaration the level of the `extern` block
counts, not one that the item sets.

`#[link(name = "...")]` on an `extern` block says which library has the
symbols. Its `kind` is `dylib` unless it says `static`. `modifiers` has words
with `+` or `-`, separated by commas without spaces. Check all of it
even if nothing is linked: [`kind` can follow the modifiers](../../validation/suite/rust-crate-metadata/tests/spec/native-link-modifiers/kind-after-modifiers.rs),
`bundle`, `whole-archive` and `export-symbols` need `static`, and
[no option or modifier](../../validation/suite/rust-crate-metadata/tests/spec/native-link-modifiers/cases.tsv)
can be there twice. Keep the library, its kind and its modifiers in the crate's metadata, as
the last link step needs them. On an [`extern "Rust"` block](../../validation/suite/rust-ffi/tests/spec/hosted-link-on-a-rust-block/main.rs)
the attribute is `unused_attributes`, once for each block.
[rust-cargo-builds](../rust-cargo-builds/README.md#libraries-for-c) gives them their effect.
The unstable kind `link-arg` [hands the linker an argument](../../validation/suite/rust-ffi/tests/spec/hosted-link-arguments/main.rs)
instead. Pass each one in its order, also one that comes again, for every program that
uses the crate. The C compiler that starts the linker needs `-Wl,` before it, unless the
modifier is `+verbatim`.

A block of [`extern "Rust"`](../../validation/suite/rust-ffi/tests/spec/hosted-link-rust-blocks/main.rs)
functions gets the same checks, but leave its library out: no library of another language has
such functions. `#[link_ordinal(N)]` is for Windows. Elsewhere check that it is there once with
one plain number below 65536, without `link_name`, and in no block that names a library.

Retain a foreign static's type, mutability, and access safety. An imported
object is a declaration of external storage. Exported storage keeps its
initializer and the callbacks or other symbols it reaches. Forming an
address and loading a foreign value keep their distinct checks.

A [startup or exit hook](../../validation/suite/rust-ffi/tests/spec/hosted-exit-hooks/main.rs)
is a static that no code names. Lower every `#[used]` static as a root and
give it a name that the final link asks for, so that neither an archive nor
section garbage collection drops it. A
[startup table](../../validation/suite/rust-ffi/tests/spec/hosted-startup-tables/main.rs)
can be a function pointer, an array of them or an `Option` of one. It works for
WebAssembly too, where the linker calls the functions of `.init_array`
sections in the order of their priorities. `#[used]` on
[anything but a static](../../validation/suite/rust-ffi/tests/spec/hosted-used-function-reject/main.rs) is an error.
`link_section` places the definition of a function or static. State the
section on its LowIR symbol. The section of an empty static gets no bytes.
A section may have [any name](../../validation/suite/rust-ffi/tests/spec/hosted-section-names/main.rs)
without a null character. Tools give meaning to names that hold a record of
several fields, so do not check the name for characters that seem unusual.
LowIR writes a name that is not a word in quotes. An empty name selects no
section. Functions, constants and variables may [share a name](../../validation/suite/rust-ffi/tests/spec/hosted-shared-section-names/main.rs).
Give the object a section with this name for each of the three, as each needs
its own flags. A static with an address in its value counts as a variable,
because the dynamic linker writes to it. A name that begins with `.bss`
stands for zeros without bytes in the object: refuse other values there.
The section of a naked function is
[a part of the assembly](../../validation/suite/rust-ffi/tests/spec/hosted-assembly-section-names/main.rs)
made for it: there a name with a space must be written with quotes of its own.
`#[rustc_align_static(N)]`, an unstable attribute, gives
[a static](../../validation/suite/rust-ffi/tests/spec/hosted-aligned-statics/main.rs)
at least the alignment `N`. The greatest one that is stated counts, and never
less than the alignment of the type. State it on the LowIR global, and let
constants that read the static's memory rely on it.
From edition 2024 the attribute [must be written as unsafe](../../validation/suite/rust-ffi/tests/spec/hosted-safe-section-reject/main.rs).

For an [optional C callback](../../validation/suite/rust-ffi/tests/spec/hosted-weak-callback/main.rs),
an `extern_weak` static contains the symbol's address when present and
null when absent. Give the declaration weak binding. The relocation cell
can be private. Load its address value once, check for null and call the
function through that value. If the optimizer folds the load, use the
symbol's address directly. A second load through that address would read
the function's machine code. Check both cases with and without optimization.

`#[linkage]` on a definition says what the linker does with
[another definition of that name](../../validation/suite/rust-ffi/tests/spec/hosted-weak-definitions/main.rs).
A `weak` or `linkonce` one gives way to it, and the other may do something else. So
never inline such a function or use what its body does, not even in its own crate:
`binding=weak` with `replaceable=yes`. For `weak_odr` and `linkonce_odr` all definitions
are the same, and only the binding is weak. The object must keep one that its own code
no longer calls, because other crates may. `available_externally` is a declaration.

A foreign static with any `#[linkage]` holds the address of the symbol, not its value.
Only `extern_weak` allows it to be missing. Its type must be a raw pointer or like an
`Option` of a reference or function pointer.

## Aggregate calls

For supported nonempty `repr(C)` records, classify arguments and results
using the Linux x86-64 C calling convention. Use the checked layout to
classify fields and fixed arrays, including nested fields, by their actual
eightbyte positions. Preserve INTEGER, SSE, and memory classes as
applicable. Keep the classification for imported calls, exports, and
callbacks. Check source types, initialization, Copy and Move behavior,
and lifetime constraints before using any ABI transfer.

An aggregate can occupy a stack slot even when just one scalar
fills the entire record. Keep every slot named as an argument or
result of the C call available to the backend. A temporary that holds
the same number does not itself provide the required address. In
[the by-value example](../../validation/suite/rust-ffi/tests/spec/hosted-aggregate-slots/main.rs),
`bump` returns a one-word record and `update` takes a larger record
and a pair. Changing the first result must leave the original input
and the second result intact.

The same example calls `advance` between two Rust functions using
`extern "C"`. Classify the tuple, array and slice by their checked
layouts on the pinned target. Use two INTEGER words for the slice,
one INTEGER word for the tuple and one SSE word for the array. Pass
the 24-byte result in memory. Preserve both words of the slice when
returning it alongside a float. This exercise makes no portable C
layout guarantee for Rust types.

The [compact-aggregate program](../../validation/suite/rust-ffi/tests/spec/hosted-compact-aggregates/main.rs)
calls Rust functions directly and through pointers. In a whole graph,
use compatible register representations for small Rust aggregates,
including a single floating field and a union of scalar bits. Transport
unaligned bytes and padding safely. The same program calls a C function
that takes and returns a mixed record. Apply the C classification at
both ends of that call.

In [the compact return example](../../validation/suite/rust-ffi/tests/spec/hosted-compact-relay/main.rs),
one Rust function returns a small value for the next Rust function to
consume. A three-byte array fits in four bytes, and a nine-byte result
fits in sixteen. Forward the register value when the complete object
has traveled unchanged through private copies. Its spare bytes lie
outside the Rust object. Preserve a separate snapshot across mutation,
and respect the exact size of an object behind a pointer.

In [the compact read example](../../validation/suite/rust-ffi/tests/spec/hosted-compact-reads/main.rs),
a three-byte array and a twelve-byte record each return in a wider
register. When a read supplies only the return value, assemble it
directly from the source bytes. Keep every load inside the object,
including the last element of a slice. Avoid copying into a wider
stack temporary. Capture the value when the return expression runs,
before a destructor can change the source.

### The convention of 64-bit Windows

`extern "win64"` and `extern "efiapi"` have one C convention on every x86-64 target,
and on Windows `"C"` and `"system"` have it as well. The place of an argument selects
its register, so the third one is in `r8` or in `xmm2` whatever the first two are:

| Argument | Integer or pointer | `f32` or `f64` |
| --- | --- | --- |
| 1 | `rcx` | `xmm0` |
| 2 | `rdx` | `xmm1` |
| 3 | `r8` | `xmm2` |
| 4 | `r9` | `xmm3` |
| 5 and up | stack | stack |

[The round trip](../../validation/suite/rust-ffi/tests/spec/win64-convention/round-trip.rs)
exchanges scalars and objects with C code that is compiled for this convention
(`__attribute__((ms_abi))`), in both directions:

- An object of 1, 2, 4 or 8 bytes is in an integer register, even if its only member is
  a float. Every other object is a copy whose address is passed. The callee owns the
  copy and may change it.
- A result of these sizes is in `rax`, and a scalar float in `xmm0`. The caller passes the
  address for any other result as the first argument, which moves the rest by one place.
- A float among variadic arguments is in both registers of its place, since the callee
  doesn't know which one to read.
- A 128-bit integer is passed by address and returned in `xmm0`. An `f128` is passed by
  address too, but it returns in memory.
- rustc passes a zero-sized argument by address if it is a `repr(C)` type and drops any
  other. It counts as an argument in the first case only.

[The hosted program](../../validation/suite/rust-ffi/tests/spec/hosted-win64-convention/main.rs)
reads the registers and the stack with assembly:

- The caller leaves 32 bytes below the fifth argument. The callee may write to them, so
  keep nothing there.
- The callee preserves `rdi`, `rsi` and the low 16 bytes of `xmm6` to `xmm15`, besides
  the registers that Linux's convention preserves. A function that calls one of Linux's
  convention has to save them all.
- A backend often takes a vector register for a block copy after the others are
  assigned. Such a register has to be saved or free too.

State the convention in LowIR as `convention=win64` on the function and on every call's
signature. Decide in the frontend which arguments have an address, as you do for the
C convention of Linux.

## Build and run a C interoperation example

The [Rust fixture](../../validation/suite/rust-ffi/tests/spec/aggregate-abi/interop.rs) calls a
[C provider](../../validation/suite/rust-ffi/tests/spec/aggregate-abi/interop.c) and participates in a
callback through the C ABI. Build your compiler, then run these commands
from the repository root. Its [tools](../rustgm.md#running-tests) compile the LowIR.

```sh
compiler="$RUST_COMPILER"
src=validation/suite/rust-ffi/tests/spec/aggregate-abi
out=target/rust-ffi
mkdir -p "$out"

"$compiler" --emit-lowir -o "$out/interop.lowir" "$src/interop.rs"
cc -std=c11 -O0 -c "$src/interop.c" -o "$out/provider.o"
"$BIN_DIR/urc" -O0 -c "$out/interop.lowir" -o "$out/interop.o"
cc "$out/interop.o" "$out/provider.o" -lm -o "$out/interop"
"$out/interop"
```

The program checks its results and exits 0. Only LowIR and the host object
enter the backend link.

Use a C observer to check behavior across the boundary. Compare the
[ordinary shared calls](../../validation/suite/rust-borrow-checking/tests/spec/shared-call-reborrow/native-returned.rs)
with their [exported version](../../validation/suite/rust-ffi/tests/spec/shared-call-reborrow/native-returned.rs).
Each callback records its slot and value. The manifest gives the complete
expected trace. A correct final return value can hide a duplicated callback
or a call made in the wrong order.

## Run the tests

Run the rust-ffi test target from the repository root.

```sh
make validation FEATURES=rust-ffi
```

The student grader checks executable LowIR by running it. In native checks,
`native.providers` supplies C definitions to a Rust program and
`native.driver` names the C program that calls a Rust library.

For variadic calls, compare [explicit promotions](../../validation/suite/rust-ffi/tests/spec/variadics/explicit-promotions.rs)
with an [indirect call](../../validation/suite/rust-ffi/tests/spec/variadics/indirect.rs). Check the values
read by C through `va_arg`. After rust-library-bindings, repeat with a generic source body
that calls a private C import and a fresh consumer that instantiates it.

When transporting weak addresses, keep the provider's storage identity.
Test each callback with and without a linked definition. Check the linked
data address and callback result, then check for a null data pointer and
an empty `Option` for the missing callback.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
