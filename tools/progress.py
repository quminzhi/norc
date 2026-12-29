"""Track practice, local verification and self-reported LeetCode acceptance."""

import argparse
from collections import Counter
from contextlib import contextmanager, nullcontext
from datetime import date, timedelta
from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory

from catalog import ROOT, WORKED, exercises, read_exercise, valid_id
from locks import project_lock
from topics import load_topics


# Solve on day 1 and revisit on days 3, 7, 14 and 30.
INTERVALS = (2, 4, 7, 16)
DATES = ("last_verified", "last_reviewed", "next_review")
FIELDS = {"status", "review", "attempts", "verification", "fingerprint", "stage", *DATES}


def unique_object(pairs):
    """Reject duplicate exercise IDs and fields before a write can lose history."""
    data = {}
    for key, value in pairs:
        if key in data:
            raise ValueError(f"Duplicate key {key!r}")
        data[key] = value
    return data


def load(path):
    if not path.exists():
        return {}
    try:
        records = json.loads(path.read_text(encoding="utf-8"), object_pairs_hook=unique_object)
    except ValueError as exc:
        raise ValueError(f"Invalid {path.name}. Check the JSON. {exc}") from exc
    if not isinstance(records, dict):
        raise ValueError(f"Expected an object in {path.name}")
    # A valid record may belong to another branch. Keep it through future writes.
    for key, row in records.items():
        try:
            if (not valid_id(key)
                    or not isinstance(row, dict) or set(row) - FIELDS
                    or row.get("status") not in ("learning", "solved", "accepted")
                    or not isinstance(row.get("review"), bool)
                    or (row["status"] == "learning" and row["review"])
                    or type(row.get("attempts", 1)) is not int or row.get("attempts", 1) < 1
                    or type(row.get("stage", 0)) is not int
                    or not 0 <= row.get("stage", 0) <= len(INTERVALS)
                    or row.get("verification", "passed") not in ("passed", "failed")
                    or ("fingerprint" in row and "verification" not in row)
                    or ("fingerprint" in row and not re.fullmatch("[a-f0-9]{64}", row["fingerprint"]))):
                raise ValueError
            for field in DATES:
                if field in row and date.fromisoformat(row[field]).isoformat() != row[field]:
                    raise ValueError
        except (TypeError, ValueError):
            raise ValueError(f"Invalid entry {key!r} in {path.name}") from None
    return records


@contextmanager
def edit(path):
    """Lock the short read/modify/replace step, never a Cargo invocation."""
    with project_lock(path.parent, "progress"):
        records = load(path)
        before = json.dumps(records, indent=2, sort_keys=True)
        yield records
        after = json.dumps(records, indent=2, sort_keys=True)
        if after == before:
            return
        with TemporaryDirectory(dir=path.parent) as temp:
            tmp = Path(temp) / path.name
            tmp.write_text(after + "\n", encoding="utf-8")
            tmp.replace(path)


def fingerprint(root, key):
    """Hash the learner's file, shared cases and only the fixtures used here."""
    tests = root / "tests"
    digest = sha256()

    def add(name):
        path = tests / name
        digest.update(name.encode() + b"\0")
        if not path.exists():
            return b""
        data = path.read_bytes()
        digest.update(data + b"\0")
        return data

    add(f"{key}.rs")
    cases = add(f"cases/{key}.rs")
    for fixture in re.findall(rb'#\[path = "\.\./common/(\w+\.rs)"\]', cases):
        add("common/" + fixture.decode())
    return digest.hexdigest()


def local_status(root, key, row):
    if "fingerprint" not in row:
        return "unverified"
    if fingerprint(root, key) != row["fingerprint"]:
        return "changed"
    return row["verification"]


def due(row, today):
    return row.get("next_review", "") <= today.isoformat() and row.get("stage", 0) < len(INTERVALS)


