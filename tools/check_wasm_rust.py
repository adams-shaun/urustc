#!/usr/bin/env python3
"""Compare the WASI compilers with native ones: the same sources must give the same files.

Both urustc commands build the installed libraries, core and std among them, and
two hosted programs of every Rust lesson that has some, which the native one
compiles on several threads. Both reuse a unit that has not changed. Both urc commands compile sizes that need more than
32 bits, as urustc does too. Files, exit codes and diagnostics must agree. Both
urustc commands also link the programs of the lesson rust-wasi into modules.
With --threads, a urustc.wasm that is built with threads works on several too.
Wasmtime, or Node for one with threads, must be on the PATH, and WASI_SDK_PATH
must name a WASI SDK.
"""
import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory

from check_release import require, rust_sources

ROOT = Path(__file__).resolve().parents[1]
WASI = 'wasm32-wasip1'
LEVELS = (0, 3)
# The deepest course programs need more than wasmtime's default of 512 KiB.
STACK = 'max-wasm-stack=16777216'

# Sizes that need more than 32 bits, in the program and in its constants.
WIDE = """use std::mem::{offset_of, zeroed};
#[repr(C)] pub struct Wide { head: [u8; 5_000_000_000], pub tail: u64 }
pub static mut ZEROED: [u8; 3 << 30] = unsafe { zeroed() };
pub static mut PAST: [u8; (4 << 30) + 16] = [0; (4 << 30) + 16];
pub static OFFSET: usize = offset_of!(Wide, tail);
pub fn tail(wide: &mut Wide) -> u64 { wide.head[4_294_967_300] = 1; wide.tail }
pub unsafe fn copy(to: *mut u8, from: *const u8) { unsafe { to.copy_from(from, (4 << 30) + 1) } }
"""
# Data that a module with 32-bit addresses cannot hold, and must not cut short.
TOO_LARGE = 'pub static DATA: [u8; (4 << 30) + 16] = [0; (4 << 30) + 16];\n'
WIDE_C = """char zeroed[(4L << 30) + 16];
_Thread_local char own[(4L << 30) + 16];
struct Wide { char head[5000000000]; int tail; } wide;
int *tail = &wide.tail;
asm(".globl far\\n.set far, 0x123456789");
extern char far[];
char *address = far;
"""
# What runs a module, without threads and with them.
WASMTIME = ('wasmtime', 'run', '--allow-precompiled', '-W', STACK)
NODE = ('node', '--no-warnings', ROOT / 'tools/run_wasm_threads.mjs')
# A WASI command has no threads, whatever it is asked for, unless it is built with them.
THREADS = {'URUSTC_THREADS': '8'}


