"""Build and check the exercise index from the first lines of each Rust template."""

import argparse
from collections import Counter
from dataclasses import dataclass
from pathlib import Path
import re
import sys
from tempfile import NamedTemporaryFile


ROOT = Path(__file__).resolve().parents[1]
WORKED = frozenset({"p1480", "p2235"})
INTERFACES = {
    "Rust": "",
    "Premium": "// Local Rust adaptation. Premium problem, original Rust signature not verified.",
    "Local": "// Local Rust adaptation. The online judge does not list a Rust template.",
}
LEVELS = ("Easy", "Medium")


@dataclass(frozen=True)
class Exercise:
    id: str
    title: str
    difficulty: str
    url: str
    interface: str

    def __post_init__(self):
        if not re.fullmatch(r"p[0-9]{4}", self.id) or self.id == "p0000":
            raise ValueError(f"{self.id!r}: expected a problem ID from p0001 to p9999")
        if (
            not self.title.strip()
            or not self.title.isprintable()
            or any(c in self.title for c in "[]|<>\\")
        ):
            raise ValueError(f"{self.id}: expected a single plain-text title")
        if self.difficulty not in LEVELS or self.interface not in INTERFACES:
            raise ValueError(f"{self.id}: invalid difficulty or interface")
        if not re.fullmatch(r"https://leetcode\.com/problems/[a-z0-9]+(?:-[a-z0-9]+)*/", self.url):
            raise ValueError(f"{self.id}: invalid problem URL {self.url!r}")

    @property
    def heading(self):
        return f"// {int(self.id[1:])}. {self.title}"


def exercises(root=ROOT):
    """Return all exercises without inspecting the learner's implementation."""
    items = {}
    for path in sorted((root / "tests").glob("p*.rs")):
        with path.open(encoding="utf-8") as source:
            title, link, note = (source.readline().rstrip() for _ in range(3))
        match = re.fullmatch(r"// ([1-9][0-9]{0,3})\. (.+) \((Easy|Medium)\)", title)
        if not match or path.stem != f"p{int(match[1]):04d}" or not link.startswith("// "):
            raise ValueError(f"{path.name}: check the problem number, title, difficulty and URL")
        interface = next((name for name, text in INTERFACES.items() if note == text), "Rust")
        items[path.stem] = Exercise(path.stem, match[2], match[3], link[3:], interface)
    if not items:
        raise ValueError("No exercises found in tests/")
    return items


def render(items):
    counts = Counter()
    groups = {name: [] for name in (*LEVELS, "Worked examples")}
    for key, ex in sorted(items.items()):
        group = "Worked examples" if key in WORKED else ex.difficulty
        if key not in WORKED:
            counts[ex.interface] += 1
        groups[group].append(
            f"| {key} | [{ex.title}]({key}.rs) | [Answer](../solutions/{key}.rs) "
            f"| {ex.interface} | [LeetCode]({ex.url}) |"
        )
    index = f"""# Algorithm index

<!-- Generated from tests/pNNNN.rs by python3 tools/catalog.py --write -->

[Easy ({len(groups['Easy'])})](#easy) · [Medium ({len(groups['Medium'])})](#medium) · [Worked examples](#worked-examples) · [Topics](../docs/TOPICS.md) · [How to run](../README.md#try-one-problem)

The initial set covers Easy and Medium algorithms among the first 400 problem numbers in the [LeetCode algorithms catalog](https://leetcode.cn/problemset/). Hard, SQL and Shell problems are excluded. Counts include added exercises and exclude the worked examples. Open a title for the prompt and your implementation. Shared tests live in [cases/](cases/). The answer link opens the independent Rust reference.

| Interface | Count | Notes |
| --- | ---: | --- |
| Rust | {counts['Rust']} | A public Rust starter is available. Methods that modify an object may use a mutable receiver. |
| Local | {counts['Local']} | The judge did not list a Rust template. These exercises model the same task locally. |
| Premium | {counts['Premium']} | The Rust interface was designed for local practice. Verify the signature in the online editor if you have access. |

Use the four-digit identifier for both commands, for example `cargo lc p0206` for the exercise and `cargo sol p0206` for the reference.
"""
    lines = index.splitlines()
    for name, rows in groups.items():
        lines += [
            "", f"## {name}", "", "| ID | Exercise | Reference | Interface | Source |",
            "| --- | --- | --- | --- | --- |", *rows,
        ]
    return "\n".join(lines) + "\n"


