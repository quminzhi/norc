# Checking the project

Run `cargo ci` at the repository root before sharing your work. The runner stops at the first failing step. Each check can also run independently.

| Command | Scope |
| --- | --- |
| `cargo ci` | All shared checks followed by a read-only test of your locally completed exercises |
| `cargo ci --shared` | Checks used by [GitHub Actions](../.github/workflows/rust.yml). No personal progress or book download required |
| `cargo ci --staged` | Only formatting for staged Rust files |
| `cargo ci --pre-push` | Catalog validation and all reference tests in the current working tree |

The [shared runner](../tools/ci.py) checks the catalog and topic links, Rust formatting, Clippy, [compiler error labs](../learn/compile_fail/README.md), Python tooling and runnable examples. It runs the two worked exercises in practice mode and all solutions in reference mode. A reference pass describes the solutions. The final local step, `python3 tools/progress.py review --check`, retests your completed work without advancing review dates. Use `cargo review` for a study session.

## Toolchain

The minimum Rust version is 1.95.0. The [toolchain file](../rust-toolchain.toml) selects stable with rustfmt, Clippy and Rust sources for editor navigation. The workflow tests both 1.95.0 and stable. The optional command below reproduces the baseline check when that toolchain and its components are installed.

```sh
cargo +1.95.0 ci --shared
```

The Python scripts need Python 3.9 or newer as `python3` and use the standard library. Git is needed for the staged-file check and its test fixture.

## Optional Git hooks

Inspect [.githooks](../.githooks/) first. The hooks stay inactive until you enable them. Check for an existing hook path so you can restore it later.

```sh
git config --show-origin --get core.hooksPath
git config --local core.hooksPath .githooks
```

The [pre-commit hook](../.githooks/pre-commit) checks an isolated copy of the index. It leaves partial staging and your working files untouched. Run rustfmt on a reported file and stage the desired changes again.

The [pre-push hook](../.githooks/pre-push) runs the fast catalog and reference checks on the current checkout. Push from a clean checkout of the intended branch to test the same sources that will be pushed. GitHub Actions runs the complete shared checks on the pushed revision.

If the repository previously had no local hook path, disable the hooks with `git config --local --unset core.hooksPath`. Otherwise restore the earlier local value.
