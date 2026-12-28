"""Test topic metadata and both generated indexes without editing the catalog."""

from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from catalog import Exercise
from topics import HEADER, INDEX, TABLE, load_topics, validate_topics, write_topics


class TopicTests(unittest.TestCase):
    def setUp(self):
        temp = TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        (self.root / "tests").mkdir()
        self.topic_file = self.root / TABLE
        self.index = self.root / INDEX
        self.items = {
            "p0001": Exercise("p0001", "Two Sum", "Easy",
                              "https://leetcode.com/problems/two-sum/", "Rust")
        }
        self.tags = {"p0001": (["array", "hashmap"], ["borrowing", "option"])}

    def test_round_trip_and_links(self):
        self.assertEqual(load_topics(self.root), {})
        write_topics(self.root, self.tags, self.items)
        self.assertEqual(load_topics(self.root), self.tags)
        self.assertEqual(validate_topics(self.root, self.items), 1)
        index = self.index.read_text(encoding="utf-8")
        self.assertIn("(#algorithm-hashmap)", index)
        self.assertIn("(#rust-borrowing)", index)
        self.assertEqual(index.count("[p0001 Two Sum](../tests/p0001.rs)"), 4)
        self.assertNotIn("solutions/", index)

    def test_missing_and_stale_index(self):
        with self.assertRaisesRegex(ValueError, "p0001"):
            validate_topics(self.root, self.items)
        write_topics(self.root, self.tags, self.items)
        self.index.write_text("Old index", encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "Stale"):
            validate_topics(self.root, self.items)
        with self.assertRaisesRegex(ValueError, "p0001"):
            write_topics(self.root, self.tags, {})
        self.assertEqual(self.index.read_text(encoding="utf-8"), "Old index")

    def test_reject_malformed_rows_and_duplicates(self):
        ok = "p0001\tarray,hashmap\tborrowing"
        for row in (ok + "\n" + ok, "p0001", "p0001\tarray\t", "p0001\tarray,array\tvec",
                    "p0001\tArray\tvec", "p0001\tarray\tbad link", "p0\tarray\tvec"):
            with self.subTest(row=row), self.assertRaises(ValueError):
                self.topic_file.write_text(HEADER + "\n" + row + "\n", encoding="utf-8")
                load_topics(self.root)
