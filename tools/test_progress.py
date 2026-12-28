"""Offline checks for the study commands. Never use the learner's progress file."""

from contextlib import redirect_stderr, redirect_stdout
from datetime import date, timedelta
from io import StringIO
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

from catalog import INTERFACES
import progress


PASS = "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n"


class StudyTests(unittest.TestCase):
    def setUp(self):
        directory = TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.state = self.root / ".progress.json"
        self.start = date(2026, 12, 28)
        (self.root / "tests").mkdir()
        (self.root / "solutions").mkdir()
        for key in ["p0001", "p0002", "p0009", "p2235"]:
            level = "Medium" if key == "p0002" else "Easy"
            (self.root / "tests" / f"{key}.rs").write_text(
                f"// {int(key[1:])}. Title ({level})\n// https://leetcode.com/problems/{key}/\n"
            )
        (self.root / "ROADMAP.md").write_text(
            "## First stage\n[p2235](tests/p2235.rs) and [p0009](tests/p0009.rs)"
        )
        (self.root / "solutions/p2235.rs").write_text("// Rust focus: final expression")
        cargo = patch("progress.subprocess.run", return_value=subprocess.CompletedProcess([], 0, PASS))
        self.cargo = cargo.start()
        self.addCleanup(cargo.stop)

    def cli(self, *args, day=1):
        with redirect_stdout(StringIO()) as output:
            progress.main(args, self.root, self.start + timedelta(days=day - 1))
        return output.getvalue()

    def test_combine_interface_difficulty_and_topics(self):
        (self.root / "tests/topics.tsv").write_text(
            "id\talgorithm\trust\n"
            "p0001\tarray,hashmap\townership,option\n"
            "p0002\tlinked-list\townership\n"
            "p0009\tmath\toption\n"
            "p2235\tmath\tinteger\n"
        )
        self.cli("progress", "--learning", "p0002")
        self.assertIn("p0002", self.cli("next", "--medium", "--topic", "ownership"))
        match = self.cli("next", "--easy", "--topic", "HashMap", "--topic", "ownership")
        for field in ("p0001", "https://leetcode.com/problems/p0001/", "Rust", "array", "option"):
            self.assertIn(field, match)
        self.assertIn("No matching", self.cli("next", "--medium", "--topic", "hashmap"))
        for key, interface in (("p0009", "Local"), ("p0002", "Premium")):
            with (self.root / f"tests/{key}.rs").open("a") as source:
                source.write(INTERFACES[interface] + "\n")
        self.assertIn("p0001", self.cli("next", "--web"))
        self.assertIn("No matching", self.cli("next", "--web", "--medium"))

    def test_review_schedule_and_read_only_ci(self):
        self.cli("done", "p0001", "--review")
        initial = self.state.read_bytes()
        self.cli("review", "--check", day=3)
        self.assertEqual(self.state.read_bytes(), initial)
        self.cli("review", day=2)
        for day in (3, 7, 14, 30):
            self.assertNotIn("p0001", self.cli("review", "--list", "--due", day=day - 1))
            self.assertIn("p0001", self.cli("review", "--list", "--due", "--flagged", day=day))
            self.cli("review", "--due", day=day)
        self.assertNotIn("p0001", self.cli("review", "--list", "--due", day=100))
        result = self.cli("review", "--list", day=100)
        self.assertIn("last_verified=2027-01-26", result)
        self.assertIn("last_reviewed=2027-01-26", result)
        self.assertIn("[review]", result)

    def test_changed_fingerprint_ignores_references_and_tracks_inputs(self):
        tests = self.root / "tests"
        (tests / "cases").mkdir()
        (tests / "common").mkdir()
        paths = (tests / "p0001.rs", tests / "cases/p0001.rs", tests / "common/list.rs")
        paths[1].write_text('#[path = "../common/list.rs"]\nmod list;\n')
        paths[2].write_text("// list\n")
        self.cli("done", "p0001", "--accepted", "--attempts", "4")
        (tests / "common/tree.rs").write_text("// unused\n")
        (self.root / "solutions/p0001.rs").write_text("// new reference\n")
        self.assertNotIn("p0001", self.cli("review", "--changed", "--list"))
        for path in paths:
            path.write_text(path.read_text() + "// edit\n")
            self.assertIn("local=changed", self.cli("review", "--changed", "--list"))
            self.cli("review", "--changed")
            self.assertNotIn("p0001", self.cli("review", "--changed", "--list"))
        self.assertRegex(self.cli("stats"), r"passed\s+1")
        self.assertIn("Recorded attempts  4", self.cli("stats"))

    def test_mixed_results_preserve_accepted_and_retry_failed(self):
        self.cli("done", "p0001", "--accepted")
        self.cli("done", "p0002")
        reports = ("  Running tests/p0002.rs (target/debug/deps/x)\n" + PASS +
                   "  Running tests/p0001.rs (target/debug/deps/y)\n"
                   "test result: FAILED. 0 passed; 1 failed; 0 ignored\n")
        self.cargo.return_value = subprocess.CompletedProcess([], 101, reports)
        before = self.state.read_bytes()
        with self.assertRaises(ValueError):
            self.cli("review", "--check")
        self.assertEqual(self.state.read_bytes(), before)
        with self.assertRaises(ValueError):
            self.cli("review", day=3)
        failed = self.cli("review", "--failed", "--list", "--due", day=3)
        self.assertRegex(failed, "p0001.*accepted.*local=failed")
        self.assertNotIn("p0002", failed)
        self.cargo.return_value = subprocess.CompletedProcess([], 0, PASS)
        self.cli("review", "--failed", day=4)
        self.assertEqual(self.cargo.call_args.args[0], ["cargo", "lc", "p0001"])
        self.assertNotIn("p0001", self.cli("review", "--failed", "--list", day=4))
        self.assertIn("p0001", self.cli("review", "--due", "--list", day=6))

    def test_legacy_record_and_missing_problem_survive_branch_change(self):
        self.state.write_text('{"p0002":{"status":"accepted","attempts":2,"review":true}}')
        self.assertIn("local=unverified", self.cli("review", "--list", "--changed"))
        original = self.root / "tests/p0002.rs"
        hidden = original.rename(self.root / "p0002.rs")
        with redirect_stderr(StringIO()) as output:
            self.assertIn("p2235", self.cli("next"))
            self.assertNotIn("p0002", self.cli("review", "--list"))
            self.assertRegex(self.cli("progress"), r"Total\s+0 / 2")
            self.cli("done", "p0001")
        self.assertIn("Kept 1 record", output.getvalue())
        self.assertIn("p0002", json.loads(self.state.read_text()))
        hidden.rename(original)
        self.assertRegex(self.cli("review", "--flagged", "--list"), "p0002.*accepted.*attempts=2")

    def test_failed_first_attempt_creates_no_records(self):
        self.cargo.return_value = subprocess.CompletedProcess([], 101, "build failed")
        with self.assertRaises(ValueError):
            self.cli("done", "p0001", "--accepted")
        self.assertFalse(self.state.exists())

    def test_suggestions_and_totals(self):
        self.assertRegex(self.cli("progress"), r"Total\s+0 / 3")
        self.assertIn("p2235", self.cli("next"))
        self.assertNotIn("final expression", self.cli("next"))
        self.assertIn("final expression", self.cli("next", "--hint"))
        self.assertFalse(self.state.exists())
        self.cli("done", "p2235")
        self.assertIn("p0009", self.cli("next"))
        self.assertRegex(self.cli("progress"), r"Worked examples\s+1 / 1")
        self.assertRegex(self.cli("progress"), r"Total\s+0 / 3")
        self.cli("progress", "--learning", "p0002")
        self.assertIn("p0002", self.cli("next"))
        self.cli("done", "p0002")
        self.cli("done", "p0009")
        self.assertIn("p0001", self.cli("next"))
        self.cli("done", "p0001")
        self.assertIn("All exercises completed", self.cli("next"))

    def test_no_false_completion_or_downgrade(self):
        self.cli("progress", "--learning", "p0001")
        original = self.state.read_bytes()
        for code, output in [(1, PASS), (0, PASS.replace("1 passed", "0 passed")), (0, "")]:
            self.cargo.return_value = subprocess.CompletedProcess([], code, output)
            with self.assertRaises(ValueError):
                self.cli("done", "p0001", "--accepted")
            self.assertEqual(self.state.read_bytes(), original)
        self.cargo.return_value = subprocess.CompletedProcess([], 0, PASS)
        self.assertIn("solved", self.cli("done", "p0001"))
        self.assertEqual(self.cargo.call_args.args[0], ["cargo", "lc", "p0001"])
        self.cli("done", "p0001", "--accepted")
        self.assertIn("accepted", self.cli("done", "p0001"))
        with self.assertRaises(ValueError):
            self.cli("progress", "--learning", "p0001")

    def test_attempts_are_optional_and_survive_retesting(self):
        with self.assertRaisesRegex(ValueError, "positive"):
            self.cli("done", "p0001", "--attempts", "0")
        self.cargo.assert_not_called()
        self.cli("done", "p0001", "--accepted", "--review", "--attempts", "2")
        self.assertIn("attempts=2", self.cli("done", "p0001"))
        self.cli("done", "p0001", "--attempts", "3")
        self.assertRegex(self.cli("review", "--list"), r"accepted.*attempts=3.*\[review\]")
        self.cli("progress", "--clear-review", "p0001")
        self.assertIn("attempts=3", self.cli("review", "--list"))

    def test_review_selects_only_completed_practice_targets(self):
        self.cli("progress", "--learning", "p0002")
        self.cli("review")
        self.cargo.assert_not_called()
        self.cli("done", "p2235", "--review")
        self.cli("done", "p0001")
        self.cli("review", "--flagged")
        self.assertEqual(self.cargo.call_args.args[0], ["cargo", "lc", "p2235"])
        self.cli("progress", "--clear-review", "p2235")
        self.cli("progress", "--review", "p0001")
        self.assertIn("p0001", self.cli("review", "--flagged", "--list"))
        self.assertNotIn("p2235", self.cli("review", "--flagged", "--list"))
        self.cargo.return_value = subprocess.CompletedProcess([], 0, PASS * 2)
        self.cli("review")
        self.assertEqual(self.cargo.call_args.args[0], [
            "cargo", "test", "--features", "practice", "--no-fail-fast",
            "--test", "p0001", "--test", "p2235",
        ])

    def test_preserve_updates_made_during_compilation(self):
        def while_testing(*args, **kwargs):
            self.cli("progress", "--learning", "p0009")
            return subprocess.CompletedProcess([], 0, PASS)

        self.cargo.side_effect = while_testing
        self.cli("done", "p0001")
        self.assertIn("p0009", self.cli("next"))
        self.assertIn("p0001", self.cli("review", "--list"))

    def test_reject_unknown_exercises_and_corrupt_state(self):
        with self.assertRaises(ValueError):
            self.cli("done", "p9999")
        base = {"status": "solved", "review": False}
        invalid_fields = [
            {"review": "yes"}, {"fingerprint": "a" * 64}, {"attempts": True},
            {"verification": "accepted"}, {"next_review": "2026-02-30"}, {"stage": -1},
        ]
        malformed = [json.dumps({"p0001": {**base, **fields}}) for fields in invalid_fields]
        for bad in ["{", "[]", '{"p0001": {}}', *malformed]:
            self.state.write_text(bad)
            with self.assertRaises(ValueError):
                self.cli("done", "p0001")
            self.assertEqual(self.state.read_text(), bad)
        self.cargo.assert_not_called()
