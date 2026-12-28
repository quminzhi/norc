# Rust debugging in VS Code

Open the folder containing `Cargo.toml` and `.vscode/` with **File → Open Folder** or `code .`. Enable the [recommended extensions](../.vscode/extensions.json), rust-analyzer and CodeLLDB. Run **Tasks: Run Build Task** (⇧⌘B on macOS) to check practice code and Cargo examples.

## First breakpoint

1. Open [examples/playground.rs](../examples/playground.rs#L5). Click the gutter beside `total += i64::from(value);` to set a breakpoint.
2. Open **Run and Debug** (⇧⌘D on macOS). Select **Cargo | Run active lab or example**. Keep the Rust file active and press **F5**.
3. Inspect `values`, `value` and `total` under **Variables**. At the first stop, `value` is 3 and `total` is 0. Press **F10** to execute the addition and watch `total` become 3.
4. Use **F5** to reach the next iteration. The successive totals after each addition are 3, 2, 6 and 8. Disable the breakpoint and continue to see the result in the integrated terminal.

Use **F11** on the call to `sum` to step into it, **Shift+F11** to return and **Shift+F5** to stop. If your keyboard uses the function row for media controls, hold **Fn** or use the debug toolbar.

## Choose a target

VS Code remembers the last [launch configuration](../.vscode/launch.json). The active filename chooses the problem or Cargo example. The configuration chooses which implementation to compile. Switch configurations when changing activities.

| Open a file | Choose in Run and Debug | What runs |
| --- | --- | --- |
| [tests/p1480.rs](../tests/p1480.rs#L10) | LeetCode \| Practice | Your code with the current problem's tests |
| [solutions/p0001.rs](../solutions/p0001.rs#L10) | LeetCode \| Reference | The reference with the same tests |
| Any active `pNNNN.rs` | LeetCode \| One practice test or One reference test | Enter the exact test function name |
| A [lab](../learn/labs/README.md) or `examples/*.rs` | Cargo \| Run active lab or example | The program's `main` |
| The same lab or example | Cargo \| Test active lab or example | Its Rust test harness |
| A runnable `learn/book/…/exNN_*.rs` | Book \| Active Rust example | The [book runner](../learn/README.md#debug-a-book-example) builds the file with Rust 2024 debug symbols |

**Try a single reference test.** Open [Two Sum](../solutions/p0001.rs#L10), set a breakpoint on the map lookup and choose **LeetCode | One reference test**. Enter `equal_values_need_two_indices`. Inspect `i`, `x` and `seen`. The test calls the function several times. A misspelled test name runs zero tests.

For a test in `tests/cases/`, keep the case file active and use **F5** with **One practice test** or **One reference test**. The inline rust-analyzer **Debug** link can omit the Cargo target for files loaded with `include!` and build unrelated exercises. The F5 profiles select the problem by filename.

The [workspace settings](../.vscode/settings.json) keep rust-analyzer in practice mode. A reference file may appear inactive in the editor. Its breakpoints apply when you choose **Reference**. The two targets compile independently and use the same test cases.

## Cargo from the terminal

Use [playground.rs](../examples/playground.rs) for small programs. Cargo also discovers new files such as `examples/ownership.rs` automatically. Run that example with `cargo run --example ownership`.

```sh
cargo check --all-targets --features practice
cargo run --example playground
cargo test --example playground
cargo lc p1480 -- --nocapture --test-threads=1
cargo sol p0001 -- --exact equal_values_need_two_indices --nocapture
```

**Tasks: Run Task** offers the [workspace shortcuts](../.vscode/tasks.json), including the current practice test, the current reference and the full reference suite. The test profiles show `dbg!` and `println!` output and run one test at a time. Use `dbg!(&values)` to inspect a vector without moving it.

## When a breakpoint stays gray

- Save the file, check the selected profile and stop the old session before starting again. Keep the target Rust file in focus when pressing F5.
- Set breakpoints on executable statements. An untouched exercise stops at `todo!()`. The worked examples `p1480` and `p2235` already contain implementations.
- For a Cargo build error, use **Problems** and the integrated terminal. For a debugger startup error, check **Output → LLDB**. The [CodeLLDB manual](https://github.com/vadimcn/codelldb/blob/master/MANUAL.md#cargo-support) describes how Cargo targets are resolved.
- Book fragments, compile-only blocks and examples needing extra dependencies use the [book workflow](../learn/README.md#running-and-keeping-examples). The debugger uses `target/book-debug/work/` as its working directory. Relative files can persist between sessions.
