"""The generator of the Rust frontend's tables reads declarations as rustc's sources spell them."""
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase

import rust_tables


class Tables(TestCase):
    def rows(self, text):
        with TemporaryDirectory() as folder:
            path = Path(folder, 'library/core/src/intrinsics/mod.rs')
            path.parent.mkdir(parents=True)
            path.write_text(text)
            return rust_tables.intrinsics(Path(folder))

    def test_a_declaration_becomes_a_row(self):
        rows = self.rows('// #[rustc_intrinsic]\n#[rustc_intrinsic]\n#[rustc_nounwind]\n'
                         'pub const unsafe fn volatile_load<T>(src: *const T) -> T;\n')
        self.assertEqual(list(rows), ['volatile_load'])
        self.assertIn('kinds: "T", is_unsafe: true', rows['volatile_load'])

    def test_a_body_is_not_part_of_the_row(self):
        declared = self.rows('#[rustc_intrinsic]\npub const fn size_of<T>() -> usize;\n')
        fallback = self.rows('#[rustc_intrinsic]\npub const fn size_of<T>() -> usize { let a: [u8; 2]; 0 }\n')
        self.assertEqual(declared, fallback)

    def test_two_declarations_of_a_name_must_agree(self):
        with self.assertRaises(ValueError):
            self.rows('#[rustc_intrinsic]\npub fn a(x: u8);\n#[rustc_intrinsic]\npub fn a(x: u16);\n')

    def test_each_file_has_one_marked_table(self):
        for name, *_ in rust_tables.TABLES:
            text = (rust_tables.FRONTEND / name).read_text()
            self.assertEqual(len(rust_tables.MARKED.findall(text)), 1, name)
