#!/usr/bin/env python3
"""Install the released urustc that builds this workspace in place of rustc.

released_compiler.json names the release and the digest of each Linux archive. The
folder gets the release and its Rust libraries, built from the `rust-src`
component of the toolchain. Cargo then compiles with the path that is printed:

    RUSTC=$(python3 tools/released_compiler.py target/released) cargo build --release

Each further argument is a target whose libraries are built too. The one of
WASI needs WASI_SDK_PATH. With `--compiler FILE` the folder gets that urustc in
place of a release: tools/macos.sh compiles one for a Mac.
"""
import argparse
import json
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tarfile
import urllib.request

from check_release import rust_sources
from release import TARGETS, digest

PINNED = json.loads(Path(__file__).with_name('released_compiler.json').read_text())
RELEASES = 'https://github.com/urustc/urustc/releases/download'


def archive_name():
    """The name and the digest of this computer's archive."""
    host = platform.system(), platform.machine()
    for name, sha256 in PINNED['archives'].items():
        if TARGETS[name] == host:
            return f"urustc-{PINNED['tag']}-{name}.tar.gz", sha256
    raise SystemExit(f'No released urustc runs on {" ".join(host)}: name one with --compiler')


def release(folder):
    """The folder that the release is unpacked in, below `folder`."""
    name, sha256 = archive_name()
    archive = folder / name
    folder.mkdir(parents=True, exist_ok=True)
    if not archive.is_file():
        url = f"{RELEASES}/{PINNED['tag']}/{name}"
        print(f'Downloading {url}', file=sys.stderr)
        partial = archive.with_suffix('.part')
        with urllib.request.urlopen(url, timeout=120) as source, partial.open('wb') as sink:
            while block := source.read(1 << 20):
                sink.write(block)
        partial.rename(archive)
    if digest(archive) != sha256:
        raise SystemExit(f'{archive} is not the archive that released_compiler.json names')
    root = folder / name.removesuffix('.tar.gz')
    if not root.is_dir():
        with tarfile.open(archive) as tar:
            tar.extractall(folder, filter='data')
    return root


def install(folder, targets, compiler=None):
    if compiler:
        root = folder
        (root / 'bin').mkdir(parents=True, exist_ok=True)
        shutil.copyfile(compiler, root / 'bin/urustc')
        (root / 'bin/urustc').chmod(0o755)
    else:
        root = release(folder)
    compiler = root / 'bin/urustc'
    sources = root / 'lib/rustlib/src/rust'
    if not sources.exists():
        sources.parent.mkdir(parents=True, exist_ok=True)
        sources.symlink_to(rust_sources(), target_is_directory=True)
    for target in (None, *targets):
        chosen = ['--target', target] if target else []
        subprocess.run([compiler, *chosen, '--urustc-build-sysroot'], check=True, stdout=sys.stderr)
    return compiler


def main():
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('folder', type=Path)
    parser.add_argument('targets', nargs='*')
    parser.add_argument('--compiler', type=Path, metavar='FILE')
    args = parser.parse_args()
    print(install(args.folder.resolve(), args.targets, args.compiler))


if __name__ == '__main__':
    main()
