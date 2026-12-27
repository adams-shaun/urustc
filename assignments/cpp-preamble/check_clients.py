"""Optional integration lab. Compare a multi-input C++ driver with itself."""
from argparse import ArgumentParser
from pathlib import Path
from subprocess import run
from tempfile import TemporaryDirectory

HEADER = r'''#pragma once
#include <bounds.h>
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


def check(driver, root, level):
    expected = {}
    for name in ('a.cpp', 'b.cpp'):
        result, files = compile_clients(driver, root, level, [name])
        if result.returncode or len(files) != 2 or not all(files.values()):
            raise SystemExit(f'{name} control failed {result.stderr!r}')
        expected.update(files)
    for pair in (['a.cpp', 'b.cpp'], ['b.cpp', 'a.cpp']):
        result, files = compile_clients(driver, root, level, pair)
        if result.returncode or files != expected:
            raise SystemExit(f'{pair} changed objects or dependencies {result.stderr!r}')
    bad, _ = compile_clients(driver, root, level, ['bad.cpp'])
    warm, _ = compile_clients(driver, root, level, ['b.cpp', 'bad.cpp'])
    if not bad.returncode or not bad.stderr or (bad.returncode, bad.stderr) != (warm.returncode, warm.stderr):
        raise SystemExit(f'invalid sequence or diagnostic changed {bad.stderr!r} {warm.stderr!r}')
    print(f'{level} both orders and the invalid client passed')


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
        for level in ('-O0', '-O3'):
            check(driver, root, level)


if __name__ == '__main__':
    main()
