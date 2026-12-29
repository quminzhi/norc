# Rust for C and C++ programmers

Read S. Salewski's [Rust for C Programmers](https://rust-for-c-programmers.com/01why.html) alongside small, independent examples. Run commands from the repository root with Python 3 and a Rust compiler supporting Edition 2024.

## Get started

On a fresh checkout, use `python3 learn/import_book.py` to populate `learn/book/` for personal study. You can also pass a saved [print view](https://rust-for-c-programmers.com/print.html) as the last argument. The importer refuses to overwrite an existing collection. Each local chapter has a README linking examples to their original sections.

```sh
learn/run 2 2            # Hello, world!
learn/run 2 8            # Mutate an integer through a reference
learn/run 6 11           # Observe the last use of a shared borrow
learn/run --check 6 13   # Inspect the expected E0502 diagnostic
learn/run 8 2 --help     # Pass --help to the example
learn/run 24 20          # Test an expected panic
```

The two numbers select a chapter and a code block. The index includes commands, C comparisons and output, so the first Rust program in chapter 2 is block 2. Open non-Rust blocks directly in an editor. Put `--check` before the chapter number. Arguments after the block number go to the example or its Rust test harness.

**Try changing one line.** In chapter 6, open `ex11` and uncomment the final print statement. Run `learn/run --check 6 11`. Notice how using the reference again after a mutation extends the borrow. Move the print before the mutation and repeat the check.

## Reading guide

| Chapter | Local folder under `learn/book/` | Focus |
| --- | --- | --- |
| [01. Introduction](https://rust-for-c-programmers.com/01why.html) | `01_why` | Motivation, tradeoffs, and a reading plan |
| [02. Program structure](https://rust-for-c-programmers.com/02basic_structure.html) | `02_basic_structure` | Compare Rust and C entry points and parameter passing |
| [03. Toolchain setup](https://rust-for-c-programmers.com/03install_rust.html) | `03_install_rust` | Check the local installation |
| [04. rustc and Cargo](https://rust-for-c-programmers.com/04rustc_and_cargo.html) | `04_rustc_and_cargo` | Compile a file and build a package |
| [05. Language basics](https://rust-for-c-programmers.com/05common_concepts.html) | `05_common_concepts` | Expressions, numeric types, and shadowing |
| [06. Ownership and memory](https://rust-for-c-programmers.com/06ownership.html) | `06_ownership` | Moves, copies, borrows, and slices |
| [07. Control flow](https://rust-for-c-programmers.com/07controlflow.html) | `07_controlflow` | Branch types and values returned by loops |
| [08. Functions and methods](https://rust-for-c-programmers.com/08functions.html) | `08_functions` | Compare T, &T, and &mut T |
| [09. Structs](https://rust-for-c-programmers.com/09structs.html) | `09_structs` | Construction, fields, and method receivers |
| [10. Enums and matching](https://rust-for-c-programmers.com/10enums.html) | `10_enums` | Data-carrying variants and exhaustive cases |
| [11. Traits, generics, and lifetimes](https://rust-for-c-programmers.com/11traits_and_generics.html) | `11_traits_and_generics` | Bounds, borrowed results, and dynamic dispatch |
| [12. Closures](https://rust-for-c-programmers.com/12closures.html) | `12_closures` | Capture by reference or by value |
| [13. Iterators](https://rust-for-c-programmers.com/13iterators.html) | `13_iterators` | Compare iter, iter_mut, and into_iter |
| [14. Option](https://rust-for-c-programmers.com/14optiontypes.html) | `14_optiontypes` | Missing values and pattern matching |
| [15. Result](https://rust-for-c-programmers.com/15error_handling.html) | `15_error_handling` | Error propagation, the ? operator, and panics |
| [16. Conversions](https://rust-for-c-programmers.com/16type_conversions.html) | `16_type_conversions` | Numeric casts and fallible conversions |
| [17. Code organization](https://rust-for-c-programmers.com/17code_organization.html) | `17_code_organization` | Modules, paths, and crates |
| [18. Collections](https://rust-for-c-programmers.com/18collections.html) | `18_collections` | Vectors, UTF-8 strings, and hash maps |
| [19. Smart pointers](https://rust-for-c-programmers.com/19smart_pointers.html) | `19_smart_pointers` | Ownership, reference counting, and interior mutability |
| [20. Object-oriented programming](https://rust-for-c-programmers.com/20OOP.html) | `20_oop` | Composition and trait interfaces |
| [21. Advanced patterns](https://rust-for-c-programmers.com/21patterns.html) | `21_patterns` | Destructuring, guards, and binding modes |
| [22. Concurrency](https://rust-for-c-programmers.com/22threads.html) | `22_threads` | Threads, channels, and synchronization |
| [23. Cargo workflows](https://rust-for-c-programmers.com/23cargo.html) | `23_cargo` | Dependencies, workspaces, and build settings |
| [24. Testing](https://rust-for-c-programmers.com/24testing.html) | `24_testing` | Test organization, assertions, and intentional failures |
| [25. Unsafe Rust](https://rust-for-c-programmers.com/25unsafe_rust.html) | `25_unsafe_rust` | Raw pointers, FFI, and safety conditions |
| [26. Macros](https://rust-for-c-programmers.com/26macros.html) | `26_macros` | Declarative and procedural macros |

## Practice connections

- After chapters 6 and 8, compare [Running Sum](../tests/p1480.rs) with [Move Zeroes](../tests/p0283.rs). Which caller still owns its vector?
- After chapters 13, 14 and 18, try [Two Sum](../tests/p0001.rs). What does `HashMap::get` borrow?
- After chapter 19, try [Reverse Linked List](../tests/p0206.rs). Track the owner of the unprocessed tail after each step.

## Debug a book example

Open a runnable Rust file under `learn/book/` in VS Code. Set a breakpoint, select **Book | Active Rust example** in **Run and Debug**, and press **F5**. The build task runs `learn/run --debug-build FILE`. It clears the previous executable and compiles the active example with debug symbols. If the task fails, resolve the reported error before restarting. The debugger runs in `target/book-debug/work/`, where files persist across sessions. See the [debugging guide](../docs/DEBUGGING.md) for labs and LeetCode.

## Running and keeping examples

The numbered command `learn/run CHAPTER EXAMPLE` uses a fresh temporary working directory for each invocation. Relative files disappear when the run finishes. Tests use the Rust test harness. Blocks marked `no_run` or containing `unsafe` receive a compilation check only. Review code before running it. A temporary directory is not a security sandbox.

Some fragments need a larger project, external crates or nightly Rust. The importer preserves hidden setup lines and deliberate errors. It checks the source layout against the indexed edition of 600 blocks, including 487 Rust examples. A changed edition may require updating the index and special-case notes.

The source is © 2025 S. Salewski. The [author's repository](https://github.com/StefanSalewski/Rust_for_C-Programmers#readme) reserves all rights. The imported material stays local and is excluded from Git. Keep your original notes outside `learn/book/` if you want to track them.
