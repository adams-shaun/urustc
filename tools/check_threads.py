#!/usr/bin/env python3
"""Check that the number of threads shows in nothing that urustc writes.

The hosted programs of the Rust lessons, valid and faulty ones, are compiled with one
thread and with several. Files, LowIR, exit codes and messages must agree. So must those of
generated crates whose errors are far apart, which one thread meets in another order
than several do. A build with a job server gets every token back, after an error too.
"""
import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import shutil
import sys
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
SUITE = ROOT / 'validation/suite'
sys.path.append(str(SUITE / 'rust-course'))
import installed

LEVELS = (0, 3)
# The generated crates without errors.
ACCEPTED = ('sound', 'clashing', 'nested')
TOKENS = 7

SOUND = """pub fn sound_{n}(list: &mut Vec<String>, more: &[String]) -> usize {{
    let mut total = {n};
    for text in more {{
        let copy = text.clone();
        list.push(copy);
        total += list.iter().map(|kept| kept.len()).sum::<usize>();
    }}
    let mut add = |by: usize| total += by;
    add(more.len());
    total
}}
"""
# Another function has the name of the one that resumes unwinding, which changes how that is
# called. A body finds out in its turn, after it asked for its constant.
CLASHING = """unsafe extern "C" {
    #[link_name = "_Unwind_Resume"]
    fn other(v: i32) -> i32;
}
pub fn first() -> i32 { unsafe { other(1) } }
"""
CLEANUP = """pub fn cleanup_{n}(v: &str, call: fn(&'static &'static u32)) -> String {{
    let kept = v.to_string();
    call(&&{n});
    kept
}}
"""
# Whether a unique reference has aliases depends on what its type holds, however deep. The
# first function asks that of a type which holds all that the others ask about: one thread
# has met those by then, and another has not.
LEVEL = 'pub struct L{n}(L{below}, u64);\n'
NESTED = """pub fn nested_{n}(at: &mut L{level}, list: &mut Vec<String>, more: &[String]) -> u64 {{
    for text in more {{
        let copy = text.clone();
        list.push(copy);
        at.1 += list.iter().map(|kept| kept.len() as u64).sum::<u64>();
    }}
    let mut add = |by: u64| at.1 += by;
    add(more.len() as u64);
    at.1
}}
"""
# Errors that the checks of bodies find, each check in a pass of its own.
ERRORS = {
    'loan': 'pub fn e{n}(v: &mut Vec<u32>) {{ let first = &v[0]; v.push(1); let _kept = *first; }}\n',
    'move': 'pub fn e{n}(v: String) -> String {{ let _taken = v; v }}\n',
    'lifetime': "pub fn e{n}<'a, 'b>(v: &'a str, _: &'b str) -> &'b str {{ v }}\n",
    'closure': 'pub fn e{n}(v: String) -> usize {{ let f = move || v.len(); f() + v.len() }}\n',
    'type': 'pub fn e{n}(v: u32) -> bool {{ v }}\n',
}


def crates():
    """Crates of 300 functions, by name: one without errors, and some with several, of one
    kind and of all. The bodies of one differ from what they are alone, and the types of
    another are nested."""
    places = (290, 40, 160)
    kinds = list(ERRORS)
    plans = {'sound': {}, 'mixed': {30 + 50 * i: kind for i, kind in enumerate(kinds[:-1])}}
    plans |= {f'{kind}s': dict.fromkeys(places, kind) for kind in kinds}
    plans['reversed'] = {280 - 50 * i: kind for i, kind in enumerate(kinds[:-1])}
    made = {name: ''.join(ERRORS[plan[n]].format(n=n) if n in plan else SOUND.format(n=n)
                          for n in range(300)) for name, plan in plans.items()}
    made['clashing'] = CLASHING + ''.join(CLEANUP.format(n=n) for n in range(300))
    levels = ''.join(LEVEL.format(n=n, below=n - 1) for n in range(1, 41))
    made['nested'] = 'pub struct L0(u64, u64);\n' + levels + ''.join(
        NESTED.format(n=n, level=n % 31 if n else 40) for n in range(300))
    return made


def result(driver, folder, commands, env):
    """What the commands leave: their codes and messages, the files and the LowIR."""
    out = folder / 'out'
    out.mkdir()
    runs = []
    for index, command in enumerate(commands):
        # What the lowering states does not always show in the code that is made of it.
        kept = env | {'URUSTC_LOWIR_PROGRAM': str(out / f'{index}.lowir')}
        run = installed.execute([driver, *command], folder, kept, timeout=600)
        runs.append((run.returncode, run.stdout, run.stderr))
    files = {str(path.relative_to(out)): path.read_bytes() for path in out.rglob('*') if path.is_file()}
    shutil.rmtree(out)
    return runs, files


