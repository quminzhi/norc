"""Print the learner's Rust submission or copy it to the macOS clipboard."""

import argparse
import re
import subprocess
import sys

from catalog import ROOT, exercises


PROJECT_ATTRIBUTES = {
    '#[cfg(not(feature = "reference"))]',
    '#[allow(unused_variables)]',
    '#[allow(unused_variables, clippy::ptr_arg)]',
}
# Keep lifetimes such as 'a visible while skipping quoted character literals.
QUOTED = re.compile(
    r'//[^\n]*|/\*|\b(?:br|cr|r)(#{0,255})".*?"\1|"(?:[^"\\]|\\.)*"'
    r"|'(?:[^'\\\n]|\\.)'",
    re.S,
)


def split_source(source):
    """Mask comments and literals without changing line or character offsets."""
    visible = list(source)
    markers = []
    pos = 0
    while match := QUOTED.search(source, pos):
        start, pos = match.span()
        if match[0] == "/*":
            depth = 1
            for token in re.finditer(r"/\*|\*/", source[pos:]):
                depth += 1 if token[0] == "/*" else -1
                if not depth:
                    pos += token.end()
                    break
            else:
                raise ValueError("Unclosed block comment")
        elif match[0].rstrip() == "// Local tests only":
            if not source[source.rfind("\n", 0, start) + 1:start].strip():
                markers.append(start)
        visible[start:pos] = re.sub(r"[^\n]", " ", source[start:pos])
    if len(markers) != 1:
        raise ValueError("Expected exactly one // Local tests only line")
    end = markers[0]
    return source[:end], "".join(visible[:end])


def submission(source):
    code, visible = split_source(source)
    if not re.search(r"\bfn\b", visible) or re.search(r"\b(?:todo|unimplemented)\s*!", visible):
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
    item = exercises(root).get(args.id)
    if not item:
        raise ValueError(f"Unknown exercise {args.id!r}. Use an ID such as p0001.")
    source = (root / f"tests/{item.id}.rs").read_text(encoding="utf-8")
    code = submission(source)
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
