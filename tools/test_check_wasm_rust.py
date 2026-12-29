import json
from pathlib import Path
import unittest
from unittest import mock

import check_wasm_rust as check


class CommandsTest(unittest.TestCase):
    """The release alone runs the comparison, so its commands are made here for every program."""

    def commands(self, run, *args):
        with mock.patch.object(check, 'compare', return_value=[0]) as compare:
            run(None, None, *args, '3')
        _, _, _, commands, source, inputs = compare.call_args.args[:6]
        for command in commands:
            paths = [Path(option) for option in command if str(option).endswith('.rs')]
            self.assertEqual(len(paths), 1, command)
            self.assertTrue((source / paths[0]).is_file(), paths[0])
            self.assertIn(paths[0].parent, inputs)
        return commands

    def test_programs(self):
        for path in check.programs():
            with self.subTest(path.stem):
                crates = json.loads(path.read_text()).get('guests', [None])
                self.assertEqual(len(self.commands(check.program, path)), len(crates))

    def test_modules(self):
        paths = check.modules()
        self.assertTrue(any('guests' in json.loads(path.read_text()) for path in paths))
        for path in paths:
            with self.subTest(path.stem):
                *libraries, last = self.commands(check.linked, None, path)
                self.assertEqual(last[-2:], ['-o', 'out/program.wasm'])
                for library in libraries:
                    self.assertIn('--crate-type=lib', library)
                    name = library[library.index('--crate-name') + 1]
                    self.assertIn(f'{name}=out/lib{name}.rlib', last)


if __name__ == '__main__':
    unittest.main()