def compare(name, one, several, threads):
    for (old, new) in zip(one[0], several[0], strict=True):
        if old != new:
            raise installed.Failure(f'{name}: 1 thread gives {old}\n{threads} threads give {new}')
    if one[1] != several[1]:
        names = sorted(path for path in one[1].keys() | several[1].keys()
                       if one[1].get(path) != several[1].get(path))
        raise installed.Failure(f'{name}: {threads} threads write other files: {names}')


def check(driver, work, name, commands, counts, env):
    """Runs the commands with each number of threads and returns whether they succeed."""
    folder = work / name.replace('/', '-')
    folder.mkdir()
    one = result(driver, folder, commands, env | {'URUSTC_THREADS': '1'})
    for count in counts:
        compare(name, one, result(driver, folder, commands, env | {'URUSTC_THREADS': str(count)}), count)
    folder.rmdir()
    return all(code == 0 for code, _, _ in one[0])


def program(driver, work, path, level, counts):
    spec = json.loads(path.read_bytes())
    guests = spec.get('guests') or [{'name': 'main', 'edition': spec['edition'], 'source': spec['source']}]
    commands = []
    for index, crate in enumerate(guests):
        externs = [option for other in guests[:index]
                   for option in ('--extern', f"{other['name']}=out/lib{other['name']}.rlib")]
        commands.append(['--crate-type=lib', '--emit=link,metadata', '--crate-name', crate['name'],
                         f"--edition={crate['edition']}", f"-Cpanic={spec['panic_strategy']}",
                         f'-Copt-level={level}', *externs, '--out-dir', 'out', path.parent / crate['source'],
                         *(option for cfg in spec.get('cfg', ()) for option in ('--cfg', cfg))])
    env = installed.clean_environment(**({'RUSTC_BOOTSTRAP': '1'} if spec.get('rustc_bootstrap') else {}))
    return check(driver, work, f'{path.parents[1].name}/{path.stem}-O{level}', commands, counts, env)


def generated(driver, work, name, source, counts):
    path = work / f'{name}.rs'
    path.write_text(source)
    command = ['--crate-type=lib', '--edition=2024', '--emit=link,metadata', '--out-dir', 'out', path]
    sound = check(driver, work, name, [command], counts, installed.clean_environment())
    if sound != (name in ACCEPTED):
        raise installed.Failure(f'{name}: the crate {"compiles" if sound else "does not compile"}')
    tokens(driver, work, name, command)


def tokens(driver, work, name, command):
    """The compiler returns what it takes of a job server's tokens."""
    folder = work / f'{name}-tokens'
    (folder / 'out').mkdir(parents=True)
    fifo = folder / 'server'
    os.mkfifo(fifo)
    server = os.open(fifo, os.O_RDWR | os.O_NONBLOCK)
    try:
        os.write(server, b'+' * TOKENS)
        env = installed.clean_environment(CARGO_MAKEFLAGS=f'-j --jobserver-auth=fifo:{fifo}')
        installed.execute([driver, *command], folder, env)
        left = len(os.read(server, 2 * TOKENS))
    finally:
        os.close(server)
    if left != TOKENS:
        raise installed.Failure(f'{name}: {left} of {TOKENS} tokens are back')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('compiler', type=Path)
    parser.add_argument('--threads', type=int, nargs='+', default=[2, 8, 32])
    parser.add_argument('--every', type=int, default=1, help='compile each program whose place is a multiple')
    parser.add_argument('--jobs', type=int, default=max(1, os.cpu_count() // 4))
    parser.add_argument('--work-dir', type=Path, help='where to put the temporary folder')
    args = parser.parse_args()
    driver = installed.with_libraries(args.compiler)
    paths = [path for path in sorted(SUITE.glob('rust-*/tests/hosted-*.json'))
             if json.loads(path.read_bytes())['target'] in (installed.TARGET, installed.HOST.name)][::args.every]
    with TemporaryDirectory(dir=args.work_dir) as temp, ThreadPoolExecutor(args.jobs) as pool:
        work = Path(temp).resolve()
        made = [pool.submit(generated, driver, work, name, source, args.threads)
                for name, source in crates().items()]
        runs = [pool.submit(program, driver, work, path, level, args.threads)
                for path in paths for level in LEVELS]
        failures = []
        for future in [*made, *runs]:
            try:
                future.result()
            except installed.Failure as failure:
                failures.append(str(failure)[:2000])
    accepted = sum(not future.exception() and future.result() for future in runs)
    print('\n'.join(failures))
    print(f'{len(made)} generated crates and {len(runs)} compilations of programs, {accepted} of them '
          f'accepted: {len(failures)} differ with {args.threads} threads')
    return 1 if failures else 0


if __name__ == '__main__':
    raise SystemExit(main())
