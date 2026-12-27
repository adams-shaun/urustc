"""Optional integration lab. Compare a multi-input C++ driver with itself."""
from argparse import ArgumentParser
from pathlib import Path
from subprocess import run
from tempfile import TemporaryDirectory

HEADER = r'''#pragma once
#include <bounds.h>
#define NEXT CALL
#define CALL(x) x
#define FIXED(unused) VALUE
#define VALUE 4
static_assert(NEXT(3) == 3 && FIXED(0) == 4, "rescan");
#undef VALUE
#define VALUE 8
static_assert(FIXED(0) == 8, "current definition");
#define JOINED VAL ## UE
#define EXPR (JOINED + VALUE)
#define EMPTY
static_assert(EXPR EMPTY == 16, "paste and rescan");
#ifdef WIDE
typedef unsigned long long Word;
#else
typedef unsigned short Word;
#endif
typedef const unsigned int Count;
struct Packet { char tag; Word value; };
static inline int local(Count n) {
    return n + LIMIT + sizeof(Packet) + sizeof(Client) + __LINE__;
}
'''

SOURCES = {
    'a.cpp': '''typedef char Client;
#pragma pack(push, 1)
#include <api.h>
#include <api.h>
#pragma pack(pop)
static_assert(sizeof(Word) == 2 && sizeof(Packet) == 3, "narrow");
int a() { return local(1); }
''',
    'b.cpp': '''#define WIDE
typedef double Client;
#include <api.h>
static_assert(sizeof(Word) == 8 && sizeof(Packet) == 16, "wide");
int b() { return local(2); }
''',
    'bad.cpp': '''typedef char Client;
#include <api.h>
typedef unsigned long long long Bad;
''',
}


RUN = r'''#pragma once
typedef unsigned long Size;
extern int read_value(const char *, int);
extern KIND COUNTER END
extern int finish();
'''

CLIENTS = {
    'one.cpp': ('short', 'left', ';', 2),
    'two.cpp': ('int', 'right', ';', 4),
    'three.cpp': ('short', 'left', '= 3;', 2),
    'broken.cpp': ('short', 'left', '= ;', 2),
}


def sequence_client(name, kind, counter, end, width):
    return f'''#define KIND {kind}
#define COUNTER {counter}
#define END {end}
#include <run.h>
static_assert(sizeof({counter}) == {width}, "client type");
Size {Path(name).stem}() {{ return read_value("x", {counter}) + finish(); }}
'''


BODIES = r'''#pragma once
namespace Api {
    typedef unsigned Index;
    int read(const char *, int);
}
struct Entry {
public:
    typedef short Index;
    int key;
    LAST
};
struct Local {
    Client first;
    Client second;
};
'''

BODY_CLIENTS = {
    'base.cpp': ('char', 'char tag;', ''),
    'shift.cpp': ('double', 'char tag;', 'int pad;'),
    'wider.cpp': ('short', 'long long tag;', ''),
    'longer.cpp': ('long', 'char tag; int extra;', ''),
    'error.cpp': ('int', 'char tag = ;', ''),
}


def body_client(name, kind, last, prefix):
    return f'''{prefix}
typedef {kind} Client;
#define LAST {last}
#include <bodies.h>
static_assert(sizeof(Local) == 2 * sizeof(Client), "local lookup");
Api::Index {Path(name).stem}(Entry::Index i) {{
    return Api::read("x", i) + sizeof(Entry) + sizeof(Local);
}}
'''


NAMES = r'''#pragma once
namespace Api {
    typedef Item Count;
    template<class... Ts> struct List {};
    List<Count> read_list();
    inline List<Count, Item> pair_of_counts();
    template<class T> struct Box { Box(); };
    template<class T> Box<T>::Box() {}
    struct Point { Count x; };
    typedef List<Count, Count*, Count (*)(Count)> Types;
    int apply(Count, const Count *p, Count &, Count &&n, int = 1);
    int select(Count Point::*member, Count (*fn)(Count));
    struct Meter {
        static inline Count read() { return sizeof(Count); }
        explicit Meter(Count);
        operator Count() const;
    };
}
inline Api::List<Item> read_items();
inline Api::Meter::Meter(Api::Count) {}
inline Api::Meter::operator Api::Count() const { return read(); }
'''


def name_client(name, kind, value):
    return f'''typedef {kind} Item;
#include <names.h>
int {Path(name).stem}(Item n) {{
    Api::Meter m(n);
    int Item = {value};
    return Item < 1 ? 0 : Item + static_cast<Api::Count>(m);
}}
'''


