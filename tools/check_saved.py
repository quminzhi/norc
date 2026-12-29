"""Select one Cargo target for rust-analyzer when a file is saved."""

import os
from pathlib import Path
import re
import sys


ROOT = Path(__file__).resolve().parents[1]


def check_target(source):
    """Return Cargo check arguments and any extra environment variables."""
    practice = ["--features", "practice"]
    if source is not None and source.suffix == ".rs":
        folder, name = source.parent.as_posix(), source.stem
        if re.fullmatch(r"p[0-9]{4}", name):
            if folder in ("tests", "tests/cases"):
                return [*practice, "--test", name], {}
            if folder == "solutions":
                return ["--features", "reference", "--test", "aggregate"], {"NORC_REFERENCE": name}
        if folder in ("learn/labs", "examples") or source == Path("tools/study.rs"):
            return [*practice, "--example", name], {}
        if source == Path("tools/aggregate.rs"):
            return ["--features", "aggregate", "--test", "aggregate"], {}
    # Startup, shared fixtures and changes outside known targets need a full check.
    return [*practice, "--all-targets"], {}


if __name__ == "__main__":
    source = None
    if len(sys.argv) == 2:
        path = Path(sys.argv[1]).resolve()
        if path.is_relative_to(ROOT):
            source = path.relative_to(ROOT)
    args, env = check_target(source)
    os.chdir(ROOT)
    # Replace the wrapper so cancelling an editor check also stops Cargo.
    os.execvpe("cargo", ["cargo", "check", "--message-format=json", *args], {**os.environ, **env})
