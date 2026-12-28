# Rust labs for C and C++ programmers

Each lab is a standalone Rust 2021 program with one test. You can run all ten offline without importing the [book](../README.md). From the repository root, pick an example by filename without the `.rs` suffix.

```sh
cargo run --example 02_borrowing
cargo test --example 02_borrowing
cargo test --examples
```

Predict the output and run the program. Try [the compiler error labs](../compile_fail/README.md) with `cargo errors` to see the failing and repaired variants without editing a Cargo target. Some edits deliberately trigger a compiler error or panic. Undo the edit and run the test before moving on.

| Lab | C++ starting point | Question to answer |
| --- | --- | --- |
| [01 Move and copy](01_move_and_copy.rs) | Value assignment | Which name owns the original string buffer? |
| [02 Borrowing](02_borrowing.rs) | `const T&` | When can the vector grow again? |
| [03 Mutable references](03_mutable_references.rs) | Aliasing through `T&` | How does `split_at_mut` establish disjoint access? |
| [04 Slices](04_slices.rs) | `std::span` | What happens when the selected range is empty? |
| [05 String and str](05_string_and_str.rs) | `std::string_view` | Where can a UTF-8 slice end? |
| [06 Option and Result](06_option_and_result.rs) | `std::optional`, `std::expected` | How do you keep a missing value distinct from a parse error? |
| [07 Iterators](07_iterators.rs) | Range-based loops | Which iterator yields owned strings? |
| [08 Box and Drop](08_box_and_drop.rs) | `std::unique_ptr`, RAII | When does a released node still own its tail? |
| [09 Rc and RefCell](09_rc_and_refcell.rs) | `std::shared_ptr` | Who checks for a conflicting write? |
| [10 Lifetimes](10_lifetimes.rs) | Returning a view | Which input must stay alive while you use the result? |

<details>
<summary>Check your predictions after editing</summary>

- **01–03**. Reading the moved string gives E0382. Using the vector readers after the push gives E0502. Borrowing one element mutably twice gives E0499.
- **04–05**. The empty window has no spread. A decomposed accent adds a Unicode scalar value even when the displayed word looks identical.
- **06–07**. The alternative parser uses `transpose` to turn `Option<Result<_, _>>` into `Result<Option<_>, _>`. Collecting borrowed strings into a vector of owned strings gives E0277.
- **08–09**. Dropping the entire list leaves each nonterminal node holding its successor when its destructor starts. Keeping the read guard across the write makes `borrow_mut` panic. The fallible variant `try_borrow_mut` returns an error.
- **10**. Requiring both borrows to last through the result's use gives E0597 because the key dies before the print.

Use `rustc --explain E0502` to inspect a diagnostic in more detail.
</details>
