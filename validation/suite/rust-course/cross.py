"""Compile for another target than this computer's, link with its linker, and run its programs.

Cargo's variables `CARGO_TARGET_<TARGET>_LINKER` and `CARGO_TARGET_<TARGET>_RUNNER` name the
tools. Without them the usual ones are looked for. A computer of the target needs neither.
"""
import json
import os
from pathlib import Path
import shutil

from cargo_suite import Pinned, plain, same
from installed import (HERE, HOST, Failure, Target, clean_environment, compile_program, execute,
                       hosted, install_for, shown)

# Modules for WASI are linked by the compiler itself.
LINKERS = {'aarch64-unknown-linux-gnu': (
    ['aarch64-linux-gnu-gcc'], ['clang', '--target=aarch64-linux-gnu', '-fuse-ld=lld'])}
RUNNERS = {'aarch64-unknown-linux-gnu': (['qemu-aarch64', '-L', '/usr/aarch64-linux-gnu'],),
           # The folder that a program starts in is the only one it may open.
           'wasm32-wasip1': (['wasmtime', 'run', '--dir=.'],)}
# How a C program is compiled and linked for a target whose linker is no C compiler.
COMPILERS = {'wasm32-wasip1': (['$WASI_SDK_PATH/bin/clang', '--target=wasm32-wasip1'],)}
# Wasmtime's status for a module that a trap ended.
ABORTS = {'wasm32-wasip1': 134}


def tool(target, kind, usual):
    """The command that a variable of Cargo names, or the first of the usual ones here, by its path:
    a program runs without any variable, so without `PATH` too."""
    variable = f"CARGO_TARGET_{target.upper().replace('-', '_')}_{kind}"
    named = os.environ.get(variable)
    for command in [named.split()] if named else usual:
        if path := shutil.which(command[0]):
            return [path, *command[1:]]
    names = ' or '.join(command[0] for command in usual)
    raise Failure(f'programs for {target} need {names}, or another command in {variable}')


def tools(name):
    """How programs for the target `name` are linked and run."""
    if name == HOST.name:
        return HOST
    linking = ()
    if name in LINKERS:
        linker, *options = tool(name, 'LINKER', LINKERS[name])
        linking = (f'-Clinker={linker}', *(f'-Clink-arg={option}' for option in options))
    runner = tuple(tool(name, 'RUNNER', RUNNERS[name]))
    return Target(name, linking, runner, ABORTS.get(name, HOST.abort))


def other_target(driver, target, folder):
    """A library for one target is refused in a program for the other."""
    known = (HOST.name, target.name) if target != HOST else (HOST.name, 'x86_64-unknown-linux-gnu')
    (folder / 'part.rs').write_text('pub fn one() -> u32 { 1 }\n')
    (folder / 'main.rs').write_text('fn main() { std::process::exit(part::one() as i32) }\n')
    compile_program([driver, '--crate-type=rlib', 'part.rs'], folder)
    compile_program([driver, f'--target={known[1]}', '--extern=part=libpart.rlib', 'main.rs'], folder,
                    status=1, message=f"couldn't find crate `part` with expected target triple {known[1]}")


def c_compiler(target):
    if target == HOST:
        return ['cc']
    if target.name in COMPILERS:
        return tool(target.name, 'CC', [[os.path.expandvars(word) for word in command]
                                        for command in COMPILERS[target.name]])
    return tool(target.name, 'LINKER', LINKERS[target.name])


def static_library(driver, target, source, folder):
    """A C program uses a static library, and is linked with what the compiler says that it needs."""
    for level in '03':
        compile_program([driver, f'--target={target.name}', '--edition=2024', '--crate-type=staticlib',
                         f'-Copt-level={level}', '--print=native-static-libs=needs', source / 'lib.rs'], folder)
        compile_program([*c_compiler(target), source / 'main.c', 'liblib.a', '@needs', '-o', 'program'], folder)
        result = execute([*target.runner, folder / 'program', 'sea', 'river'], folder, clean_environment())
        if result.returncode:
            raise Failure(f'the C program exited {result.returncode}: {shown(result.stderr)}')
        same(f'the C program at -O{level}', (source / 'expected.txt').read_text(), result.stdout.decode())


