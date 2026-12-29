# Checking the project

Run `cargo ci` at the repository root before sharing your work. The runner stops at the first failing step. Each check can also run independently.

| Command | Scope |
| --- | --- |
| `cargo doctor` | Tool versions and a temporary Rust 2024 compile, link and run check |
| `cargo smoke` | Tests the labs, Cargo examples and two worked exercises without compiling pending attempts |
| `cargo verify` | All reference solutions in one test executable |
| `cargo ci` | All shared checks followed by a read-only test of your locally completed exercises |
| `cargo ci --shared` | Checks used by [GitHub Actions](../.github/workflows/rust.yml). No personal progress or book download required |
| `cargo ci --staged` | Only formatting for staged Rust files |
| `cargo ci --pre-push` | Catalog validation and all reference tests in the current working tree |

The [shared runner](../tools/ci.py) checks the catalog and topic links, Rust formatting, Clippy, [compiler error labs](../learn/compile_fail/README.md), Python tooling and runnable examples. It runs the two worked exercises in practice mode and all solutions in reference mode. A reference pass describes the solutions. The final local step, `python3 tools/progress.py review --check`, retests your completed work without advancing review dates. Use `cargo review` for a study session.

## Toolchain

The [project toolchain](../rust-toolchain.toml) selects Rust 1.95.0, rustfmt, Clippy and the standard library sources for editor navigation. With rustup on your PATH, run the commands below from the project root. The first run may download missing components. CI also checks stable Rust.

```sh
rustup show active-toolchain
cargo smoke
cargo ci --shared
```

The Python scripts need Python 3.9 or newer as `python3` and use the standard library. Git is needed for the staged-file check and its test fixture.

Run `python3 tools/doctor.py` if Cargo cannot build the command launcher. The diagnostic reads the minimum version from Cargo metadata and tests the compiler with a temporary program. Book imports and LLDB are optional. Finding LLDB does not establish permission to launch debug sessions.

## Build cache

Each practice file is a separate Cargo test target. The development profile disables incremental compilation to avoid hundreds of small caches during checks. Cargo still reuses unchanged artifacts. The `cargo verify` alias enables incremental compilation for the combined reference suite so repeated edits to a solution rebuild quickly. Both paths retain debug symbols.

For a single exercise, use `cargo lc p0001` or `cargo sol p0001`. A plain `cargo test` builds all practice targets, including those with ignored tests. Use `cargo smoke` for a quick environment check.

When comparing several references, `cargo verify -- p0001:: p0009::` filters the same test binary by module name. For one exact case use `cargo verify -- --exact p0001::equal_values_need_two_indices`. Check the test count because unmatched filters can succeed with zero tests. The combined binary requires all references to compile.

## Before a commit or push

Run `cargo ci --staged` to check formatting on an isolated copy of the Git index. Partial staging and working files stay untouched. Run `cargo ci --pre-push` to check the catalog and references in the current checkout. Both commands work without Git hooks.
