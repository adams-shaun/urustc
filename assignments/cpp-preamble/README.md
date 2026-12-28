# Reuse declarations and type facts across C++ translation units

Two clients include the same header. Which syntax decisions and type facts can you reuse while each client owns its own names and types? Implement two small functions and a bounded table in safe Rust. Run the 15 tests with a Rust toolchain and no network access.

```sh
cargo test --offline --locked
```

The starter compiles. It declines every lookup. Three tests pass initially. Edit only **src/declaration_match.rs** and **src/preamble_facts.rs**. The optional C++ integration lab at the end is independent of the Rust exercise.

## Optional PA4 exercise in rescanning one token

A macro with a single ordinary token in its replacement list can emit that token without running a loop over the list. The token can itself name a macro. Predict the three results below before trying the preprocessor.

```cpp
#define NEXT CALL
#define CALL(x) x
#define FIXED(unused) VALUE
#define VALUE 4
NEXT(3)
FIXED(0)
#undef VALUE
#define VALUE 8
FIXED(0)
```

Use the replacement token's role to distinguish a literal token such as `VALUE` from a parameter such as `x`. Preserve the location and spacing of the invocation, the set of macros currently disabled and normal rescanning. Count calls to your general substitution loop with the shortcut on and off. Verify that `NEXT(3)` still expands to `3`, that the two `FIXED` calls see different definitions, and that `#define LOOP LOOP` stops after one expansion. Try stringizing the result through a second macro to expose lost spacing.

Now try an alternative rule. Let the ordinary substitution loop handle every function-like macro. For an object-like macro, check the recorded paste flag before walking its tokens directly. Compare the two rules on these definitions.

```cpp
#define VALUE 8
#define JOINED VAL ## UE
#define EXPR (JOINED + VALUE)
#define EMPTY
EXPR EMPTY
```

Which expansion needs token pasting? Which needs a second scan? Verify that the expanded expression contains two eights. Check that an empty expansion preserves separation between adjacent words. Measure the single-token and object-like versions separately with the same headers.

### Measure the cost of recording header tokens

Generate two clients with a shared header, then give each client a different header of the same size. Repeat with four clients. Compare preprocessing alone with compiling objects. Count the tokens recorded and replayed, and compare the output of each client with a separate invocation. Which cost does a client pay when its header is never used again?

Limit the recording to a short prefix. Use a dense array initializer followed by a macro that each client defines differently. When the prefix ends, the scanner must resume at the next byte. Check that each client sees its own macro value. Then overwrite the header in place with the same number of bytes and a different initializer. Explain why a file identity and a byte count cannot prove a hit.

## PA5 exercise in matching a complete declaration

The parser has already accepted a run of simple declarations in one file. One entry describes this prototype, including its final semicolon.

```cpp
int read(int *);
```

The next file might contain `int read(int *) = delete;` or `int real(int *);` at the same token offset. Decide which token first disproves the match in each example. The file name, line number and offset alone cannot prove it.

Implement `matches_declaration` in **src/declaration_match.rs**. The caller supplies a non-consuming lookahead function and a description of **one** successfully parsed declaration. The caller is responsible for limiting reuse to grammar that requires no local lookup, such as a fundamental type with an ordinary identifier and unnamed parameters. The matcher never changes scopes or allocates syntax nodes.

1. Reject an empty spelling or a name index outside the slice without looking at the input. The producer includes every token through the semicolon. It places a placeholder at the single name slot. Its value has no meaning.
2. Call `peek` once per offset in increasing order starting at zero. Only a `Name` with exactly the supplied bytes matches the name slot. At every other slot require `Simple` with the expected kind. `Other` covers unsupported input and end of file.
3. Return `Ok(false)` on the first mismatch, or propagate the first error unchanged. Never demand a later token in either case. Return `Ok(true)` only after matching the whole slice. Stop before the next declaration.
4. Explain how the caller can handle a run of three declarations when the middle one changes. Draw where ordinary parsing resumes and where the next lookup is allowed. A different token count can change the next starting offset.

Run `cargo test --offline --locked sequence_cases` for seven checks. They cover a complete prototype, the identifier slot, a changed terminator, input errors, bad metadata, a changed middle declaration and a name after two specifiers. A matcher that always declines reuse fails the successful matches.

