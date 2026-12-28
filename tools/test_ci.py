"""Check CI selection and pre-commit behavior without touching personal state."""

from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import ci


class CiTests(unittest.TestCase):
    def commands(self, *args):
        with patch("ci.subprocess.run") as runner, redirect_stdout(StringIO()):
            ci.main(args)
        return [[str(p) for p in call.args[0]] for call in runner.call_args_list]

    def test_only_local_run_retests_personal_progress(self):
        shared = self.commands("--shared")
        self.assertIn(["cargo", "verify", "--locked", "--quiet"], shared)
        self.assertIn(["cargo", "errors"], shared)
        self.assertTrue(any("p1480" in cmd and "p2235" in cmd for cmd in shared))
        self.assertFalse(any("tools/progress.py" in cmd for cmd in shared))
        local = self.commands()
        self.assertEqual(local[:-1], shared)
        self.assertEqual(local[-1][1:], ["tools/progress.py", "review", "--check"])

    def test_push_is_limited_to_catalog_and_references(self):
        catalog, verify = self.commands("--pre-push")
        self.assertEqual(catalog[1:], ["tools/catalog.py"])
        self.assertEqual(verify, ["cargo", "verify", "--locked", "--quiet"])

    def test_pre_commit_only_checks_the_index(self):
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            (root / "tools").mkdir()
            shutil.copyfile(ci.__file__, root / "tools/ci.py")
            file = root / "example with spaces.rs"
            good = "fn main() {}\n"
            bad = "fn main( ) {}\n"
            for staged, current in [(good, bad), (bad, good)]:
                file.write_text(staged)
                subprocess.run(["git", "add", "--", file.name], cwd=root, check=True)
                file.write_text(current)
                check = subprocess.run(
                    [sys.executable, "tools/ci.py", "--staged"],
                    cwd=root, capture_output=True, text=True,
                )
                self.assertEqual(check.returncode == 0, staged == good, check.stdout + check.stderr)
                self.assertEqual(file.read_text(), current)
