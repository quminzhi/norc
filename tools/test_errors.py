"""Regression cases for the compiler exercise checker."""

import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

from errors import LABS, check


class ErrorTests(unittest.TestCase):
    def test_examples_are_present_and_unique(self):
        names = [p.name.split("_")[0] for p in LABS.glob("*.rs")]
        self.assertEqual(len(names), len(set(names)))
        self.assertTrue({"e0277", "e0382", "e0499", "e0502", "e0597"}.issubset(names))

    def test_wrong_code_unexpected_success_and_bad_repair(self):
        with TemporaryDirectory() as tmp:
            lab = Path(tmp) / "e0382_case.rs"
            for body in ["", "let x: i32 = false;",
                         'let a = String::new(); let _b = a; drop(a); missing();']:
                with self.subTest(body=body), self.assertRaisesRegex(ValueError, "expected only E0382"):
                    lab.write_text(f"fn main() {{ {body} }}")
                    check(lab)
            lab.write_text("fn main() { let a = String::new(); let _b = a; drop(a); }")
            with self.assertRaisesRegex(ValueError, "failed with --cfg fixed"):
                check(lab)