On a hit the compiler can skip the grammar decisions for that declaration. It still builds local nodes, uses the current token positions and visibility pragma, binds the local identifier, and checks the result semantically. A type containing a client-defined name goes through the ordinary grammar. The PA6 exercise below is independent.

For an optional timing experiment, give the first client 2,000 prototypes with client-defined parameter types. Compare the work of trying every declaration with stopping after 128 unsuccessful candidates. Next, give two more clients the same short header containing two eligible prototypes. The first client must finish parsing, the second must still be able to record a run, and the third should replay it. Check the hit count as well as the output.

### Optional PA5 exercise in avoiding a speculative parse

A parser might try to read every member as a constructor, destructor or conversion function. That trial can save and restore the parser state, read a name and build temporary nodes. Find a cheap way to rule out impossible trials. This optimization can pay off even in the first file of an invocation.

```cpp
typedef int Count;
struct Meter {
    Count value;
    int read() const;
    explicit Meter(Count);
    ~Meter();
    operator int() const;
};
Meter::Meter(Count n) : value(n) {}
```

1. Mark the first token of each declaration that lets you rule out all three special forms. Which decisions need more than the first token?
2. Add a filter immediately before the trial, after leading attributes. Examine only tokens already needed to distinguish these declarations. Leave the full grammar responsible for ambiguous prefixes. Include parenthesized names, qualified template names and C++17 deduction guides in your review.
3. Count attempted trials in a test build. A class with 100 repetitions of `Count fieldN;` and 100 repetitions of `int readN();` should start no special-member trials for these 200 members. Verify that constructors, destructors and conversions still produce their own nodes. Compare diagnostics on an incomplete constructor and AST output on the valid example.

Measure this change separately from replay. Compare both one client and eight clients against the same control. A parser that recognizes a declaration earlier can make each cache hit worth less.

#### Look through a short prefix

Compare `static inline Api::Count read();` with `inline Api::Meter::Meter() {}`. Both can start with a function specifier and a qualified name. Which token first rules out a special member in the first example? What changes if the second example reads `inline Api::Meter::~Meter() {}`?

Give the filter a fixed lookahead budget. Return to the full grammar if you run out of tokens in that budget, meet an attribute or reach uncertain template arguments. The filter must never consume the declaration. Test a constructor with a conditional `explicit`, a qualified conversion operator and a malformed declaration. Compare each syntax dump or error with the unfiltered parser.

#### Check the binding before looking through template arguments

Compare the ordinary return type with the qualified constructor below.

```cpp
struct Item {};
template<class T> struct Box { Box(); };
inline Box<Item> read();
template<class T> Box<T>::Box() {}
```

Look up the first name in the current scope. Why would remembering that `Box` was once a template be insufficient? Give an example that hides it in an inner scope. Explain which token after `>` keeps the constructor interpretation possible.

Experiment with a bounded check for a known type template and one to four simple identifier arguments. Check each separator before fetching another token. For `Api::Box<Item>`, resolve `Api` as a namespace before looking up `Box` there. Hand class or dependent qualifiers, longer paths, nested arguments, packs, expressions and uncertain cases back to the grammar. Compare the number of trials for 100 declarations like `read` with the number for 100 qualified definitions. Include the lookup cost in the measurement.

Try `template<class> struct X {}; X<,> @`. The comma must still be diagnosed first. Knowing that `X` names a template does not prove that the argument list is valid.

In GNU mode try `inline __attribute__::X @` and `template<class> struct X {}; X<__real> @`. Both GNU spellings arrive as identifiers. The first introduces an attribute and the second needs an operand. Explain why the grammar must see `::` or `>` before the lexer reaches `@`. Repeat the check with an unterminated comment and a later `#error`.

#### Build a single name directly

A parser can collect components in a temporary list for `Api::Count` and `Box<T>`. Does it need that list for `Count`? Look at the token after the identifier before choosing. Leave special operands such as `__typeof__(x)` to the full grammar.

Try a direct construction for one component. Use the same final lookup as the general path. In particular, keep the source location, shadowing, template-parameter and pack uses, and any conflict between possible readings. Compare these declarations and expressions with the general path enabled throughout.

