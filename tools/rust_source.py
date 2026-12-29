"""Inspect exercise code without treating Rust literals or comments as code."""

import re


UNFINISHED = re.compile(r"\b(?:todo|unimplemented)\s*!")
# Keep lifetimes such as 'a visible while skipping quoted character literals.
QUOTED = re.compile(
    r'//[^\n]*|/\*|\b(?:br|cr|r)(#{0,255})".*?"\1|"(?:[^"\\]|\\.)*"'
    r"|'(?:[^'\\\n]|\\.)'",
    re.S,
)


def mask_source(source):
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
    return "".join(visible), markers


def split_source(source, key=None):
    """Split at the only standalone marker, ignoring comments and literals."""
    visible, markers = mask_source(source)
    if len(markers) != 1:
        location = f"tests/{key}.rs: " if key is not None else ""
        raise ValueError(f"{location}Expected exactly one // Local tests only line")
    end = markers[0]
    if key is not None:
        tail = source[end:].partition("\n")[2]
        if tail.strip() != f'include!("cases/{key}.rs");':
            raise ValueError(f"tests/{key}.rs: missing or incorrect shared case include. "
                             "Place all submission code above // Local tests only.")
    return source[:end], visible[:end]
