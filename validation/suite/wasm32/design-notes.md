# Approaching a second backend

The [assignment](README.md) defines behavior and the target profile. These
notes discuss design choices; they do not require a particular pass pipeline
or instruction sequence.

## Separate semantics from machine choices

LowIR is the reusable optimization boundary. Its operations describe typed
program behavior; machine lowering decides how the target carries it out.
Make source layout a target choice before producing LowIR. Changing a pointer
from eight bytes to four after laying out classes cannot repair earlier
`sizeof`, template arguments or constant expressions.

Some backend decisions need facts that object size alone cannot recover.
For example, the Wasm ABI can pass a singleton aggregate like its scalar
member, while a same-size aggregate with a different shape may be indirect.
Carry typed shape/calling facts from semantic analysis rather than guessing
from a name or a byte count.

## Share the useful machine concepts

Functions, blocks, use/definition relationships, control edges, frame objects,
call effects and source locations are useful across targets. Physical
registers, flag resources, addressing modes, prologues and instruction
encodings are target choices. A common machine layer can expose the former
without making every instruction carry every target's fields.

Use operand and ABI-piece ranges rather than assuming a fixed number of
arguments or two result pieces. Preserve implicit clobbers and unusual
assembly constraints on native targets. Represent a frame object by identity,
size and alignment until its backend assigns a location. Keep target-neutral
analyses independent of a particular frame register or register-set bit width.

Check the design against a register target as well as Wasm. An ARM-style
three-address operation and several floating aggregate argument pieces should
fit without pretending they are x86 instructions. Wasm locals need types and
lifetimes but do not need callee-saved register masks. Supporting a common
analysis does not mean running it in every backend.

Keep per-function work bounded, reuse scratch storage, and let dumps read the
same model that emission uses. Avoid copying a complete instruction stream
merely to give a generic pass another view of it.

## Lower control flow deliberately

Begin with typed locals and correct explicit edge transfers. Phi moves are
parallel assignments: a cycle such as swapping two values needs a temporary
or an equivalent safe sequence. Critical edges may need their own move sites.

Find natural loops and joins before forming Wasm control regions. Preserve
branch targets when nesting blocks, and remember that branch depths change
as nesting changes. Irreducible flow needs a general fallback, but a fallback
used for every ordinary loop adds dispatch work unnecessarily. Bound code
duplication when simplifying difficult regions.

After correctness is established, keep short expression chains on the value
stack. A value with multiple readers often belongs in a local; duplicating its
producer is valid only when effects, traps and cost permit it. Address-taken
objects belong in linear memory, while ordinary arithmetic values usually do
not. Restore the linear-memory stack across normal and exceptional exits.

Matching neighbors finds only the simplest chains. Follow the height of the
value stack instead: a value that is stored and read back at the same height
of the same region can lie on the stack all the while, below whatever runs in
between, also below a call. If others read it too, `local.tee` stores it.
Before that, bring a value that is read once to its read, unless something in
between changes what it reads. Look at the branches it then lies behind: a
`local.tee` that moves along is missing on the way that leaves.

Then give the locals that a phi is copied between one place, if no store
overwrites a value of the other that is still wanted. A loop whose next values
are made for its variables alone has no copies at its end. What is left are
blocks that nothing branches to, branches to where control gets anyway and
tests over another branch. Drop them and count the depths again. Where the end
of a region leads to another end or to a branch, go on from there at once
(`600-ends-that-lead-on`).

A way out of a test that only brings some values along needs no arm of its own:
store them before the test's branch and leave with that one
(`600-copies-before-a-branch`). The way on must not want what they overwrite,
which a phi of a later block never does and a loop's variable may. Decide this
when the locals are joined, because a store that comes early keeps two of them
apart. Leave it out in loops, where the way on would store them in each round
for nothing. A row of tests then stores one constant again and again. Keep the
first store, and none for a zero in a local that has had no other value. Two opposite
shifts, a product with a power of two and a comparison with zero each have
one shorter instruction; a shift needs no mask for its count and a narrow
store none for its value.

LowIR gives a comparison and an extended length 64 bits, but Wasm compares,
branches and indexes with 32. Keep a value whose upper half is always zero in
an `i32` local and extend it only where all 64 bits are read, which includes
a reinterpretation as `f64` (`600-narrow-wide-values`). Where addresses have
64 bits, an index is better left wide.

## Distinguish representations and index spaces