def own_startup(driver, target, folder):
    """A build may name the startup code and the C library itself, as objects and archives for the linker."""
    library = Path(os.environ['WASI_SDK_PATH']) / 'share/wasi-sysroot/lib' / target.name
    (folder / 'main.rs').write_text('fn main() { println!("{}", std::env::args().count()) }\n')
    arguments = ['-Clink-self-contained=no', f'-Clink-arg={library}/libc.a', '-Clink-args=-z stack-size=65536', 'main.rs']
    compile_program([driver, f'--target={target.name}', f'-Clink-arg={library}/crt1-command.o', *arguments], folder)
    result = execute([*target.runner, folder / 'main.wasm'], folder, clean_environment())
    same('the program', '1\n', result.stdout.decode())
    compile_program([driver, f'--target={target.name}', *arguments], folder, status=1, message='_start')


def workspace(driver, target, source, folder):
    """Cargo builds a script and a macro for the host, and the rest of `source` for `target`."""
    shutil.copytree(source, folder / 'workspace')
    variable = f"CARGO_TARGET_{target.name.upper().replace('-', '_')}"
    env = clean_environment(RUSTC=str(driver), CARGO_HOME=str(folder / 'home'), CARGO_TERM_COLOR='never',
                            CARGO_TARGET_DIR=str(folder / 'target'))
    if target.linking:
        env[f'{variable}_RUSTFLAGS'] = ' '.join(target.linking)
    if target.runner:
        env[f'{variable}_RUNNER'] = ' '.join(target.runner)
    declared = json.loads((source / 'expected.json').read_bytes())
    for command, text in declared.items():
        verb, *rest = command.split()
        if verb == 'invoke':
            # A host calls a function of a module that has no `main`.
            module, function, *numbers = rest
            path = folder / 'target' / target.name / 'debug' / f'{module}.wasm'
            result = execute([*target.runner, '--invoke', function, path, *numbers], folder, env)
            if result.returncode:
                raise Failure(f'{command} exited {result.returncode}: {shown(result.stderr)}')
            same(command, text, result.stdout.decode())
            continue
        result = execute([Pinned().cargo, verb, '--offline', '--locked', '--quiet',
                          '--target', target.name, *rest], folder / 'workspace', env, timeout=600)
        if result.returncode:
            raise Failure(f'cargo {command} exited {result.returncode}: {shown(result.stderr)}')
        same(f'cargo {command}', text, plain(result.stdout))


def cross(lesson):
    """The checks of a lesson about one target, with the earlier lessons' programs for it."""
    suite = json.loads((lesson.group / 'tests/suite.json').read_bytes())
    target = tools(suite['target'])
    driver = install_for(lesson.compiler, target)
    tests = lesson.group / 'tests'
    for path in sorted(tests.glob('hosted-*.json')):
        yield str(path.relative_to(lesson.group)), lambda work, path=path: hosted(driver, path, work, target)
    yield 'another target', lambda work: other_target(driver, target, work)
    yield 'tests/spec/from-c', lambda work: static_library(driver, target, tests / 'spec/from-c', work)
    if target.name == 'wasm32-wasip1':
        yield 'startup code of its own', lambda work: own_startup(driver, target, work)
    yield 'tests/workspace', lambda work: workspace(driver, target, tests / 'workspace', work)
    left_out = {name for names in suite['left_out'].values() for name in names}
    outputs = suite.get('outputs', {})
    rows = json.loads((HERE / 'catalog.json').read_bytes())['lessons']
    for row in rows[:[row['feature'] for row in rows].index(suite['stage'])]:
        if row['suite'] == 'cross':
            continue
        folder = lesson.group.parent / row.get('directory', row['feature'])
        for path in sorted((folder / 'tests').glob('hosted-*.json')):
            name = f"{row['origin']}/{path.stem.removeprefix('hosted-')}"
            if name in left_out:
                left_out.remove(name)
                continue
            yield (str(path.relative_to(lesson.group.parent)),
                   lambda work, path=path, name=name:
                   hosted(driver, path, work, target, outputs.get(name)))
    if left_out:
        raise Failure(f"no program has the name {', '.join(sorted(left_out))}")
