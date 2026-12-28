"""Extract code blocks from the mdBook print view for personal study without executing them."""

import html
from pathlib import Path
import re
import sys
from tempfile import TemporaryDirectory
from urllib.request import urlopen


SITE = "https://rust-for-c-programmers.com/"
HERE = Path(__file__).resolve().parent
PAGES = """
01why 02basic_structure 03install_rust 04rustc_and_cargo 05common_concepts
06ownership 07controlflow 08functions 09structs 10enums 11traits_and_generics
12closures 13iterators 14optiontypes 15error_handling 16type_conversions
17code_organization 18collections 19smart_pointers 20OOP 21patterns 22threads
23cargo 24testing 25unsafe_rust 26macros
""".split()
EXTENSIONS = {
    "rust": "rs", "bash": "sh", "text": "txt", "toml": "toml",
    "c": "c", "cpp": "cpp", "java": "java",
}
LABELS = {
    "bash": "Command", "toml": "Configuration", "text": "Output or directory tree",
    "cpp": "C++", "c": "C", "java": "Java",
}

# Each chapter numbers every block, including C examples, commands, configuration and output.
NOTES = {
    (2, 22): "Reads a line from stdin",
    (5, 17): "Rust 2024 rejects shared references to mutable statics",
    (6, 13): "Expected compiler error E0502",
    (6, 14): "Expected compiler error E0502",
    (6, 16): "Expected compiler error E0106",
    (7, 3): "Expected compiler error E0308",
    (7, 6): "Expected compiler error E0308",
    (8, 2): "Accepts command-line arguments",
    (8, 3): "Returns an error when the file is missing",
    (8, 17): "Expected compiler error E0308",
    (13, 25): "Reads or writes temporary files",
    (15, 2): "File operations and error handling",
    (15, 8): "Missing return value in the original example (E0308)",
    (15, 9): "Returns an error if the configuration file is missing",
    (15, 10): "Reads or writes temporary files",
    (15, 11): "Reads or writes temporary files",
    (15, 17): "Catches a panic",
    (17, 8): "Requires rand",
    (22, 14): "Requires rayon",
    (22, 15): "Requires rayon",
    (22, 16): "Requires nightly and portable_simd",
    (24, 1): "Includes an intentionally failing test",
    (24, 2): "Includes an intentionally failing test",
    (24, 4): "Unit test",
    (24, 15): "Unit test",
    (24, 20): "Unit test",
    (24, 22): "Includes an intentionally failing test",
    (24, 27): "Requires nightly",
    (25, 7): "Requires libc",
    (25, 8): "Requires libc",
    (25, 15): "Includes architecture-specific assembly",
    (25, 19): "Dangling pointer, undefined behavior if dereferenced",
}


def describe(key, language, flags):
    if language != "rust":
        return LABELS[language]
    if key in NOTES:
        return NOTES[key]
    if "ignore" in flags:
        return "Fragment or project context required"
    if "compile_fail" in flags:
        return "Expected compiler error"
    if "should_panic" in flags:
        return "Expected panic"
    if "no_run" in flags:
        return "Compile only"
    return "Standalone program"


def extract(page, dest):
    # Keep the code hidden by mdBook, including main and type definitions.
    # Strip HTML tags before decoding entities so Rust generics survive.
    chapters = re.split(r'(?=<h1 id=")', page.split("<main>", 1)[1])[1:]
    total = rust = 0
    for ch, name in enumerate(PAGES, 1):
        body = chapters[ch - 1]
        if ch > 1 and not body.startswith(f'<h1 id="chapter-{ch}-'):
            raise ValueError(f"The heading for chapter {ch} does not match the index. Check the source edition.")
        folder = dest / f"{ch:02}_{name[2:].lower()}"
        folder.mkdir()
        url = SITE + name + ".html"
        rows = [
            f"# {ch:02} · [Online chapter]({url})", "",
            "[Study guide](../../README.md) · Rust for C Programmers © 2025 S. Salewski", "",
        ]
        number = 0
        headings = list(re.finditer(r'<h[1-6] id="([^"]+)">(.*?)</h[1-6]>', body, re.S))
        for i, heading in enumerate(headings):
            anchor, title = heading.groups()
            end = headings[i + 1].start() if i + 1 < len(headings) else len(body)
            section = body[heading.end():end]
            blocks = re.findall(r'<pre[^>]*><code([^>]*)>(.*?)</code></pre>', section, re.S)
            if not blocks:
                continue
            title = re.sub(r"<[^>]*>", "", title).replace("[", "&#91;").replace("]", "&#93;")
            rows.extend([f"## [{title}]({url}#{anchor})", ""])
            slug = re.sub(r"[^a-zA-Z0-9_]", "_", re.sub(r"^\d+-", "", anchor))
            for flags, raw in blocks:
                number += 1
                match = re.search(r"language-(\w+)", flags)
                lang = match[1] if match else "text"
                code = html.unescape(re.sub(r'</?span\b[^>]*>', "", raw))
                file = f"ex{number:02}_{slug}.{EXTENSIONS[lang]}"
                (folder / file).write_text(code, encoding="utf-8")
                note = describe((ch, number), lang, flags)
                if lang == "rust" and re.search(r"\bunsafe\b", re.sub(r"//.*", "", code)):
                    note += " · unsafe, compile only"
                rows.append(f"- [{file}]({file})  ·  {note}")
                rust += lang == "rust"
            rows.append("")
        if not number:
            rows.append("This introductory chapter has no code blocks.")
        (folder / "README.md").write_text("\n".join(rows) + "\n", encoding="utf-8")
        total += number
    if total != page.count("<pre") or (total, rust) != (600, 487):
        raise ValueError("The block count or layout changed. Review chapter numbers and special example flags.")
    print(f"Extracted {total} blocks, including {rust} Rust examples.")


if __name__ == "__main__":
    destination = HERE / "book"
    if destination.exists():
        sys.exit("learn/book already exists. No files were overwritten.")
    if len(sys.argv) == 2:
        page = Path(sys.argv[1]).read_text(encoding="utf-8")
    elif len(sys.argv) == 1:
        with urlopen(SITE + "print.html", timeout=45) as response:
            page = response.read().decode("utf-8")
    else:
        sys.exit("Usage: python3 learn/import_book.py [local-print.html]")
    with TemporaryDirectory(dir=HERE) as tmp:
        output = Path(tmp) / "book"
        output.mkdir()
        extract(page, output)
        output.rename(destination)