def record(row, today, passed, digest, reviewing):
    # Early retests and CI checks must not burn through the review schedule.
    stage = row.get("stage", 0)
    if not passed:
        row["stage"] = 0
        row["next_review"] = today.isoformat()
    elif row.get("verification") != "passed" or (reviewing and due(row, today)):
        stage = stage + 1 if row.get("verification") == "passed" else 0
        row["stage"] = stage
        if stage == len(INTERVALS):
            row.pop("next_review", None)
        else:
            row["next_review"] = (today + timedelta(days=INTERVALS[stage])).isoformat()
    row.update(verification="passed" if passed else "failed", last_verified=today.isoformat(),
               fingerprint=digest)
    if reviewing:
        row["last_reviewed"] = today.isoformat()


def describe(key, row, title="", local=None):
    fields = [key, row["status"]]
    if title:
        fields.append(title)
    if "attempts" in row:
        fields.append(f"attempts={row['attempts']}")
    if row["review"]:
        fields.append("[review]")
    if local:
        fields.append(f"local={local}")
        if local == "changed":
            fields.append(f"last_result={row['verification']}")
        fields.extend(f"{k}={row[k]}" for k in DATES if k in row)
    return "  ".join(fields)


def summary(root, problems, records, today, stats):
    def show(label, keys):
        counts = Counter(records.get(key, {}).get("status", "pending") for key in keys)
        done = counts["solved"] + counts["accepted"]
        print(f"{label:<16} {done:>3} / {sum(counts.values()):<3}   "
              f"{counts['learning']} learning, {counts['solved']} local only, "
              f"{counts['accepted']} accepted, {counts['pending']} pending")

    regular = sorted(problems.keys() - WORKED)
    for level in ("Easy", "Medium"):
        show(level, (key for key in regular if problems[key].difficulty == level))
    show("Total", regular)
    show("Worked examples", problems.keys() & WORKED)
    completed = {k: v for k, v in records.items() if v["status"] != "learning"}
    local = {k: local_status(root, k, row) for k, row in completed.items()}
    for label, keys in (
        ("Learning", records.keys() - completed.keys()),
        ("Review", [k for k in completed if records[k]["review"]]),
        ("Due", [k for k in completed if due(records[k], today)]),
        ("Last failed", [k for k in completed if records[k].get("verification") == "failed"]),
        ("Changed", [k for k in completed if local[k] in ("changed", "unverified")]),
    ):
        print(f"{label:<16} {' '.join(sorted(keys)) or '-'}")
    if stats:
        counts = Counter(local.values())
        print("Latest local results including worked examples")
        for state in ("passed", "failed", "changed", "unverified"):
            print(f"{state:<16} {counts[state]}")
        attempts = [row["attempts"] for row in completed.values() if "attempts" in row]
        print(f"Recorded attempts  {sum(attempts)} across {len(attempts)} exercises")
        for field in ("last_verified", "last_reviewed"):
            print(f"{field:<16} {max((r.get(field, '-') for r in completed.values()), default='-')}")


def suggest(root, problems, records, args):
    route = {}
    heading = "ROADMAP.md"
    for line in (root / "ROADMAP.md").read_text(encoding="utf-8").splitlines():
        if line.startswith("## "):
            heading = line[3:]
        for key in re.findall(r"\[(p\d{4})\]\(tests/\1\.rs\)", line):
            route[key] = heading
    topics = load_topics(root)
    fallback = sorted(problems, key=lambda k: (problems[k].difficulty, k))
    for stage in ("learning", "pending"):
        for key in dict.fromkeys([*route, *fallback]):
            if key not in problems or records.get(key, {}).get("status", "pending") != stage:
                continue
            item = problems[key]
            if args.web and (item.interface != "Rust" or key in WORKED):
                continue
            if args.level and item.difficulty != args.level:
                continue
            algorithms, rust = topics.get(key, ([], []))
            if not set(args.topic).issubset(algorithms + rust):
                continue
            if key in route:
                print(f"ROADMAP.md  {route[key]}")
            print(f"{key}  {item.title} ({item.difficulty})")
            print(f"Interface   {item.interface}\n{item.url}")
            print(f"Algorithms  {', '.join(algorithms) or '-'}\nRust        {', '.join(rust) or '-'}")
            if args.hint:
                solution = (root / "solutions" / f"{key}.rs").read_text(encoding="utf-8")
                focus = re.search(r"^// (Rust focus: .+)$", solution, re.M)
                print(focus[1] if focus else "No Rust focus note for this exercise.")
            print(f"Practice    cargo lc {key}\nReference   cargo sol {key}")
            return
    if args.web or args.level or args.topic:
        print("No matching unfinished exercises. Check the filters and docs/TOPICS.md.")
    else:
        print("All exercises completed. Run cargo review to practice again.")