def write_index(root, items):
    path = root / "tests/README.md"
    text = render(items)
    with NamedTemporaryFile(dir=path.parent, delete=False) as tmp:
        staged = Path(tmp.name)
    try:
        staged.write_text(text, encoding="utf-8")
        staged.chmod(0o644)
        staged.replace(path)
    finally:
        staged.unlink(missing_ok=True)


def validate_pair(root, ex):
    key = ex.id
    exercise = (root / f"tests/{key}.rs").read_text(encoding="utf-8")
    practice, marker, tail = exercise.rpartition("// Local tests only")
    tests = (root / f"tests/cases/{key}.rs").read_text(encoding="utf-8")
    reference = (root / f"solutions/{key}.rs").read_text(encoding="utf-8")
    if not marker or tail.strip() != f'include!("cases/{key}.rs");':
        raise ValueError(f"tests/{key}.rs: missing or incorrect shared case include")
    if 'feature = "reference"' in exercise or '../solutions/' in exercise:
        raise ValueError(f"tests/{key}.rs: remove the old reference switch")
    if not re.search(r"^\s*#\[test\]", tests, re.M):
        raise ValueError(f"tests/cases/{key}.rs: add at least one test")
    # A learner may remove ignore attributes to include the tests in a default run.
    guard = f'#[cfg_attr(not(feature = "practice"), ignore = "cargo lc {key}")]'
    for attr in re.findall(r"^\s*(#\[.*\bignore\b.*\])", tests, re.M):
        if attr != guard:
            raise ValueError(f"tests/cases/{key}.rs: invalid practice guard, expected {guard}")
    if not reference.startswith(ex.heading + "\n"):
        raise ValueError(f"solutions/{key}.rs: expected {ex.heading}")
    for folder, source in (("solutions", reference), ("tests/cases", tests)):
        code = re.sub(r"^\s*//.*", "", source, flags=re.M)
        if re.search(r"\b(?:todo|unimplemented)\s*!", code):
            raise ValueError(f"{folder}/{key}.rs: replace unfinished code or tests")
    if "// TODO: Summarize the problem" in practice:
        raise ValueError(f"tests/{key}.rs: write an English problem summary")
    header = " ".join(line[3:] for line in reference.split("\n\n", 1)[0].splitlines())
    if "TODO" in header or not re.search(r"Idea: [A-Za-z].*Time: \S.*Space: \S", header):
        raise ValueError(f"solutions/{key}.rs: add the idea, time and space complexity")


def validate(root=ROOT):
    items = exercises(root)
    for folder in ("solutions", "tests/cases"):
        names = {p.stem for p in (root / folder).glob("*.rs")}
        mismatches = names.symmetric_difference(items)
        if mismatches:
            raise ValueError(f"Unpaired files in {folder}: {', '.join(sorted(mismatches))}")
    if len({ex.url for ex in items.values()}) != len(items):
        raise ValueError("Duplicate problem URL in tests/")
    for ex in items.values():
        validate_pair(root, ex)
    if render(items) != (root / "tests/README.md").read_text(encoding="utf-8"):
        raise ValueError("Stale tests/README.md. Check headers and run python3 tools/catalog.py --write")
    from topics import validate_topics
    validate_topics(root, items)
    return len(items)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="Regenerate tests/README.md")
    args = parser.parse_args()
    try:
        if args.write:
            from topics import load_topics, write_topics
            items = exercises()
            write_topics(ROOT, load_topics(ROOT), items)
            write_index(ROOT, items)
        else:
            print(f"Checked {validate()} exercises with cases, references and topics.")
    except (OSError, ValueError) as error:
        sys.exit(str(error))
