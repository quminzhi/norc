# Choosing and reviewing exercises

Run the commands below from the repository root. They use Python 3.9+ and the local Rust toolchain. Your history stays in the ignored file `.progress.json`. Back up this file separately if you move to another checkout.

Single-exercise commands and filtered reviews only read headers for the selected exercises. An unrelated draft with an incomplete title can stay open. Totals and suggestions use the whole catalog. If the progress file contains a duplicate exercise ID or field, the tools stop before overwriting either value.

## Find a problem

```sh
cargo next
cargo next --web --easy --topic hashmap
cargo next --medium --topic ownership --hint
cargo progress --learning p0206
```

`cargo next` resumes a matching exercise marked `learning`, then follows the [roadmap](../ROADMAP.md). Remaining problems come in difficulty and number order. The suggestion includes a LeetCode link, the expected interface, algorithm tags and Rust concepts. Add `--hint` to see the reference's Rust focus note where available.

Use `--web` for problems in the regular set with a public Rust starter. This skips the worked examples and the local and Premium adaptations. Use `--easy` or `--medium` for difficulty. Repeat `--topic` to require every requested [topic](TOPICS.md).

## Record a result

```sh
cargo lc p0206
cargo done p0206 --review --attempts 2
cargo done p0206 --accepted
cargo progress
cargo stats
```

`cargo lc` runs practice without editing history. `cargo done` retests your own implementation and records completion only if at least one test ran and the suite passed. A first failed attempt leaves an unfinished exercise pending or learning.

- `solved` records a successful local run. `accepted` records that you manually confirmed a successful web submission with `--accepted`. Subsequent local failures preserve this history.
- `--attempts N` sets the positive total you supply. Retesting keeps this count unless you update it.
- `cargo progress --review p0206` flags a completed exercise. Use `cargo progress --clear-review p0206` to remove that flag. Flags and scheduled reviews are independent.

`cargo progress` separates the historical totals for exercises and worked examples. `cargo stats` also shows current local results across both groups, recorded attempt counts and the most recent verification and review dates.

## Review and retest

```sh
cargo review --due --list
cargo review --flagged --changed
cargo review --failed
cargo review
cargo review --check
```

Use `--list` to preview a selection, including dates and the local verification status. Without filters, review selects all completed problems. Filters can be combined.

| Filter | Selection |
| --- | --- |
| `--flagged` | Marked manually for review |
| `--changed` | Your implementation, its cases or a referenced shared fixture changed since the latest check, or an older record has no fingerprint |
| `--failed` | Latest recorded check failed, including problems edited since the failure |
| `--due` | Scheduled today or earlier, including failed checks and older records awaiting initial verification |

If you solved a problem on day 1, the planned reviews fall on days 3, 7, 14 and 30. A successful scheduled review starts the next interval from the day you ran it. Completing the fourth scheduled review ends the schedule. Early reviews leave the next date unchanged. A failure is due immediately and a successful retry starts a new cycle. Dates use the machine's local calendar.

`cargo review --check` retests without writing any records or advancing the schedule. Use it for automated checks.

`cargo done` and `cargo review` keep an exercise's previous record and review date if compilation or launch fails, no tests run, the report is ambiguous, or the files change during testing. The command exits with an error and lists the affected exercises. In a batch, other exercises with clear results still update. A reported test failure makes the exercise due again today.

The local result is `passed` or `failed` for the latest checked files. It becomes `changed` when their contents differ. Editing a reference solution alone has no effect on a practice result. Older records show `unverified` until checked. If another branch omits an exercise, its record is preserved and excluded from this checkout's totals until the file returns.