```cpp
typedef short Item;
namespace Api { typedef long Item; }
template<class... Ts> struct List {};
template<class... Ts> struct Row {
    List<Ts...> data;
    Item first;
    Api::Item second;
};
int pick(Item n) { int Item = n; return Item < 1 ? 0 : Item; }
```

Explain why the last `Item` denotes a value even though the first one names a type. Count entries into the component-list builder on a large input. Require that a plain name saves one temporary list and that the compiler still produces the same syntax tree and diagnostics.

#### Use a delimiter to rule out a second parse

Read each declaration below. Mark the first token that tells you whether a parameter has a name. Decide when a type argument needs an abstract declarator and when a name could start a pointer to a member.

```cpp
typedef short Count;
template<class... Ts> struct List {};
struct Point { Count x; };
typedef List<Count, Count*, Count (*)(Count)> Types;
int apply(Count, const Count *p, Count &, Count &&n, int = 1);
int select(Count Point::*member, Count (*fn)(Count));
```

1. Instrument the parser to count attempts that can rewind. Compare 100 prototypes like `apply` with 100 like `select`. A parameter ending just after its type needs no trial. Check that `=` still introduces a default argument. For a pointer to a member or a nested function declarator, keep the full grammar available.
2. Compare the trees with the control. Check the missing name, reference kind, enclosing scope and nesting limit. Add a parameter pack and a nested template ending in `>>`. Explain why the same stopping rule cannot apply to every `>` in an expression.
3. Try `int X; X<foo, bar> ;` and replace the final semicolon with `@`. A scan for a possible template can request the invalid token too soon. The first error must still point at the second `X`. Repeat with an unterminated comment and a following `#error` directive. A faster run that changes which error appears first fails this exercise.

### Optional PA5 exercise in matching both braces

Use the declaration matcher to decide whether a complete body can be reused. Start with a named class or namespace containing two to sixteen declarations. Allow fundamental types, simple prototypes with unnamed parameters and class access labels. Keep the ordinary parser for a body that contains an initializer, a definition, a named type or unsupported syntax.

```cpp
namespace Api { typedef unsigned Index; int read(const char *, int); }
struct Entry { public: typedef short Index; int key; char tag; };
struct Local { Client first; Client second; };
```

The caller has consumed the opening brace and established the current scope. Use the scope kind and its name to find a candidate. Validate every expanded token through the closing brace before installing declarations. On failure, leave the parser at the start of the body with the scope unchanged. On success, create local nodes, register the typedef in the current scope and let the caller consume the brace.

Predict the number of complete hits for a second client in each row. Explain how to distinguish a cache miss from an implementation that silently reparses everything.

| Change in the second client | Expected behavior |
|---|---|
| Add `int pad;` before the include | Both eligible bodies still match |
| Change only the last field to `long long tag;` | Reuse the namespace only |
| Append a field immediately before the closing brace | Reject the class before publishing its typedef |
| Define `Client` as `double` instead of `char` | Resolve the named type in the current unit |
| Change the last field to `char tag = ;` | Report the same error as a separate compile |

Count hits and compare single-file and batched objects. Also count the total number of tokens in matching bodies and the subset supported by your rules. Repeated text alone gives no guarantee of reusable syntax.

## PA6 exercise in reusing a type fact

First predict the result.

Suppose a shared header declares these types and objects.

```cpp
typedef unsigned long long Word;
typedef const unsigned int Count;
extern Client value;
```

In one source file, `Client` is an alias for `char`. In another, it is an alias for `double`. Each file also owns a separate type table and a different set of source locations.

The first two sequences consist of keywords. A successful answer can travel as a fundamental type tag, qualifiers and declaration flags. The second client looks up the tag in **its own** type table, applies the qualifiers and creates its own alias. The third declaration depends on name lookup. Reusing the first client's answer for it could change object size and calling convention.

### Type table contract

The supplied test adapter plays the parts of the parser and semantic analyzer. It passes keyword IDs after macro expansion. The caller selects one language, dialect and target, and creates a fresh table for that invocation. The caller checks declarations and records a fact only after successful resolution.

