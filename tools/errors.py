"""Verify an intentional compiler error and its repair without running either program."""

import argparse
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory


LABS = Path(__file__).resolve().parents[1] / "learn/compile_fail"


def check(path, verbose=False):
    expected = path.name.split("_", 1)[0].upper()
    with TemporaryDirectory() as output:
        cmd = ["rustc", "--edition=2021", "--emit=metadata", "--out-dir", output, str(path)]
        broken = subprocess.run([*cmd, "--error-format=json"], capture_output=True, text=True)
        try:
            diagnostics = [json.loads(line) for line in broken.stderr.splitlines()]
        except ValueError as exc:
            raise ValueError(f"{path.name} did not emit Rust diagnostics.\n{broken.stderr}") from exc
        # The compiler also emits an uncoded summary after the primary errors.
        errors = [d for d in diagnostics if d["level"] == "error"
                  and not d["message"].startswith("aborting due to ")]
        codes = [(d["code"] or {}).get("code") for d in errors]
        if broken.returncode != 1 or codes != [expected]:
            detail = "".join(d["rendered"] for d in diagnostics)
            raise ValueError(f"{path.name} expected only {expected}, received {codes}.\n{detail}")
        if verbose:
            print(errors[0]["rendered"])
        repaired = subprocess.run([*cmd, "--cfg", "fixed"], capture_output=True, text=True)
        if repaired.returncode:
            raise ValueError(f"{path.name} failed with --cfg fixed.\n{repaired.stderr}")
    print(f"{expected}  {errors[0]['message']}  [fix checked]")


def main():
    labs = {p.name.split("_", 1)[0].upper(): p for p in sorted(LABS.glob("e????_*.rs"))}
    parser = argparse.ArgumentParser(prog="cargo errors", description=__doc__)
    parser.add_argument("code", type=str.upper, nargs="?", choices=labs, help="Show the full diagnostic")
    code = parser.parse_args().code
    if not labs:
        sys.exit(f"No error labs found in {LABS}")
    for path in ([labs[code]] if code else labs.values()):
        check(path, verbose=bool(code))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError) as error:
        sys.exit(str(error))
