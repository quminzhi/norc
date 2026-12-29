"""Check the local toolchain independently of unfinished Rust exercises."""

import argparse
import json
from pathlib import Path
import platform
import re
import subprocess
import sys
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[1]


def run(*cmd, stdin=None):
    result = subprocess.run(cmd, cwd=ROOT, input=stdin, capture_output=True, text=True, timeout=30)
    if result.returncode:
        raise ValueError(result.stderr.strip() or result.stdout.strip() or f"{cmd[0]} failed")
    return result.stdout.strip()


def version(text):
    match = re.search(r"\b(\d+)\.(\d+)(?:\.(\d+))?", text)
    if not match:
        raise ValueError(f"Unrecognized version {text!r}")
    return tuple(map(int, match.groups("0")))


def toolchain():
    compiler = run("rustc", "--version")
    cargo = run("cargo", "--version")
    data = run("cargo", "metadata", "--frozen", "--no-deps", "--format-version", "1")
    minimum = json.loads(data)["packages"][0]["rust_version"]
    if min(version(compiler), version(cargo)) < version(minimum):
        raise ValueError(f"{compiler}, {cargo}. Need Rust {minimum} or newer. "
                         "Check PATH and run rustup show active-toolchain in the project.")
    return f"{compiler}, {cargo}\n       {run('rustc', '--print', 'sysroot')}"


def link_and_run():
    with TemporaryDirectory(prefix="norc-doctor-") as tmp:
        binary = Path(tmp) / ("probe.exe" if sys.platform == "win32" else "probe")
        run("rustc", "--edition=2024", "--crate-name", "probe", "-", "-o", binary,
            stdin='fn main() { println!("norc"); }')
        if run(binary) != "norc":
            raise ValueError("Unexpected output from the Rust program")
    return "Rust 2024 compiled, linked and ran"


def diagnose():
    print(f"Python {platform.python_version()} ({sys.executable})")
    checks = [
        ("Rust", toolchain),
        ("Build", link_and_run),
        ("Format", lambda: run("rustfmt", "--version")),
        ("Clippy", lambda: run("cargo", "clippy", "--version")),
        ("Git", lambda: run("git", "--version")),
    ]
    failed = []
    for label, probe in checks:
        try:
            print(f"[ok]   {label}  {probe()}")
        except (OSError, ValueError, subprocess.TimeoutExpired) as error:
            print(f"[fail] {label}  {error}")
            failed.append(label)
    if sys.platform == "darwin":
        try:
            print(f"[info] LLDB  {run('xcrun', '--find', 'lldb')} (launch permission not tested)")
        except (OSError, ValueError, subprocess.TimeoutExpired) as error:
            print(f"[info] Optional macOS debugger unavailable. {error}")
    count = sum(1 for _ in (ROOT / "learn/book").glob("*/ex*.rs"))
    print(f"[info] {count} local Rust book examples (optional)")
    return int(bool(failed))


if __name__ == "__main__":
    argparse.ArgumentParser(description=__doc__).parse_args()
    if sys.version_info < (3, 9):
        sys.exit("Install Python 3.9 or newer as python3.")
    sys.exit(diagnose())