An `i32` value may represent a signed integer, an unsigned integer, a memory
address or a function-table index. Their identical storage width does not
make their uses interchangeable. Null function pointers and table element
placement must agree across separately compiled objects.

Preserve narrow signedness at calls and memory accesses. Wide integers and
binary128 values need legalization and ABI handling even when arithmetic is
supplied by helpers. Source `long double` on Wasm is not an x87 value with a
different byte count. Reuse constant/soft-float work only where its format and
rounding agree with the target. Keep wide integer values typed through
optimization, then legalize operations and helper calls at the target boundary.
Joining tests of the two halves of a float gives a test of its 64 bits. The
operand of that test is an `i64`, so reinterpret the float
(`600-float-by-its-halves`).
A helper call needs the same argument/result classification as an ordinary
call, including hidden results; splitting a value must preserve carries,
signed comparisons and shifts at the word boundary.

Address arithmetic wraps at 32 bits, so a constant step of 4294967280 bytes
goes 16 bytes back. The offset that a load or a store holds is added without
wrapping, and a sum past the end of memory traps. Put a constant step into an
access only if it goes forward (`600-steps-back`).
The base that is left must also be an address before the step. In
`rows[3][i]`, that holds for the scaled `i` alone only if you can show that
`i` is small and not negative, as for a widened byte or the upper bits of a
word (`600-table-rows-take-memory-offsets`).

Keep section indices, symbol identities, function indices, table entries,
types, tags and linear-memory addresses distinct while constructing objects.
A relocation points to an encoded field, whose reserved size and signedness
matter. Finalizing one section can change later offsets, so decide lengths
without repeatedly rebuilding the complete module.

## Reuse optimizations with target-aware costs

Constant propagation, dead-code removal, inlining and memory reasoning remain
useful. Audit their type widths and semantic assumptions first. Then ask if a
rewrite is profitable for this target. Sinking an address can reduce native
register pressure but repeat explicit shift/add work on Wasm. A larger switch
table or an unrolled loop can reduce branches while increasing module size.
Code size counts more than on a host, because the engine compiles the whole
module before it runs and each copy of a callee again: limit inlining as you
do natively, not more generously (`600-larger-callees-stay-calls`).
Other tests a native table needs are part of the instruction here: `br_table`
goes to its last entry for every index outside. Test the range before it only
for an `i64` selector, whose high half the table does not see, and not even
then if the default is unreachable (`600-switch-over-every-value`).
A switch with two targets needs no table if its cases lie within 64 values. Shift a
constant, which has a bit for each value, by the selector and test the lowest bit.
A shift counts modulo the width, so the range needs its test here
(`601-bitmask-switch-and-byteswap`).

A frame whose size is known needs one local for its address, since the stack
pointer before it is that plus the size. Compare the address with the end of the
stack before the function writes to it (`602-fixed-frame-and-result-nrvo`).

Do not widen or speculate a load solely because a host CPU tolerates it. A new
out-of-bounds access may trap. Preserve volatile effects and the distinction
between a C++ exception, undefined source behavior and a runtime trap.
Floating rewrites must retain the required NaN, signed-zero and rounding
behavior unless the program explicitly permits otherwise.

## Check the boundary in both directions

Keep a function's static linking name, host module/field and public export
names distinct. Carry bindings with its complete typed signature through
LowIR. Public exports are reachability roots even when no function in the
module calls them; an imported function may also be re-exported.

Keep Wasm globals distinct from C++ objects in linear memory. Constant
initializers can refer to earlier immutable globals or function identities.
Weak/COMDAT selection may change those dependencies, so preserve their typed
references and order the selected definitions before encoding. Do not copy an
input's numeric indices into a merged module.

Small mixed-object tests expose ABI mistakes more clearly than a large
program. Vary caller and callee producer, singleton versus padded aggregate,
direct versus indirect call, varargs, and wide parameters/results. Test
initialization and cleanup as observable sequences, including exceptions that
cross translation units.

Use LLVM's output to understand a difference, then reduce it to a semantic
test with a clear expected result. An independent validator checks module
structure, not source correctness; an executable that returns the right value
once does not establish interoperability or persistent-state behavior.

Compare performance with the same engine and settings. Separate compilation,
module instantiation and repeated kernel execution, and consume computed
results. A local-count reduction or shorter module is useful evidence, but
measure runtime before concluding that it improved execution.
