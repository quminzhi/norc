from concurrent.futures import ThreadPoolExecutor
import shutil
from threading import Barrier
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

import catalog
import topics
from new import create


class CatalogTests(unittest.TestCase):
    def setUp(self):
        temp = TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        for folder in ("tests", "tests/cases", "solutions"):
            (self.root / folder).mkdir()
            shutil.copy(catalog.ROOT / folder / "p2235.rs", self.root / folder)
        shutil.copy(catalog.ROOT / "template.rs", self.root)
        items = catalog.exercises(self.root)
        catalog.write_index(self.root, items)
        topics.write_topics(self.root, {"p2235": (["math"], ["integers"])}, items)
        self.index = self.root / "tests/README.md"
        self.test = self.root / "tests/p0704.rs"
        self.ref = self.root / "solutions/p0704.rs"
        self.cases = self.root / "tests/cases/p0704.rs"

    def add_problem(self, **kwargs):
        return create("p0704", "Binary Search", "Easy", root=self.root, **kwargs)

    def test_scaffold_and_finish(self):
        ex = self.add_problem(algorithm="array,binary-search", rust="slices")
        self.assertEqual(ex.url, "https://leetcode.com/problems/binary-search/")
        self.assertEqual(catalog.exercises(self.root)["p0704"], ex)
        index = self.index.read_text()
        self.assertIn("[Easy (1)]", index)
        self.assertIn("| Rust | 1 |", index)
        self.assertIn("[Answer](../solutions/p0704.rs)", index)
        self.assertIn('ignore = "cargo lc p0704"', self.cases.read_text())
        self.assertIn('include!("cases/p0704.rs");', self.test.read_text())
        self.assertEqual(topics.load_topics(self.root)["p0704"], (["array", "binary-search"], ["slices"]))
        with self.assertRaisesRegex(ValueError, "solutions/p0704.rs"):
            catalog.validate(self.root)

        reference = self.ref.read_text().replace("todo!()", "0")
        self.ref.write_text(reference.replace("Idea: TODO", "Idea: Return zero.")
                            .replace("TODO", "O(1)"))
        with self.assertRaisesRegex(ValueError, "tests/cases/p0704.rs"):
            catalog.validate(self.root)
        practice = self.test.read_text().replace("TODO: Summarize the problem", "Return zero")
        self.test.write_text(practice)
        cases = self.cases.read_text().split("    let _ = Solution::solve();")[0]
        self.cases.write_text(cases + "    assert_eq!(Solution::solve(), 0);\n}\n")
        self.assertEqual(catalog.validate(self.root), 2)
        self.ref.write_text(reference)
        with self.assertRaisesRegex(ValueError, "complexity"):
            catalog.validate(self.root)

    def test_slug_override_and_interface(self):
        ex = self.add_problem(interface="Premium", slug="custom-slug")
        self.assertEqual(catalog.exercises(self.root)[ex.id], ex)
        index = self.index.read_text()
        self.assertIn("| Premium | 1 |", index)
        self.assertIn("/custom-slug/", index)

    def test_concurrent_additions_keep_both_indexes(self):
        start = Barrier(4, timeout=10)

        def add(key):
            start.wait()
            return create(key, f"Exercise {key}", "Easy", root=self.root)

        keys = ["p0704", "p0705", "p0706", "p0707"]
        with ThreadPoolExecutor(max_workers=len(keys)) as pool:
            added = list(pool.map(add, keys))
        items = catalog.exercises(self.root)
        self.assertEqual(set(items), {"p2235", *keys})
        self.assertEqual([items[k] for k in keys], added)
        self.assertEqual(self.index.read_text(), catalog.render(items))
        self.assertEqual(topics.validate_topics(self.root, items), len(items))

    def test_invalid_inputs_leave_no_files(self):
        before = self.index.read_bytes()
        for key, title, slug in [
            ("../x", "Example", None), ("p0000", "Example", None),
            ("p0704", "Bad | Title", None), ("p0704", "Bad\nTitle", None),
            ("p0704", "Example", "bad/slug"), ("p0704", "Add Two Integers", None),
        ]:
            with self.subTest(key=key, title=title), self.assertRaises(ValueError):
                create(key, title, "Easy", slug=slug, root=self.root)
        self.assertFalse(self.test.exists() or self.ref.exists() or self.cases.exists())
        self.assertEqual(before, self.index.read_bytes())

    def test_no_overwrites_or_partial_files(self):
        before = self.index.read_bytes()
        for existing, missing in ((self.ref, self.test), (self.test, self.ref)):
            existing.write_text("personal draft")
            with self.assertRaisesRegex(ValueError, "already exists"):
                self.add_problem()
            self.assertEqual(existing.read_text(), "personal draft")
            self.assertFalse(missing.exists())
            existing.unlink()
        self.cases.write_text("student work")
        with self.assertRaisesRegex(ValueError, "already exists"):
            self.add_problem()
        self.assertEqual(self.cases.read_text(), "student work")
        self.cases.unlink()
        with patch("new.write_topics", side_effect=OSError), self.assertRaises(OSError):
            self.add_problem()
        self.assertFalse(self.test.exists() or self.ref.exists() or self.cases.exists())
        self.assertEqual(before, self.index.read_bytes())

    def test_mismatched_index_and_missing_file(self):
        self.index.write_text(self.index.read_text().replace("p2235.rs", "broken.rs"))
        with self.assertRaisesRegex(ValueError, "Stale"):
            catalog.validate(self.root)
        with self.assertRaisesRegex(ValueError, "existing edits"):
            self.add_problem()
        (self.root / "solutions/p2235.rs").unlink()
        with self.assertRaisesRegex(ValueError, "Unpaired.*p2235"):
            catalog.validate(self.root)

    def test_only_real_test_attributes_count(self):
        item = catalog.read_exercise(self.root, "p2235")
        case = self.root / "tests/cases/p2235.rs"
        original = case.read_text()
        comments = '/*\n#[test]\n*/\nconst EXAMPLE: &str = r#"\n#[ignore]\n"#;\n'
        case.write_text(comments)
        with self.assertRaisesRegex(ValueError, "at least one test"):
            catalog.validate_pair(self.root, item)
        case.write_text(comments + original)
        catalog.validate_pair(self.root, item)
        practice = self.root / "tests/p2235.rs"
        practice.write_text(practice.read_text().replace("// Local tests only", ""))
        with self.assertRaisesRegex(ValueError, r"tests/p2235\.rs: Expected exactly one"):
            catalog.validate_pair(self.root, item)

    def test_reference_switch_tests_and_reference_stubs(self):
        for folder, old, new, error in [
            ("tests", "cases/p2235.rs", "cases/p0001.rs", "case include"),
            ("tests/cases", "#[test]", "", "at least one test"),
            ("tests/cases", "#[test]", "#[test]\n#[ignore]", "practice guard"),
            ("solutions", "2235.", "2234.", "expected"),
            ("solutions", "Space:", "Storage:", "complexity"),
            ("solutions", "impl Solution", "unimplemented!();\nimpl Solution", "unfinished"),
        ]:
            path = self.root / folder / "p2235.rs"
            original = path.read_text()
            path.write_text(original.replace(old, new))
            with self.subTest(old=old), self.assertRaisesRegex(ValueError, error):
                catalog.validate(self.root)
            path.write_text(original)
