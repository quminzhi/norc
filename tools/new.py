"""Create an independent exercise, shared cases and reference, then update both indexes."""

import argparse
import re
from string import Template
import sys

from catalog import ROOT, INTERFACES, LEVELS, Exercise, exercises, render, write_index
from locks import project_lock
from topics import INDEX, TABLE, check_tags, load_topics, validate_topics, write_topics


def create(key, title, difficulty, interface="Rust", slug=None, root=ROOT,
           algorithm="general", rust="general"):
    title = title.strip()
    if slug is None:
        slug = re.sub("[^a-z0-9]+", "-", title.lower()).strip("-")
    ex = Exercise(key, title, difficulty, f"https://leetcode.com/problems/{slug}/", interface)
    tags = (algorithm.split(","), rust.split(","))
    check_tags(key, tags)
    # Take the lock before reading either index and hold it through rollback.
    with project_lock(root, "catalog"):
        return _create(root, ex, tags)


def _create(root, ex, tags):
    key = ex.id
    test = root / f"tests/{key}.rs"
    cases = root / f"tests/cases/{key}.rs"
    answer = root / f"solutions/{key}.rs"
    if any(p.exists() for p in (test, cases, answer)):
        raise ValueError(f"{key}: exercise, cases or reference already exists. No files changed.")
    items = exercises(root)
    if any(item.url == ex.url for item in items.values()):
        raise ValueError(f"An exercise already uses {ex.url}. Check the title or pass --slug.")
    if render(items) != (root / "tests/README.md").read_text(encoding="utf-8"):
        raise ValueError("Check existing edits to tests/README.md before adding an exercise")
    validate_topics(root, items)
    topics = load_topics(root)
    note = INTERFACES[ex.interface]
    template = Template((root / "template.rs").read_text(encoding="utf-8"))
    practice = template.substitute(
        number=int(key[1:]), title=ex.title, difficulty=ex.difficulty, url=ex.url, id=key,
        note=note.removeprefix("//") + "\n//" if note else "",
    )
    shared = f"""struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc {key}")]
fn example() {{
    let _ = Solution::solve();
    todo!("Replace this test with assertions for examples and edge cases");
}}
"""
    reference = f"""{ex.heading}
// Idea: TODO
// Time: TODO. Space: TODO.

impl Solution {{
    pub fn solve() -> i32 {{
        todo!()
    }}
}}
"""
    created = []
    previous = {root / name: (root / name).read_bytes() for name in (TABLE, INDEX, "tests/README.md")}
    try:
        for path, content in ((test, practice), (cases, shared), (answer, reference)):
            with path.open("x", encoding="utf-8") as file:
                created.append(path)
                file.write(content)
        items[key] = ex
        topics[key] = tags
        write_index(root, items)
        write_topics(root, topics, items)
    except (OSError, ValueError):
        for path in created:
            path.unlink()
        for path, content in previous.items():
            if not path.exists() or path.read_bytes() != content:
                path.write_bytes(content)
        raise
    return ex


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("key", metavar="pNNNN")
    parser.add_argument("title")
    parser.add_argument("difficulty", choices=LEVELS)
    parser.add_argument("--interface", choices=INTERFACES, default="Rust")
    parser.add_argument("--slug", help="Override the URL slug inferred from the title")
    parser.add_argument("--algorithm", default="general", help="Comma-separated algorithm tags")
    parser.add_argument("--rust", default="general", help="Comma-separated Rust tags")
    try:
        ex = create(**vars(parser.parse_args()))
    except (OSError, ValueError) as error:
        sys.exit(str(error))
    print(f"Added {ex.id} to both indexes. Check the URL {ex.url}")
    print(f"Edit tests/{ex.id}.rs and tests/cases/{ex.id}.rs to add the prompt, signature and tests.")
    print(f"Complete solutions/{ex.id}.rs and its complexity notes before running checks.")
