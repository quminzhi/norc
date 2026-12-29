"""Exercise the book runner offline with a temporary local chapter."""

from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest


class BookRunnerTests(unittest.TestCase):
    def setUp(self):
        # A standalone unittest run should pick up the project's rustup override.
        target = Path(__file__).resolve().parents[1] / "target"
        target.mkdir(exist_ok=True)
        tmp = TemporaryDirectory(dir=target)
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.chapter = self.root / "learn/book/02_basic_structure"
        self.chapter.mkdir(parents=True)
        self.runner = self.root / "learn/run"
        shutil.copyfile(Path(__file__).with_name("run"), self.runner)
        self.example = self.chapter / "ex02_program.rs"
        self.output = self.root / "target/book-debug"
        self.binary = self.output / ("example.exe" if sys.platform == "win32" else "example")

    def invoke(self, *args):
        return subprocess.run([sys.executable, self.runner, *args], cwd=self.root,
                              capture_output=True, text=True, timeout=30)

    def test_numbered_run_forwards_arguments_in_temporary_directory(self):
        self.example.write_text("""
            fn main() {
                assert_eq!(std::env::args().skip(1).collect::<Vec<_>>(), ["--help", "hello"]);
                println!("{}", std::env::current_dir().unwrap().display());
            }
        """)
        result = self.invoke("2", "2", "--help", "hello")
        self.assertEqual(result.returncode, 0, result.stderr)
        workdir = Path(result.stdout.splitlines()[-1])
        self.assertTrue(workdir.is_absolute())
        self.assertFalse(workdir.exists())

    def test_check_and_compile_only_examples_never_run(self):
        source = 'fn main() { panic!("must not run"); }'
        self.example.write_text(source)
        checked = self.invoke("--check", "2", "2")
        self.assertEqual(checked.returncode, 0, checked.stderr)
        no_run = self.root / "learn/book/15_error_handling/ex07_no_run.rs"
        no_run.parent.mkdir()
        no_run.write_text(source)
        result = self.invoke("15", "7")
        self.assertEqual(result.returncode, 0, result.stderr)
        debug = self.invoke("--debug-build", no_run)
        self.assertNotEqual(debug.returncode, 0)
        self.assertIn("learn/run --check 15 7", debug.stderr)

    def test_debug_build_produces_a_runnable_test_harness(self):
        self.example.write_text('#[test] fn sample() { println!("ran the test"); }')
        result = self.invoke("--debug-build", self.example)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertNotIn("ran the test", result.stdout)
        run = subprocess.run([self.binary, "--nocapture"], cwd=self.output / "work",
                             capture_output=True, text=True, check=True, timeout=30)
        self.assertIn("ran the test", run.stdout)

    def test_failed_debug_build_does_not_leave_an_old_target(self):
        self.output.mkdir(parents=True)
        for code in ("fn main() { invalid_code }", "fn main() { unsafe {} }"):
            with self.subTest(code=code):
                self.binary.write_text("previous target")
                self.example.write_text(code)
                result = self.invoke("--debug-build", self.example)
                self.assertNotEqual(result.returncode, 0)
                self.assertFalse(self.binary.exists())

    def test_debug_build_rejects_unrelated_or_compile_only_files(self):
        other = self.root / "ex02_other.rs"
        other.write_text("fn main() {}")
        self.assertIn("learn/book/", self.invoke("--debug-build", other).stderr)
        self.example.write_text("fn main() { unsafe {} }")
        self.assertIn("compile-only", self.invoke("--debug-build", self.example).stderr)