def compile_clients(driver, root, level, clients):
    args = [driver, '-std=gnu++11', '-Ifirst', '-Isecond', level, '-MD', '-c', *clients]
    result = run(args, cwd=root, capture_output=True)
    outputs = {}
    for client in clients:
        for suffix in ('.o', '.d'):
            path = (root / client).with_suffix(suffix)
            if path.exists():
                outputs[path.name] = path.read_bytes()
                path.unlink()
    return result, outputs


def check(driver, root, level, clients, invalid):
    expected = {}
    for name in clients:
        result, files = compile_clients(driver, root, level, [name])
        if result.returncode or len(files) != 2 or not all(files.values()):
            raise SystemExit(f'{name} control failed {result.stderr!r}')
        expected.update(files)
    for pair in (clients, clients[::-1]):
        result, files = compile_clients(driver, root, level, pair)
        if result.returncode or files != expected:
            raise SystemExit(f'{pair} changed objects or dependencies {result.stderr!r}')
    bad, _ = compile_clients(driver, root, level, [invalid])
    warm, _ = compile_clients(driver, root, level, [clients[0], invalid])
    if not bad.returncode or not bad.stderr or (bad.returncode, bad.stderr) != (warm.returncode, warm.stderr):
        raise SystemExit(f'invalid sequence or diagnostic changed {bad.stderr!r} {warm.stderr!r}')
    print(f'{level} {clients} both orders and {invalid} passed')


def check_first_error(driver, root, prefix):
    path = root / 'first_error.cpp'
    control = None
    for ending in (';', '@', '/*', '\n#error second'):
        path.write_text(prefix + ending + '\n')
        result = run([driver, '-std=gnu++11', '-fsyntax-only', path.name],
                     cwd=root, capture_output=True)
        if result.returncode <= 0 or not result.stderr:
            raise SystemExit(f'expected a syntax diagnostic for {ending!r}')
        first = result.stderr.splitlines()[0]
        if control is None:
            control = first
        elif first != control:
            raise SystemExit(f'later input changed the first error {control!r} {first!r}')
    print(f'first diagnostic preserved for {prefix!r} with all three endings')


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument('compiler', type=Path)
    driver = parser.parse_args().compiler.resolve(strict=True)
    with TemporaryDirectory() as work:
        root = Path(work)
        for name in ['first', 'second']:
            (root / name).mkdir()
        (root / 'first/api.h').write_text(HEADER)
        (root / 'first/bounds.h').write_text('#include_next <bounds.h>\n')
        (root / 'second/bounds.h').write_text('#define LIMIT 3\n')
        for name, text in SOURCES.items():
            (root / name).write_text(text)
        (root / 'first/run.h').write_text(RUN)
        for name, args in CLIENTS.items():
            (root / name).write_text(sequence_client(name, *args))
        (root / 'first/bodies.h').write_text(BODIES)
        for name, args in BODY_CLIENTS.items():
            (root / name).write_text(body_client(name, *args))
        (root / 'first/names.h').write_text(NAMES)
        (root / 'small.cpp').write_text(name_client('small.cpp', 'short', 'n'))
        (root / 'large.cpp').write_text(name_client('large.cpp', 'long', 'n'))
        (root / 'unknown.cpp').write_text(name_client('unknown.cpp', 'short', 'missing'))
        for prefix in (
            'int X; X<foo, bar> ',
            'template<class> struct X {}; namespace Inner { int X; X<Y> ',
            'template<class> struct X {}; namespace Api { int X; } Api::X<Y> ',
            'template<class> struct X {}; X<,> ',
            'template<class> struct X {}; X<Y,> ',
            'inline __attribute__::X ',
            'struct C { virtual __attribute::X ',
            '#define ATTR __attribute__\ninline ATTR::X ',
            'template<class> struct X {}; X<__real> ',
            'template<class> struct X {}; X<__imag__> ',
            'template<class...> struct X {}; X<Y,__real__> ',
            'namespace Api { template<class> struct X {}; } Api::X<__imag> ',
        ):
            check_first_error(driver, root, prefix)
        for level in ('-O0', '-O3'):
            check(driver, root, level, ['a.cpp', 'b.cpp'], 'bad.cpp')
            check(driver, root, level, ['one.cpp', 'two.cpp', 'three.cpp'], 'broken.cpp')
            check(driver, root, level,
                  ['base.cpp', 'shift.cpp', 'wider.cpp', 'longer.cpp'], 'error.cpp')
            check(driver, root, level, ['small.cpp', 'large.cpp'], 'unknown.cpp')


if __name__ == '__main__':
    main()