def test_summaries(output):
    """Keep unknown and empty reports distinct from genuine test failures."""
    for line in re.findall(r"^test result: (.*)$", output, re.M):
        if re.match(r"ok\. [1-9]\d* passed; 0 failed; \d+ ignored\b", line):
            yield True
        elif re.match(r"FAILED\. \d+ passed; [1-9]\d* failed; \d+ ignored\b", line):
            yield False
        else:
            yield None


def practice(root, keys):
    if len(keys) == 1:
        cmd = ["cargo", "lc", keys[0]]
    else:
        cmd = ["cargo", "test", "--features", "practice", "--no-fail-fast"]
        for key in keys:
            cmd.extend(["--test", key])
    result = subprocess.run(cmd, cwd=root, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    print(result.stdout, end="")
    output = re.sub(r"\x1b\[[0-9;]*m", "", result.stdout)
    runs = re.split(r"^\s*Running tests[/\\](p\d{4})\.rs\s", output, flags=re.M)
    if len(runs) == 1:
        # Quiet Cargo can omit target names. Never assign mixed results by order.
        summaries = list(test_summaries(output))
        if not result.returncode and summaries == [True] * len(keys):
            return dict.fromkeys(keys, True)
        if len(keys) == 1 and summaries == [False]:
            return {keys[0]: False}
        return {}

    counts = Counter(runs[1::2])
    outcomes = {}
    for key, report in zip(runs[1::2], runs[2::2]):
        if key in keys and counts[key] == 1:
            summaries = list(test_summaries(report))
            if len(summaries) == 1 and summaries[0] is not None:
                outcomes[key] = summaries[0]
    if result.returncode and len(outcomes) == len(keys) and all(outcomes.values()):
        return {}
    return outcomes


def verify(root, path, keys, args, today):
    digests = {key: fingerprint(root, key) for key in keys}
    results = practice(root, keys)
    missing = set(keys) - results.keys()
    reviewing = args.command == "review"
    updates = nullcontext() if reviewing and args.check else edit(path)
    with updates as records:
        for key, passed in results.items():
            if fingerprint(root, key) != digests[key]:
                print(f"{key} changed during testing. Run it again.")
                missing.add(key)
                continue
            if records is None:
                continue
            row = records.get(key, {})
            if (reviewing or not passed) and row.get("status") not in ("solved", "accepted"):
                continue
            if not reviewing and passed:
                row["status"] = "accepted" if args.accepted or row.get("status") == "accepted" else "solved"
                row["review"] = args.review or row.get("review", False)
                if args.attempts is not None:
                    row["attempts"] = args.attempts
            record(row, today, passed, digests[key], reviewing)
            records[key] = row
            print(describe(key, row, local=row["verification"]))
    if missing:
        raise ValueError(f"No reliable test result for {', '.join(sorted(missing))}. "
                         "Progress for those exercises is unchanged.")
    if not all(results.values()):
        raise ValueError("Practice verification failed. Check the results above.")


def arguments(argv):
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    edit_args = commands.add_parser("progress", help="Show or update local status")
    flags = edit_args.add_mutually_exclusive_group()
    flags.add_argument("--learning", metavar="ID", help="Resume an unfinished exercise")
    flags.add_argument("--review", metavar="ID", help="Flag a completed exercise")
    flags.add_argument("--clear-review", metavar="ID", help="Remove a review flag")
    commands.add_parser("stats", help="Show completion, current results and attempt counts")
    upcoming = commands.add_parser("next", help="Resume learning or follow ROADMAP.md")
    upcoming.add_argument("--hint", action="store_true", help="Reveal the Rust focus note")
    upcoming.add_argument("--web", action="store_true", help="Only public Rust exercises outside warmups")
    level = upcoming.add_mutually_exclusive_group()
    for difficulty in ("Easy", "Medium"):
        level.add_argument("--" + difficulty.lower(), dest="level", action="store_const", const=difficulty)
    upcoming.add_argument("--topic", action="append", default=[], type=str.lower, help="Require a topic tag")
    done = commands.add_parser("done", help="Test your code before recording completion")
    done.add_argument("id")
    done.add_argument("--accepted", action="store_true", help="Confirm acceptance on LeetCode")
    done.add_argument("--attempts", type=int, metavar="N", help="Record a total attempt count")
    done.add_argument("--review", action="store_true", help="Flag for later review")
    review = commands.add_parser("review", help="Retest completed exercises")
    for flag, help_text in (
        ("flagged", "Only manually flagged exercises"),
        ("changed", "Changed or never verified against the current files"),
        ("failed", "Last recorded verification failed"),
        ("due", "Scheduled for today or overdue"),
    ):
        review.add_argument("--" + flag, action="store_true", help=help_text)
    mode = review.add_mutually_exclusive_group()
    mode.add_argument("--list", action="store_true", help="List exercises without retesting")
    mode.add_argument("--check", action="store_true", help="Retest without changing progress")
    return parser.parse_args(argv)


def review(root, path, records, args, today):
    keys = []
    for key, row in sorted(records.items()):
        if (row["status"] == "learning" or (args.flagged and not row["review"])
                or (args.due and not due(row, today))
                or (args.failed and row.get("verification") != "failed")):
            continue
        local = local_status(root, key, row) if args.list or args.changed else None
        if args.changed and local not in ("changed", "unverified"):
            continue
        item = read_exercise(root, key)
        keys.append(key)
        if args.list:
            print(describe(key, row, item.title, local))
    if not keys:
        print("No matching completed exercises.")
    elif not args.list:
        verify(root, path, keys, args, today)


def mark(path, key, args):
    with edit(path) as records:
        if args.learning:
            if records.get(key, {}).get("status") in ("solved", "accepted"):
                raise ValueError(f"{key} is complete. Use --review to revisit it.")
            records.setdefault(key, {"status": "learning", "review": False})
        else:
            if records.get(key, {}).get("status") not in ("solved", "accepted"):
                raise ValueError(f"Run cargo done {key} before setting a review flag.")
            records[key]["review"] = bool(args.review)
    print(describe(key, records[key]))


def in_checkout(records, present):
    absent = records.keys() - present
    if absent:
        print(f"Kept {len(absent)} record(s) outside this checkout.", file=sys.stderr)
        return {k: row for k, row in records.items() if k in present}
    return records


def main(argv=None, root=ROOT, today=None):
    args = arguments(argv)
    today = today or date.today()
    path = root / ".progress.json"
    if args.command == "progress":
        key = args.learning or args.review or args.clear_review
        if key is not None:
            read_exercise(root, key)
            return mark(path, key, args)

    records = load(path)
    if args.command == "done":
        read_exercise(root, args.id)
        if args.attempts is not None and args.attempts < 1:
            raise ValueError("The number of attempts must be positive.")
        return verify(root, path, [args.id], args, today)

    # Only summaries and suggestions need every exercise's metadata.
    if args.command == "review":
        present = {key for key in records if (root / f"tests/{key}.rs").is_file()}
        return review(root, path, in_checkout(records, present), args, today)
    problems = exercises(root)
    records = in_checkout(records, problems.keys())
    if args.command == "next":
        return suggest(root, problems, records, args)
    return summary(root, problems, records, today, args.command == "stats")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError) as error:
        sys.exit(str(error))
