"""Check Rust submission boundaries without touching the actual clipboard."""

from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

from catalog import INTERFACES, read_exercise, validate_pair
import export


PROMPT = """// 1. Two Sum (Easy)
// https://leetcode.com/problems/two-sum/
{note}
// A practice problem.

"""
LOCAL = """
// Local tests only
include!("cases/p0001.rs");
"""


class ExportTests(unittest.TestCase):
    def setUp(self):
        temp = TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        (self.root / "tests").mkdir()
        self.path = self.root / "tests/p0001.rs"

    def run_export(self, body, *args, interface="Rust"):
        self.path.write_text(PROMPT.format(note=INTERFACES[interface] or "//") + body + LOCAL)
        with redirect_stdout(StringIO()) as out, redirect_stderr(StringIO()) as err:
            export.main(["p0001", *args], self.root)
        return out.getvalue(), err.getvalue()

    def test_strip_template_keep_helpers_and_attributes(self):
        helpers = "use std::cmp::max;\n#[inline]\nfn helper(n: i32) -> i32 { max(0, n) }\n"
        solution = "impl Solution { fn solve(n: i32) -> i32 { helper(n) } }\n"
        body = ('#[cfg(not(feature = "reference"))]\n' + helpers
                + "#[allow(unused_variables, clippy::ptr_arg)]\n" + solution)
        self.assertEqual(self.run_export(body), (helpers + solution, ""))

    def test_ignore_comments_and_literals(self):
        body = r'''// Note about todo!()
/* outer /* " */ unimplemented!() */
fn helper<'a>(s: &'a str) -> &'a str {
    let c = '"';
    let msg = "escaped \" todo!()";
    let raw = r##"
// Local tests only
#[allow(unused_variables)]
"unimplemented!()"##
    ;
    s
}
'''
        self.assertEqual(self.run_export(body), (body, ""))

    def test_missing_ambiguous_or_incomplete_source(self):
        for suffix in ("", LOCAL + LOCAL):
            with self.assertRaisesRegex(ValueError, "exactly one"):
                export.submission("fn solve() {}\n" + suffix)
        for body in ("", "// fn solve() {}", "fn solve() { todo!() }",
                     'fn solve() { std::unimplemented /* later */ !("x") }'):
            with self.assertRaisesRegex(ValueError, "Finish"):
                self.run_export(body)

    def test_interface_warning_is_separate_from_rust(self):
        solution = "impl Solution { fn solve() {} }\n"
        for interface in ("Local", "Premium"):
            out, err = self.run_export(solution, interface=interface)
            self.assertEqual(out, solution)
            self.assertIn(interface, err)

    def test_only_read_the_selected_exercise_and_validate_its_header(self):
        (self.root / "tests/p9999.rs").write_text("// unfinished header")
        body = "fn sample() {}\n"
        self.assertEqual(self.run_export(body), (body, ""))
        self.assertEqual(read_exercise(self.root, "p0001").title, "Two Sum")
        self.path.write_text(self.path.read_text().replace("// 1.", "// 2."))
        with self.assertRaisesRegex(ValueError, "problem number"):
            export.main(["p0001"], self.root)

    @patch("export.subprocess.run")
    def test_invalid_case_boundary_never_copies_truncated_code(self, copy):
        source = PROMPT.format(note="//") + "fn solve() {}\n"
        for tail in (
            LOCAL.replace("p0001", "p0002"),
            LOCAL + "fn helper() {}\n",
            "// Local tests only\n",
            LOCAL.replace("include!", "fn helper() {}\ninclude!"),
        ):
            with self.subTest(tail=tail), self.assertRaisesRegex(ValueError, "case include"):
                self.path.write_text(source + tail)
                export.main(["p0001", "--copy"], self.root)
        copy.assert_not_called()

    def test_catalog_ignores_literal_markers_and_detects_unfinished_macros(self):
        self.run_export('fn sample() { let s = r#"\n// Local tests only\n"#; }\n')
        item = read_exercise(self.root, "p0001")
        reference = self.root / "solutions/p0001.rs"
        cases = self.root / "tests/cases/p0001.rs"
        reference.parent.mkdir()
        cases.parent.mkdir()
        reference.write_text('// 1. Two Sum\n// Idea: Test. Time: O(1). Space: O(1).\n\n'
                             'fn solve() { let s = "todo!()"; /* unimplemented!() */ }\n')
        cases.write_text('#[test]\nfn sample() { solve(); } // todo!()\n')
        validate_pair(self.root, item)
        for path in (reference, cases):
            original = path.read_text()
            path.write_text(original + "fn helper() { todo /* later */ !() }\n")
            with self.assertRaisesRegex(ValueError, "unfinished"):
                validate_pair(self.root, item)
            path.write_text(original)

    @patch("export.subprocess.run")
    def test_copy_only_after_validation(self, copy):
        with self.assertRaises(ValueError):
            self.run_export("fn sample() { todo!() }", "--copy")
        for key in ("p9999", "../p0001", "p0000", "p０００１"):
            with self.assertRaisesRegex(ValueError, "Unknown"):
                export.main([key, "--copy"], self.root)
        copy.assert_not_called()
        out, err = self.run_export("#[allow(unused_variables)]\nfn sample() {}\n", "--copy")
        copy.assert_called_once_with(["pbcopy"], input="fn sample() {}\n", text=True, check=True)
        self.assertEqual(out, "")
        self.assertIn("Copied", err)
        copy.side_effect = FileNotFoundError
        with self.assertRaisesRegex(ValueError, "pbcopy"):
            self.run_export("fn sample() {}", "--copy")
