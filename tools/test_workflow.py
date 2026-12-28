"""Exercise the real Cargo aliases in a small checkout with no personal progress."""

import os
from pathlib import Path
import re
import shutil
import subprocess
from tempfile import TemporaryDirectory
import unittest

import catalog
import topics


class WorkflowTests(unittest.TestCase):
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
            for pattern in ("Cargo.*", "template.rs", ".cargo/config.toml", "ROADMAP.md",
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
            self.assertIn("1 passed", cargo("sol", "p0704", "--", "--exact", "example"))
            self.assertIn("p0704::example", cargo("verify"))
            exercise.write_text(original)
            self.assertIn("not yet implemented", cargo("done", "p0704", success=False))
            self.assertFalse((root / ".progress.json").exists())
            exercise.write_text(exercise.read_text().replace("todo!()", "7"))
            cargo("done", "p0704", "--review", "--attempts", "2")
            cargo("done", "p2235", "--accepted")
            self.assertRegex(cargo("review", "--flagged", "--list"), r"p0704.*attempts=2")
            self.assertEqual(cargo("review").count("test result: ok."), 2)
