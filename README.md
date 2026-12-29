# norc

[中文上手指南](docs/START.zh-CN.md) · [Study roadmap](ROADMAP.md) · [Practice by topic](docs/TOPICS.md)

Learn Rust through [language examples](learn/README.md) and [algorithm practice](tests/README.md). The exercise set covers **316 Easy and Medium algorithms** among LeetCode problems 1–400. Each exercise has an English problem summary, a Rust template, tests, and a separate [reference implementation](solutions/) with a short explanation and complexity analysis.

## Get started

With rustup, the [toolchain file](rust-toolchain.toml) selects Rust 1.95.0 and the required components. The study commands use Python 3.9+ and the standard library. Run these commands at the project root.

```sh
cargo doctor                                 # Diagnose the compiler, linker and tools
cargo smoke                                  # Check the labs, examples and two warmups
cargo run --example 01_move_and_copy         # Try the first Rust lab
cargo lc p0001                               # Test the existing Two Sum implementation
cargo next --web --easy                      # Choose a practice problem
```

If Cargo cannot start, run `python3 tools/doctor.py` directly. Follow the [study roadmap](ROADMAP.md) or try the [VS Code and terminal debugging guide](docs/DEBUGGING.md). The [book examples](learn/README.md) are optional.

## Try one problem

1. Open [Palindrome Number](tests/p0009.rs). Read the contract and replace `todo!()` with your implementation.
2. Run `cargo lc p0009`. An untouched template intentionally fails with `not yet implemented`.
3. Compare your approach with the [reference](solutions/p0009.rs). Run `cargo sol p0009` to check it against the same tests. Use `cargo done p0009` to retest and [record your progress](docs/PROGRESS.md).

```sh
cargo lc p0001 equal_values_need_two_indices   # One test group
cargo lc p0001 -- --nocapture                 # Show dbg! output
cargo sol p0001                               # Reference implementation
cargo verify                                 # All references
cargo verify -- p0001:: p0009::              # Reuse the suite for selected references
```

The [Cargo aliases](.cargo/config.toml) select different implementations at compile time. `lc` tests your code in `tests/`. `sol` runs the same cases against the matching file from `solutions/`. A plain `cargo test` skips practice tests marked as ignored. Use `cargo review --check` to retest completed exercises without changing progress.

## Submitting on LeetCode

Use `cargo export p0001` to print the submission or `cargo export p0001 --copy` to copy it on macOS. Keep helpers above `// Local tests only`. The exporter checks that only the matching test include follows this line before it writes to the clipboard. The online judge supplies types such as `ListNode` and `TreeNode`. For design problems, include the data structure as well as its methods.

The [index](tests/README.md) marks local adaptations and Premium problems. Check the web editor's signature before submitting those. The tests exercise examples and edge cases, including alternative valid outputs, graph identity and repeated method calls. They do not prove time bounds or statistical uniformity.

## Study route for C and C++ programmers

| Topic | Practice |
| --- | --- |
| Expressions and types | [Add Two Integers](tests/p2235.rs), [Palindrome Number](tests/p0009.rs) |
| Moving vs. borrowing a vector | [Running Sum](tests/p1480.rs), [Move Zeroes](tests/p0283.rs) |
| Collections and optional values | [Two Sum](tests/p0001.rs), [Valid Parentheses](tests/p0020.rs) |
| Ownership of heap nodes | [Reverse Linked List](tests/p0206.rs) |
| Shared ownership and interior mutability | [Invert Binary Tree](tests/p0226.rs) |
| Designing a stateful type | [Min Stack](tests/p0155.rs), [Implement Trie](tests/p0208.rs) |

The two worked examples beyond problem 400 are retained for warm-up. To study language syntax alongside the algorithms, follow the [book setup and reading guide](learn/README.md).

## Add another exercise

Run `cargo exercise p0704 "Binary Search" Easy` to create the practice file, shared cases and reference template. Fill in the prompt and signature in `tests/p0704.rs`, add assertions in `tests/cases/p0704.rs`, and run `cargo lc p0704`. Complete `solutions/p0704.rs` before running all reference tests.

## Checks

Run `cargo ci` for [project checks](docs/CHECKS.md), including formatting, Clippy, labs, worked exercises, reference tests and a read-only review of your completed exercises.
