"""Print the learner's Rust submission or copy it to the macOS clipboard."""

import argparse
import re
import subprocess
import sys

from catalog import ROOT, exercise_path, parse_header
from rust_source import UNFINISHED, split_source


PROJECT_ATTRIBUTES = {
    '#[cfg(not(feature = "reference"))]',
    '#[allow(unused_variables)]',
    '#[allow(unused_variables, clippy::ptr_arg)]',
}


def submission(source, key=None):
    code, visible = split_source(source, key)
    if not re.search(r"\bfn\b", visible) or UNFINISHED.search(visible):
        raise ValueError("Finish the exercise before exporting. Check for todo! or unimplemented!")
    lines = [
        line for line, tokens in zip(code.split("\n"), visible.split("\n"))
        if not (tokens.lstrip().startswith("#") and line.strip() in PROJECT_ATTRIBUTES)
    ]
    # The contiguous leading comment block is the exercise prompt.
    body = re.sub(r"\A(?://[^\n]*\n)+", "", "\n".join(lines))
    return body.lstrip("\n").rstrip() + "\n"


def main(argv=None, root=ROOT):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("id", metavar="pNNNN")
    parser.add_argument("--copy", action="store_true", help="Copy with pbcopy instead of printing")
    args = parser.parse_args(argv)
    path = exercise_path(root, args.id)
    source = path.read_text(encoding="utf-8")
    item = parse_header(path, source.split("\n", 3))
    code = submission(source, item.id)
    if item.interface != "Rust":
        print(f"{item.id} ({item.interface}) uses a local interface. Check the web signature.",
              file=sys.stderr)
    if args.copy:
        try:
            subprocess.run(["pbcopy"], input=code, text=True, check=True)
        except (OSError, subprocess.CalledProcessError) as error:
            raise ValueError("Could not run pbcopy. Omit --copy to print the submission.") from error
        print(f"Copied {item.id} to the clipboard.", file=sys.stderr)
    else:
        sys.stdout.write(code)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError) as error:
        sys.exit(str(error))
