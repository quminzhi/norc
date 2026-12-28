"""Run local or shared checks for this Rust practice repository."""

import argparse
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[1]


def run(label, *cmd, root=ROOT):
    print(f"\n== {label} ==", flush=True)
    subprocess.run(cmd, check=True, cwd=root)


def rustfmt(files, root=ROOT):
    # Keep argument lists short even on systems with a small command-line limit.
    print(f"\n== Rust source formatting ({len(files)} files) ==", flush=True)
    for start in range(0, len(files), 100):
        subprocess.run(["rustfmt", "--edition", "2021", "--check", "--",
                        *files[start:start + 100]], cwd=root, check=True)


def staged(root=ROOT):
    changes = subprocess.check_output(
        ["git", "diff", "--cached", "--name-only", "--diff-filter=ACMR", "-z", "--", "*.rs"],
        cwd=root,
    )
    files = [Path(os.fsdecode(path)) for path in changes.split(b"\0") if path]
    if not files:
        return
    # The index may contain only part of a working file. Include sibling modules
    # so rustfmt resolves #[path] attributes against the same staged snapshot.
    with TemporaryDirectory() as tmp:
        subprocess.run(["git", "checkout-index", "--all", f"--prefix={Path(tmp).as_posix()}/"],
                       cwd=root, check=True)
        rustfmt(files, root=tmp)


def main(argv=None):
    parser = argparse.ArgumentParser(prog="cargo ci", description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--shared", action="store_true", help="Skip personal progress and reviews")
    mode.add_argument("--staged", action="store_true", help="Check formatting of staged Rust files")
    mode.add_argument("--pre-push", action="store_true", help="Check the catalog and references")
    args = parser.parse_args(argv)
    if args.staged:
        return staged()

    run("Exercise catalog", sys.executable, "tools/catalog.py")
    if not args.pre_push:
        run("Cargo formatting", "cargo", "fmt", "--check")
        extra = ["template.rs"]
        for folder in ("solutions", "tests/cases", "tests/common", "learn/compile_fail"):
            extra.extend(sorted(p.relative_to(ROOT) for p in (ROOT / folder).glob("*.rs")))
        rustfmt(extra)
        run("Clippy for practice and labs", "cargo", "clippy", "--locked", "--tests",
            "--examples", "--features", "practice", "--", "-D", "warnings")
        run("Clippy for references", "cargo", "clippy", "--locked", "--test",
            "aggregate", "--features", "aggregate", "--", "-D", "warnings")
        run("Compiler errors and repairs", "cargo", "errors")
        for folder in ("tools", "learn"):
            run(f"Offline tests in {folder}", sys.executable, "-m", "unittest", "discover", "-s", folder)
        run("Labs and examples", "cargo", "test", "--locked", "--examples")
        run("Worked exercises in practice mode", "cargo", "test", "--locked", "--features",
            "practice", "--test", "p1480", "--test", "p2235")

    run("All reference tests", "cargo", "verify", "--locked", "--quiet")
    if not args.shared and not args.pre_push:
        run("Completed exercises", sys.executable, "tools/progress.py", "review", "--check")
    print("\nAll requested checks passed.")


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as error:
        sys.exit(f"Check failed ({error.cmd[0]}, exit {error.returncode}).")
    except OSError as error:
        sys.exit(str(error))
