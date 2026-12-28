# norc

Learn Rust through [language examples](learn/README.md) and [algorithm practice](tests/README.md). The exercise set covers **316 Easy and Medium algorithms** among LeetCode problems 1–400. Each exercise has an English problem summary, a Rust template, tests, and a separate [reference implementation](solutions/) with a short explanation and complexity analysis.

## Try one problem

Use stable Rust and Cargo. The algorithm exercises use only the standard library. Run commands at the project root.

1. Open [Two Sum](tests/p0001.rs). Read the contract and replace `todo!()` with your implementation.
2. Run `cargo lc p0001`. An untouched template intentionally fails with `not yet implemented`.
3. Compare your approach with the [reference](solutions/p0001.rs). Run `cargo sol p0001` to check it against the same tests.

```sh
cargo lc p0001 equal_values_need_two_indices   # One test group
cargo lc p0001 -- --nocapture                 # Show dbg! output
cargo sol p0001                               # Reference implementation
cargo test --features reference               # All references
```

The [Cargo aliases](.cargo/config.toml) select different implementations at compile time. `lc` enables the practice tests. `sol` also enables `reference`, which loads the matching file from `solutions/`. A plain `cargo test` skips exercises marked as pending. An ignored test has not verified your code. To include a completed exercise in the default run, remove its `#[cfg_attr(not(feature = "practice"), ignore = ...)]` lines and keep the `#[test]` attributes.

## Submitting on LeetCode

For problems with a Rust template, copy your imports, helpers, and implementation above `// Local tests only`. Leave out the project-specific `#[cfg(...)]` attributes and the local fixtures. The online judge supplies types such as `ListNode` and `TreeNode`. For design problems, include the data structure as well as its methods.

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

Copy `template.rs` to a new file under `tests/`, for example `cp -n template.rs tests/p0704.rs`. Add a problem description, paste the Rust starter code, and replace the placeholder test with assertions. Cargo discovers the file automatically. Run `cargo lc p0704`.

## Checks

```sh
cargo check --tests
cargo clippy --tests --features practice -- -D warnings
cargo clippy --tests --features reference -- -D warnings
cargo fmt --check
rustfmt --edition 2021 --check solutions/*.rs
```

Reference files are loaded with `include!`, so format them separately. Tests use Rust 2021. The optional [book examples](learn/README.md) use Rust 2024 and a small Python 3 runner.