class Compiler:
    """A compiler and its sysroot, which is `sysroot` in every folder it runs in."""

    def __init__(self, name, work, command, host=()):
        self.name, self.command, self.host = name, command, host
        self.sysroot = work / f'{name}-sysroot'
        self.sysroot.mkdir()

    def run(self, folder, *args, folders=(), env=None):
        """`folders` are pairs of a folder and its name for the compiler."""
        command = [self.command]
        if self.host:
            command = [*self.host, '--dir', '.']
            command += [option for path, name in folders for option in ('--dir', f'{path}::{name}')]
            command += [option for name, value in (env or {}).items()
                        for option in ('--env', f'{name}={value}')]
            command.append(self.command)
        else:
            for path, name in folders:
                (folder / name).parent.mkdir(parents=True, exist_ok=True)
                (folder / name).symlink_to(path, target_is_directory=True)
        result = subprocess.run([*command, *args], cwd=folder, env={**os.environ, **(env or {})},
                                stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        for _, name in () if self.host else folders:
            (folder / name).unlink()
        return result.returncode, result.stdout, result.stderr


def files(folder):
    return {str(path.relative_to(folder)): path.read_bytes()
            for path in folder.rglob('*') if path.is_file()}


def same(name, native, wasm):
    """Compares two results: a run's status and text, or a folder's files."""
    if native == wasm:
        return
    if isinstance(native, dict):
        different = sorted(path for path in native.keys() | wasm.keys()
                           if native.get(path) != wasm.get(path))
        raise ValueError(f'{name}: different files {different[:5]}')
    raise ValueError(f'{name}: native {native}\nWASI {wasm}')


def compare(compilers, work, name, commands, source, inputs, env=None, others=()):
    """Runs the commands with each compiler in a folder of its own, which has the
    `inputs` of the folder `source`, and `others` by a link. Returns the exit codes,
    which agree."""
    results = []
    for compiler in compilers:
        folder = work / f'{name.replace("/", "-")}-{compiler.name}'
        (folder / 'out').mkdir(parents=True)
        for path in inputs:
            shutil.copytree(source / path, folder / path)
        folders = [(compiler.sysroot, 'sysroot'), *others]
        runs = [compiler.run(folder, *command, folders=folders, env=env) for command in commands]
        results.append((runs, files(folder / 'out')))
        shutil.rmtree(folder)
    (native_runs, native_files), (wasm_runs, wasm_files) = results
    for native, wasm in zip(native_runs, wasm_runs, strict=True):
        same(name, native, wasm)
    same(name, native_files, wasm_files)
    return [status for status, _, _ in native_runs]


def libraries(compilers, sources, env):
    """Builds the installed libraries as the packages' README files say."""
    for compiler in compilers:
        (compiler.sysroot / 'lib/rustlib/src').mkdir(parents=True)
        for target in ((), ('--target', WASI)):
            status, out, err = compiler.run(compiler.sysroot, '--sysroot', '.', *target, '--urustc-build-sysroot',
                                            folders=[(sources, 'lib/rustlib/src/rust')], env=env)
            require(status == 0, f'{compiler.name} libraries: {(out + err).decode()}')
    native, wasm = [files(compiler.sysroot) for compiler in compilers]
    require(sum(path.endswith('libstd.rlib') for path in native) > 1, 'No standard library for one of the targets')
    same('libraries', native, wasm)
    return len(native)


def programs():
    """Two hosted programs of each lesson, by name."""
    for tests in sorted((ROOT / 'validation/suite').glob('rust-*/tests')):
        yield from sorted(tests.glob('hosted-*.json'))[:2]


def modules():
    """The programs of the WASI lesson that compile."""
    paths = sorted((ROOT / 'validation/suite/rust-wasi/tests').glob('hosted-*.json'))
    return [path for path in paths if not json.loads(path.read_text()).get('compile_error')]


def crates_of(spec):
    """The program's crates, each with the options that name those before it."""
    crates = spec.get('guests') or [{'name': 'main', 'edition': spec['edition'],
                                     'source': spec['source']}]
    externs = []
    for crate in crates:
        yield crate, list(externs)
        externs += ['--extern', f'{crate["name"]}=out/lib{crate["name"]}.rlib']


def environment(spec):
    return {**THREADS, **({'RUSTC_BOOTSTRAP': '1'} if spec.get('rustc_bootstrap') else {})}


def program(compilers, work, path, level):
    spec = json.loads(path.read_text())
    commands = []
    for crate, externs in crates_of(spec):
        commands.append(['--sysroot', 'sysroot', '--crate-type=lib', '--emit=link,metadata',
                         '--crate-name', crate['name'], f'--edition={crate["edition"]}',
                         f'-Cpanic={spec["panic_strategy"]}', f'-Copt-level={level}',
                         *(option for cfg in spec.get('cfg', ()) for option in ('--cfg', cfg)),
                         *externs, crate['source'], '--out-dir', 'out'])
    name = f'{path.parent.parent.name}/{path.stem}-O{level}'
    inputs = {Path(crate['source']).parent for crate, _ in crates_of(spec)}
    codes = compare(compilers, work, name, commands, path.parent, inputs, environment(spec))
    return not any(codes)


def linked(compilers, work, sdk, path, level):
    """A program that the compiler links itself, with the C library of the SDK."""
    spec = json.loads(path.read_text())
    name = f'module-{path.stem}-O{level}'
    options = ['--sysroot', 'sysroot', '--target', WASI, '-Cpanic=abort', f'-Copt-level={level}']
    *libraries, last = [[*options, f'--edition={crate["edition"]}', *externs, crate['source'], '--crate-name',
                         crate['name']] for crate, externs in crates_of(spec)]
    commands = [[*library, '--crate-type=lib', '--out-dir', 'out'] for library in libraries]
    commands.append([*last, '-o', 'out/program.wasm'])
    inputs = {Path(crate['source']).parent for crate, _ in crates_of(spec)}
    codes = compare(compilers, work, name, commands, path.parent, inputs,
                    {**environment(spec), 'WASI_SDK_PATH': 'sdk'}, [(sdk, 'sdk')])
    require(not any(codes), f'{name} failed')


def wide(compilers, work, level):
    source = work / f'sizes-{level}'
    (source / 'wide').mkdir(parents=True)
    (source / 'wide/wide.rs').write_text(WIDE)
    (source / 'large.rs').write_text(TOO_LARGE)
    options = ['--sysroot', 'sysroot', '--crate-type=lib', '--edition=2024',
               f'-Copt-level={level}', '--out-dir', 'out']
    codes = compare(compilers, work, f'wide-O{level}', [[*options, 'wide/wide.rs']],
                    source, ['wide'])
    require(codes == [0], f'Sizes of more than 32 bits failed at -O{level}')
    # (The native compiler can write this one, a file of 4 GB.)
    (source / 'out').mkdir()
    status, _, err = compilers[1].run(source, *options, 'large.rs',
                                      folders=[(compilers[1].sysroot, 'sysroot')])
    require(status == 1 and b'the compiler is out of memory' in err
            and not files(source / 'out'), f'Oversized data at -O{level}: {status} {err.decode()}')


def incremental(compilers, work):
    """The second run finds the unit that the first one kept."""
    source = work / 'reuse'
    (source / 'unit').mkdir(parents=True)
    (source / 'unit/unit.rs').write_text('pub fn unit(list: &[u32]) -> String { format!("{list:?}") }\n')
    command = ['--sysroot', 'sysroot', '--crate-type=lib', '--edition=2024', '-Cincremental=kept',
               '--emit=link,metadata,dep-info', '--out-dir', 'out', 'unit/unit.rs']
    codes = compare(compilers, work, 'reuse', [command, command], source, ['unit'])
    require(codes == [0, 0], f'Incremental builds failed: {codes}')


def wide_c(compilers, work):
    source = work / 'sizes-c'
    (source / 'wide').mkdir(parents=True)
    (source / 'wide/wide.c').write_text(WIDE_C)
    commands = [[f'--target={target}', kind, common, 'wide/wide.c', '-o', f'out/{number}{kind}{common}']
                for number, target in enumerate(('x86_64-linux-gnu', 'aarch64-linux-gnu'))
                for kind in ('-S', '-c') for common in ('-fcommon', '-fno-common')]
    codes = compare(compilers, work, 'wide-c', commands, source, ['wide'])
    require(not any(codes), f'Sizes of more than 32 bits failed in C: {codes}')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('native', type=Path, help='the folder of the native urustc and urc')
    parser.add_argument('modules', type=Path, help='the folder of urustc.wasm and urc.wasm')
    parser.add_argument('--threads', action='store_true',
                        help='urustc.wasm is built with threads (urc.wasm, which has none, is left out)')
    parser.add_argument('--jobs', type=int, default=os.cpu_count())
    parser.add_argument('--work-dir', type=Path, help='where to put the temporary folder')
    args = parser.parse_args()
    require(os.environ.get('WASI_SDK_PATH'), 'Set WASI_SDK_PATH to a WASI SDK')
    sources, sdk = rust_sources(), Path(os.environ['WASI_SDK_PATH']).resolve()
    with TemporaryDirectory(dir=args.work_dir) as temp:
        work = Path(temp).resolve()
        pairs = []
        for tool in ('urustc',) if args.threads else ('urustc', 'urc'):
            module, host = args.modules.resolve() / f'{tool}.wasm', NODE
            if not args.threads:
                compiled, host = work / f'{tool}.cwasm', WASMTIME
                subprocess.run(['wasmtime', 'compile', module, '-o', compiled], check=True)
                module = compiled
            pairs.append((Compiler(f'native-{tool}', work, args.native.resolve() / tool),
                          Compiler(f'wasm-{tool}', work, module, host)))
        compilers, *c_compilers = pairs
        for pair in c_compilers:
            wide_c(pair, work)
        # The libraries are large enough for every thread there may be.
        installed = libraries(compilers, sources, THREADS if args.threads else None)
        incremental(compilers, work)
        with ThreadPoolExecutor(args.jobs) as pool:
            sizes = [pool.submit(wide, compilers, work, level) for level in LEVELS]
            runs = [pool.submit(program, compilers, work, path, level)
                    for path in programs() for level in LEVELS]
            linking = [pool.submit(linked, compilers, work, sdk, path, level)
                       for path in modules() for level in LEVELS]
            for future in [*sizes, *linking]:
                future.result()
            accepted = sum(future.result() for future in runs)
        require(accepted > len(runs) // 2, f'Only {accepted} of {len(runs)} programs compile')
    print(f'{installed} library files, {len(linking)} modules and {len(runs)} compilations agree, '
          f'{accepted} of them accepted')


if __name__ == '__main__':
    main()
