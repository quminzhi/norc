# Learn from compiler errors

Predict what Rust will reject, then compare the compiler's explanation with the repair. These standalone Rust 2021 files sit outside Cargo's normal targets. Your [runnable labs](../labs/README.md) stay unchanged.

```sh
cargo errors                 # Verify every error and repair
cargo errors E0382           # Read the full diagnostic for one example
rustc --explain E0382        # Consult the compiler's longer explanation
```

| Example | Why it fails | What the repair changes | Related lab |
| --- | --- | --- | --- |
| [E0382](e0382_use_after_move.rs) | The string moved to a different binding. | Read it through its new owner. | [Move and copy](../labs/01_move_and_copy.rs) |
| [E0502](e0502_conflicting_borrows.rs) | A later read keeps the element borrowed across a vector mutation. | Finish the read before the push. | [Borrowing](../labs/02_borrowing.rs) |
| [E0499](e0499_multiple_mutable_borrows.rs) | Two mutable indices borrow the same array simultaneously. | Split the array into disjoint slices. | [Mutable references](../labs/03_mutable_references.rs) |
| [E0277](e0277_trait_bound.rs) | The iterator yields borrowed strings, while the result needs owned values. | Consume the source vector to transfer ownership. | [Iterators](../labs/07_iterators.rs) |
| [E0597](e0597_short_lifetime.rs) | The return type unnecessarily borrows the short-lived search key. | Tie the result only to the searched text. | [Lifetimes](../labs/10_lifetimes.rs) |

Each file uses `#[cfg(fixed)]` to select the repaired lines and `#[cfg(not(fixed))]` for the intentional error. [The runner](../../tools/errors.py) checks the exact diagnostic code in rustc's JSON output, then compiles the same file with `--cfg fixed`. It generates only temporary metadata and executes neither variant.

**Experiment.** In E0277, keep `words.iter()` and try inserting `.cloned()` before `.collect()` on the repaired line. Which vector still owns the original strings? Use `cargo errors E0277` to check your change.