1. Implement `Key::new`. Accept one to four nonzero byte IDs. Reject an empty or longer sequence, zero, or any `None`. A `None` represents something requiring local analysis, such as an alias name, a class definition or an operand. Preserve order, length and repetitions exactly in at most four bytes. The resolver must still see a repeated specifier that makes a declaration invalid.
2. Implement `TypeFacts::default`, `lookup` and `remember`. Start empty. A hit returns every bit of the last stored `TypeFact` for that exact key. A zero base tag and an all-zero fact are valid. Each immediate read after a write must succeed. Overwriting the same key replaces the entire answer. Keep tables independent.
3. Use up to 2,048 bytes of fixed inline storage. Keep the table safe to share between threads. Use no heap, global table, locks or unsafe code. You may evict a colliding key. An eviction must result in a miss. Storing only a hash can silently substitute a different type.
4. Repeated clients asking only for the same valid sequence should invoke resolution once. Return a portable fact. The client supplies its own type handles, location, name bindings and diagnostics.

One possible design uses a single `AtomicU64` per slot. Decide what marks an empty slot, how an index is chosen and which bits prove that a candidate entry belongs to this request. Explain why reading one complete record suffices. No other data should depend on a successful lookup to become visible.

### How the eight type tests grade you

| Check | Bug it catches |
|---|---|
| Reject unsupported keys | Dropping a name or truncating a long sequence |
| Preserve sequence identity | Treating `long` and `long long` as equal |
| Round trip all fields | Losing a qualifier, a declaration flag or a zero value |
| Change only the modifiers | Reconstructing declaration flags from the base type and qualifiers |
| Separate invocations | Leaking the first client's configuration |
| Insert 4,096 distinct keys | Accepting a collision as a hit |
| Replay eight clients | Always missing, resolving twice or retaining a local handle |
| Check representation | Exceeding the storage budget or losing thread safety |

For your review, supply one counterexample to an invalid key and explain which work still occurs after a hit. A time threshold is unnecessary for these tests.

## Optional integration lab for compiler students

Use a Linux x86-64 build of the C++ driver with multi-input `-c`, `-MD`, `-fsyntax-only` and GNU C++11 support. The script only uses the Python standard library and a temporary directory.

```sh
python3 check_clients.py /path/to/urc
```

The script compiles four batches in both orders at O0 and O3. One varies aliases, includes and packing. It also checks a single replacement token that becomes a function-like invocation and another that reads a later macro definition. The second changes the name, type and terminator inside a declaration run. The third exercises the class and namespace cases above. The fourth combines qualified special members, template arguments, parameter declarators and a name that changes meaning. The script checks three malformed endings on each of twelve prefixes in syntax-only mode, covering hidden names, incomplete argument lists, GNU attributes and unary operators. Each batch must match the objects and dependency files from separate invocations. All four invalid clients must produce the same diagnostics alone and after a successful client. These checks establish correctness. Use the Rust tests to demonstrate actual reuse.

Use the exercise in stages as you work through the C++ handouts.

| Stage | What to implement or verify |
|---|---|
| PA4, preprocessing | Remember successful angle searches with the directory index. Test a repeated include, a missing header and `#include_next`. Keep guards and macros local. |
| PA5, syntax | Reuse clean source token spans only for matching source bytes and lexical settings. Check offsets after an inactive branch, line splices and remapped lines. Re-intern names in each unit. Match complete declarations only after expansion and check a changed final token. |
| PA6, types and lookup | Use the table above after preprocessing. Vary a macro that expands to a keyword sequence. Keep aliases, dependent names, attributes and diagnostic locations local. |
| PA27, host objects | Run the two input orders and the separate controls. Change packing, a typedef and a macro independently. Compare dependency files as well as objects. |
| PA36, performance | Measure one, two, eight and 32 clients with and without a shared header. Hold inputs and compiler binaries fixed. Calibrate with two control runs, then use ABBA and BAAB. Record instructions, elapsed time, peak memory, misses and hits. Verify output equality before comparing costs. |

**Extension.** Design a cache for an entire typed preamble. List which includes, failed searches, macros, pragmas, source positions, declarations and target settings must agree before import. Show one example in which the same header bytes yield different types. A whole preamble needs a separate proof of compatibility beyond this exercise.
