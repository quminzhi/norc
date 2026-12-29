"""Exercise the real Cargo aliases in a small checkout with no personal progress."""

import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest

import catalog
from check_saved import check_target
import topics


class WorkflowTests(unittest.TestCase):
    def test_check_targets_for_saved_files(self):
        practice = ["--features", "practice"]
        for path in ("tests/p0001.rs", "tests/cases/p0001.rs"):
            self.assertEqual(check_target(Path(path)), ([*practice, "--test", "p0001"], {}))
        reference = ["--features", "reference", "--test", "aggregate"]
        self.assertEqual(check_target(Path("solutions/p0206.rs")), (reference, {"NORC_REFERENCE": "p0206"}))
        for path in ("examples/playground.rs", "learn/labs/02_borrowing.rs", "tools/study.rs"):
            expected = [*practice, "--example", Path(path).stem]
            self.assertEqual(check_target(Path(path)), (expected, {}))
        for path in (None, Path("tests/common/list.rs"), Path("tools/build.rs")):
            self.assertEqual(check_target(path), ([*practice, "--all-targets"], {}))

    def test_roadmap_links_and_hints(self):
        roadmap = (catalog.ROOT / "ROADMAP.md").read_text(encoding="utf-8")
        ids = re.findall(r"\[(p[0-9]{4})\]\(tests/\1\.rs\)", roadmap)
        self.assertTrue(catalog.WORKED.issubset(ids))
        self.assertEqual(len(ids), len(set(ids)))
        for key in ids:
            ref = catalog.ROOT / f"solutions/{key}.rs"
            self.assertIn("// Rust focus: ", ref.read_text(encoding="utf-8"), key)
        for link in re.findall(r"\]\(([^):#]+)\)", roadmap):
            self.assertTrue((catalog.ROOT / link).exists(), link)

    def test_practice_and_reference_workflow(self):
        with TemporaryDirectory() as folder:
            root = Path(folder)
            for pattern in ("Cargo.*", "rust-toolchain.toml", "template.rs", ".cargo/*.toml", "ROADMAP.md",
                            "learn/labs/*.rs", "tools/*.rs", "tools/*.py", "*/p2235.rs",
                            "tests/cases/p2235.rs"):
                for src in catalog.ROOT.glob(pattern):
                    dst = root / src.relative_to(catalog.ROOT)
                    dst.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copyfile(src, dst)
            items = catalog.exercises(root)
            catalog.write_index(root, items)
            topics.write_topics(root, {"p2235": (["math"], ["integers"])}, items)

            def cargo(*args, success=True):
                result = subprocess.run(
                    ["cargo", *args], cwd=root, capture_output=True, text=True, timeout=90,
                    env={**os.environ, "CARGO_TARGET_DIR": str(root / "target"),
                         "CARGO_NET_OFFLINE": "true", "CARGO_TERM_COLOR": "never"},
                )
                self.assertEqual(result.returncode == 0, success, result.stdout + result.stderr)
                return result.stdout

            self.assertIn("p2235::", cargo("verify"))
            cargo("exercise", "p0704", "Binary Search", "Easy")
            # A sentinel value distinguishes a working reference from an unfinished attempt.
            exercise = root / "tests/p0704.rs"
            shared = root / "tests/cases/p0704.rs"
            starter = shared.read_text().split("    let _ = Solution::solve();")[0]
            shared.write_text(starter + "    assert_eq!(Solution::solve(), 7);\n}\n")
            ref = root / "solutions/p0704.rs"
            ref.write_text(ref.read_text().replace("todo!()", "7"))
            self.assertIn("p0704::example", cargo("verify"))
            self.assertIn("1 passed", cargo("sol", "p0704"))
            cargo("sol", "p0704", "--all-features", success=False)
            cargo("sol", "p0704", "--features", "aggregate", success=False)
            reference = ref.read_text()
            ref.unlink()
            cargo("verify", success=False)
            ref.write_text(reference)
            # Even with every feature enabled, a practice target must run learner code.
            self.assertIn("not yet implemented", cargo("lc", "p0704", "--all-features", success=False))
            # References still compile if the student is halfway through a statement.
            original = exercise.read_text()
            exercise.write_text(original.replace("todo!()", "let x = ;"))
            self.assertIn("compiled, linked and ran", cargo("doctor"))
            # Saving another exercise or this solution must not compile the broken attempt.
            for path, target in (("tests/cases/p2235.rs", "p2235"), ("solutions/p0704.rs", "aggregate")):
                check = subprocess.run(
                    [sys.executable, "tools/check_saved.py", root / path], cwd=root,
                    capture_output=True, text=True, timeout=90,
                    env={**os.environ, "CARGO_TARGET_DIR": str(root / "target"), "CARGO_NET_OFFLINE": "true"},
                )
                self.assertEqual(check.returncode, 0, check.stdout + check.stderr)
                messages = [json.loads(line) for line in check.stdout.splitlines()]
                tests = [m["target"]["name"] for m in messages if m["reason"] == "compiler-artifact"
                         and m["target"]["kind"] == ["test"]]
                self.assertEqual(tests, [target])
            self.assertIn("1 passed", cargo("sol", "p0704", "--", "--exact", "example"))
            self.assertIn("p0704::example", cargo("verify"))
            # Validate the actual debugger config, then exercise the dispatch without LLDB.
            cargo("debug", "lc", "p2235", "--no-run")
            cargo("debug", "unknown", success=False)
            (root / ".cargo/lldb.toml").write_text(
                '[target.\'cfg(all())\']\nrunner = ["python3", "debug_probe.py"]\n')
            (root / "debug_probe.py").write_text(
                'import sys\nfrom pathlib import Path\n'
                'print("debugging", Path(sys.argv[1]).name, *sys.argv[2:])\n')
            self.assertIn("debugging p2235-", cargo("debug", "lc", "p2235"))
            reference = cargo("debug", "sol", "p0704", "--", "--exact", "example")
            self.assertRegex(reference, r"debugging aggregate-\S+ --exact example")
            self.assertIn("debugging 02_borrowing", cargo("debug", "example", "02_borrowing"))
            exercise.write_text(original)
            self.assertIn("not yet implemented", cargo("done", "p0704", success=False))
            self.assertFalse((root / ".progress.json").exists())
            exercise.write_text(exercise.read_text().replace("todo!()", "7"))
            cargo("done", "p0704", "--review", "--attempts", "2")
            cargo("done", "p2235", "--accepted")
            self.assertRegex(cargo("review", "--flagged", "--list"), r"p0704.*attempts=2")
            self.assertEqual(cargo("review").count("test result: ok."), 2)
