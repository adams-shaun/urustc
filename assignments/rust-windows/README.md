# Rust for Windows

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-windows/tests/) · [Runner](../../validation/suite/rust-course/cross.py)

> The checks compile the original Rust sources. [Set them up](../rustgm.md#original-sources) first.

The target is `x86_64-pc-windows-gnu`: the processor that you know and MinGW's C library and
linker. The rest is new: another way to call C functions, another object format, another way to
find a panic's handlers, and libraries of which there is no file. A computer with Windows isn't
necessary. The programs run on Linux in Wine, too.

This lesson extends [rust-aarch64](../rust-aarch64/README.md), where you gathered in one
type what the target decides. It needs a backend that writes COFF objects, such as CPPGM's.
No other lesson needs it, so you can do it later or not at all.

## Try it

```sh
sudo apt install gcc-mingw-w64-x86-64 wine
```

Build the libraries once, then a program:

```sh
export TARGET=x86_64-pc-windows-gnu
rustgm --target $TARGET --urustc-build-sysroot
rustgm --target $TARGET hello.rs
wine hello.exe
```

The linker is `x86_64-w64-mingw32-gcc` unless `-C linker` names another one.

## What the target decides

| Question | Linux | Windows |
| --- | --- | --- |
| `target_vendor`, `target_os`, `target_family` | `unknown`, `linux`, `unix` | `pc`, `windows`, `windows` |
| Files | `NAME`, `libNAME.so`, `libNAME.rlib` | `NAME.exe`, `NAME.dll`, `libNAME.rlib` |
| `c_long` | 64 bits | 32 bits |
| `VaList` on x86-64 | 24 bytes | a pointer |
| `extern "system"` | the convention of `extern "C"` | the same, but `extern "C"` is another one than on Linux |
| Text of the system | bytes | UTF-16, which need not be well formed |
| Atomics | up to 64 bits | up to 128 bits: `cmpxchg16b` is there |

[`target`](../../validation/suite/rust-windows/tests/spec/target/main.rs) prints most of them.
`extern "sysv64"` and `extern "win64"` name the two conventions on both systems.

## Calls

[Microsoft describes the convention](https://learn.microsoft.com/en-us/cpp/build/x64-calling-convention).
An argument's *position* chooses its register: the third is in `r8` or in `xmm2`, whatever the
first two are.

- The caller leaves 32 bytes above the return address, in which the callee may save the four
  registers. The fifth argument is above them.
- An object of 1, 2, 4 or 8 bytes is passed like an integer of that size, even a struct of one
  `f64`. Of any other size, the caller makes a copy and passes its address. This also holds for a
  `repr(C)` struct without fields.
- An `i128`, an `f128` and a vector are passed by address. An `i128` and a vector return in
  `xmm0`, an `f128` in memory whose address is the first argument.
- In a call of a function with `...`, a float is in both registers of its position.
- A callee keeps `rdi`, `rsi` and `xmm6` to `xmm15` as well.

A function with `...` saves the four registers in the 32 bytes. Then all arguments are in a row, each in
eight bytes, and a `VaList` is a pointer to the next one.

A frame of more than a page needs care: Windows adds a page to the stack only when the one above
it is touched. Call `___chkstk_ms` of libgcc with the size in `rax` before you move `rsp`.

[`calls`](../../validation/suite/rust-windows/tests/spec/calls/main.rs) has all of it. If both
sides are your own, a mistake can cancel itself out. In
[`from-c`](../../validation/suite/rust-windows/tests/spec/from-c/main.c) GCC compiles one side.

## Unwinding

There is no `.eh_frame`. Each function that calls or changes `rsp` has an entry of twelve bytes in
`.pdata`: where it begins, where it ends, and where its record in `.xdata` is, all three as distances
from the start of the image. [The record](https://learn.microsoft.com/en-us/cpp/build/exception-handling-x64)
says what the first instructions did, last one first: registers saved, bytes reserved, and the frame
register, if there is one. A system function reads it to go from a function to its caller. So

- save registers and reserve the frame only in the prologue, in ways that the record can say
- write `.pdata` and `.xdata` for functions without anything to drop, too
- leave an instruction after a call that never returns, such as `ud2`: the return address must
  be inside the function

A function with cleanup names a handler in its record, followed by the handler's data. For Rust that
is `rust_eh_personality`, and the data is the table of call sites (LSDA) that you know. libgcc calls it in both
phases. When it goes on after a cleanup, it returns to the frame that the *first* phase found. So a
cleanup that catches a panic of its own must not end up in the wrong one.

[`unwinding`](../../validation/suite/rust-windows/tests/spec/unwinding/main.rs) goes through
frames of every kind and checks the registers afterwards.

## Sections

The name of a section has up to eight bytes in its header. A longer one is `/123`, its place in the
string table. The linker puts all sections together whose names are the same up to a `$`, and sorts
them by what follows. A table of the program's own needs just this:

```rust
#[unsafe(link_section = ".mine$a")] static START: u32 = 0;
#[unsafe(link_section = ".mine$m")] static ONE: u32 = 7;
#[unsafe(link_section = ".mine$z")] static END: u32 = 0;
```

- [`sections`](../../validation/suite/rust-windows/tests/spec/sections/main.rs) has such a
  table, long names, code and zeros.
- [`startup`](../../validation/suite/rust-windows/tests/spec/startup/main.rs) has functions that
  the C library calls before `main`: pointers in `.CRT$XCB` to `.CRT$XCY`. Those in `.CRT$XLB` to
  `.CRT$XLY` are called whenever a thread begins or ends.

A symbol has two bytes for the number of its section, so an ordinary object has at most
32,767 of them. With a section for each function and static, a large crate needs more. For that there is a
second form: a header of 56 bytes, which begins with `00 00 ff ff`, and symbols with four bytes for the number.
[Microsoft calls it](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-anon_object_header_bigobj)
`/bigobj`, and GNU's linker reads it. [`crowd`](../../validation/suite/rust-windows/tests/spec/crowd/main.rs)
is a program that needs it.

A thread-local static is at a distance from the start of its section `.tls$`, by the relocation
`SECREL`. The start for this thread is in a table, whose address is at `gs:[0x58]`. The program's place in
the table is the number `_tls_index`. MinGW aligns the storage to 16 bytes, not more.

## Libraries without a file

With `kind = "raw-dylib"`, the program itself says what a DLL has:

```rust
#[link(name = "ws2_32", kind = "raw-dylib")]
unsafe extern "system" {
    #[link_ordinal(9)]
    fn swapped(number: u16) -> u16;
}
```

`std` finds most of Windows this way. Write an import library for the linker, as `dlltool` does: an
archive with one member that describes the DLL (`.idata$2`), one for each symbol with the
places of its name (`.idata$4`) and of its address (`.idata$5`), and one that ends the tables. A
function also gets a `jmp` through its address. The symbol `__imp_NAME` is the place of the address.

- An rlib keeps the list in its metadata. Only the final link writes the import library.
- A static library is linked by others, so it has these members inside.
- A foreign static has no `jmp`: read its address from `__imp_NAME`.

[`imports`](../../validation/suite/rust-windows/tests/spec/imports/main.rs) takes functions by name
and by number, and data.

## What the linker keeps

With `--gc-sections`, GNU's linker drops the sections that nothing refers to. But on Windows it
keeps `.pdata`, and that refers to every function. So a small program has all of `std` in it, and the
link fails if a function that nobody calls needs a library that isn't there.

But of an archive, a linker only takes the members that it needs. Write an rlib with
many small objects in place of one: each public function with its `.pdata`, its `.xdata` and the private
functions that only it uses. A private function that two of them use needs a name, which no other
library may have. What has `#[used]` belongs in a member that all others refer to.

[`parts`](../../validation/suite/rust-windows/tests/spec/parts/main.rs) uses a library whose other
function calls something that doesn't exist.

## Assembly

| | ELF | COFF |
| --- | --- | --- |
| Section | `.section .mine,"a",@progbits` | `.section .mine,"dr"` |
| Flags | `a`, `w`, `x` | `r` read, `w` write, `x` code, `d` data, `b` zeros |
| One of several equal ones | `"axG",@progbits,NAME,comdat` | `"xr",discard,NAME` |
| Kind of a symbol | `.type f, @function` | `.def f; .scl 2; .type 32; .endef` |
| `.size`, `.hidden`, `.local` | known | unknown |
| Distance from the image or section | – | `.rva NAME`, `.secrel32 NAME`, `NAME@SECREL32` |

[`assembly`](../../validation/suite/rust-windows/tests/spec/assembly/main.rs) uses them, and has
functions of its own that keep the registers which Windows says.

## The link

| Argument | Why |
| --- | --- |
| `-Wl,--dynamicbase`, `-Wl,--high-entropy-va`, `-Wl,--nxcompat` | the program can be anywhere, and its data is no code |
| `-Wl,--no-insert-timestamp` | the same sources give the same file, whatever the time is |
| `-nodefaultlibs`, then `-lmsvcrt -lmingwex -lmingw32 -lgcc` twice, with `-luser32 -lkernel32` | the C library's parts need one another |
| `-lgcc_eh -l:libpthread.a`, or `-lgcc_s` with a Rust DLL | the unwinder: images that unwind into one another share it |
| `-shared` with a list `EXPORTS`, and `-Wl,--out-implib=libNAME.dll.a` | for a `cdylib`: the second file is what a C program links with |

In the list, data is marked with `DATA`.

Windows starts a program at another address each time. The linker's table of base relocations, `.reloc`,
says which places in the program have an address in them, and Windows adds the distance to each. An entry has
two bytes: a kind and a place in a page. Kind 10 is an address of 64 bits, kind 0 only fills the table.

GNU's linker 2.41.90, the one of Ubuntu 24.04, also lists each `SECREL` as kind 3, an address of
32 bits. But that is the offset of a thread-local static, and it must not change. The program then
reads somewhere else and crashes. After the link, look for entries of kind 3 and make them kind 0:
a program that starts beyond 4 GB has no address of 32 bits. If the header has a checksum, correct it.

Wine doesn't move a program. So the tests [move it](../../validation/suite/rust-course/windows/run.py) before
Wine starts it. They also start a program again if Wine lost its server before the program began.

## Required implementation

- **Option.** `--target` takes the name, and `--print cfg` and `--print file-names` answer for it.
- **Libraries.** `--urustc-build-sysroot` with `--target` makes them.
- **Refusals.** `#[link_ordinal]` without `raw-dylib`, with `#[link_name]` or above 65535,
  a flag of a section that doesn't exist, a directive of ELF, `.scl` without `.def`. A framework is
  refused, too.
- **Cargo.** `cargo run --target` compiles build scripts and macros for the host and the
  rest for the target.

## Grading

Run `make validation FEATURES=rust-windows`, or one program:

```sh
make -C validation/suite/rust-windows test CASE="tests/hosted-calls.json"
```

On Linux the runner looks for `x86_64-w64-mingw32-gcc` and `wine`. You can name other tools as for
Cargo:

```sh
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=my-gcc
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER="my-runner --option"
```

It checks that

- the 9 programs of this lesson print what those of the pinned rustc print, with and without
  optimization
- a library for Linux is refused
- the linker gets the arguments above
- a C program can use a static library and a DLL
- the [workspace](../../validation/suite/rust-aarch64/tests/workspace/) of rust-aarch64 runs and passes
  its tests under Cargo, and its program `loader` loads a library while a thread is running
- the programs over `std` of all earlier lessons do the same as on Linux

[`suite.json`](../../validation/suite/rust-windows/tests/suite.json) lists the programs that are left
out, with the reasons.

## Milestones

1. An object with one function that the linker accepts, and an empty `main`.
2. `calls` and `from-c`, with `panic = "abort"`.
3. `core`, `alloc` and `std` with `imports`, then `target`.
4. `unwinding`.
5. `sections` and `startup`.
6. `parts`: now a program is small, too.
7. `assembly`.
8. The programs of the earlier lessons and the workspace.

If a panic ends the program without a word, look at the record of each function on the way:
`x86_64-w64-mingw32-objdump -p` shows them all. If only an optimized program crashes in a C function, look
at `rsp`, which must be a multiple of 16 at the call.
