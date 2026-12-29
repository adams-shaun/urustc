"""Release integrity and target selection checks without building a compiler."""
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase, mock

from check_release import MACHINES, check_machine
import release
import released_compiler


class Release(TestCase):
    def test_machine(self):
        self.assertEqual(set(MACHINES), {*release.TARGETS, release.WASI})
        with TemporaryDirectory() as directory:
            path = Path(directory) / 'tool'
            for name, (magic, offset, machine) in MACHINES.items():
                path.write_bytes(magic.ljust(offset, b'\0') + machine)
                check_machine(path, name)
                for other in MACHINES.keys() - {name}:
                    with self.assertRaises(ValueError):
                        check_machine(path, other)

    def test_all_archives_must_match_one_revision(self):
        with TemporaryDirectory() as directory:
            assets = Path(directory)
            for kind in (*release.TARGETS, release.WASI, *release.SOURCES):
                path = assets / f'urustc-{release.TAG}-{kind}.tar.gz'
                path.write_bytes(kind.encode())
                release.provenance(path, 'revision')
            release.verify(assets, 'revision')
            self.assertEqual(len((assets / 'SHA256SUMS').read_text().splitlines()), 14)
            with self.assertRaises(ValueError):
                release.verify(assets, 'other')
            path.write_bytes(b'changed')
            with self.assertRaises(ValueError):
                release.verify(assets, 'revision')
            path.unlink()
            with self.assertRaises(FileNotFoundError):
                release.verify(assets, 'revision')

    def test_the_released_compiler_is_pinned_for_both_linux_hosts(self):
        pinned = released_compiler.PINNED
        self.assertRegex(pinned['tag'], r'^v\d+\.\d+\.\d+$')
        self.assertEqual(set(pinned['archives']), {n for n in release.TARGETS if n.startswith('linux')})
        for sha256 in pinned['archives'].values():
            self.assertRegex(sha256, r'^[0-9a-f]{64}$')
        with TemporaryDirectory() as directory, mock.patch.object(
                released_compiler, 'archive_name', return_value=('changed.tar.gz', '0' * 64)):
            (Path(directory) / 'changed.tar.gz').write_bytes(b'changed')
            with self.assertRaisesRegex(SystemExit, 'not the archive'):
                released_compiler.install(Path(directory), [])
