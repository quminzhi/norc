# From C and C++ to Rust

These 11 stages pair *Rust for C Programmers* with 10 [short labs](learn/labs/README.md), two worked examples and 30 exercises. Start with the [book setup and chapter guide](learn/README.md). The labs and exercises work without the book download.

Run commands from the repository root. For example, in stage 2 you can try this sequence.

```sh
learn/run 6 7                      # Run chapter 6, block 7 after importing the book
cargo run --example 01_move_and_copy
cargo lc p1480                     # Trace the worked example
cargo lc p0066                     # Test your own implementation
cargo sol p0066                    # Compare after your attempt
```

Predict the output before running a lab. For each exercise, read the signature, write your solution and add one edge case. Then open the matching file in `solutions/` and compare the **Rust focus** note with your implementation. Use `cargo done p0066` to record local success and `cargo next` to choose another exercise. Record web acceptance separately as described in the [project guide](README.md).

## 1. Expressions, integers and control flow

Read chapters 5 and 7. Run `learn/run 5 4` and compare the blocks assigned to `y` and `z`. Adding a semicolon after the last expression discards its value, so the second block produces `()`.

- [p2235](tests/p2235.rs) Add Two Integers (worked example) · [p0009](tests/p0009.rs) Palindrome Number · [p0069](tests/p0069.rs) Sqrt(x)

**Checkpoint** — Which intermediate values could overflow even when the answer fits in `i32`?

## 2. Passing values and moving ownership

Read chapters 6 and 8. Run `learn/run 6 7` and [01_move_and_copy](learn/labs/01_move_and_copy.rs). Compare passing an integer with passing a vector by value. In Rust the compiler rejects reading a moved vector until you initialize the binding again.

- [p1480](tests/p1480.rs) Running Sum of 1d Array (worked example) · [p0066](tests/p0066.rs) Plus One · [p0088](tests/p0088.rs) Merge Sorted Array

**Checkpoint** — For each signature, who owns the allocation after the call? Can the caller use the original binding?

## 3. Shared borrows, exclusive borrows and slices

Revisit chapter 6 with `learn/run 6 11`. Try [02_borrowing](learn/labs/02_borrowing.rs), [03_mutable_references](learn/labs/03_mutable_references.rs) and [04_slices](learn/labs/04_slices.rs). Compare the aliasing rules for C++ references and Rust's `&mut T`.

- [p0026](tests/p0026.rs) Remove Duplicates from Sorted Array · [p0027](tests/p0027.rs) Remove Element · [p0283](tests/p0283.rs) Move Zeroes

**Checkpoint** — Keep the judge signature and move the work into a helper taking `&mut [i32]`. Which vector operations become unavailable?

## 4. Strings, characters and byte offsets

Read chapter 18 on strings. Run `learn/run 18 16` and [05_string_and_str](learn/labs/05_string_and_str.rs). A Rust `&str` is a borrowed view with a UTF-8 guarantee. A C++ `std::string_view` can hold arbitrary bytes.

- [p0014](tests/p0014.rs) Longest Common Prefix · [p0125](tests/p0125.rs) Valid Palindrome · [p0344](tests/p0344.rs) Reverse String

**Checkpoint** — Find the alphabet restriction in each prompt. Separately, compare `"café".len()` with `"café".chars().count()` in the lab.

## 5. Collections and lookups

Read chapter 18 on vectors and hash maps. Run `learn/run 18 20`. This example is silent. Add `dbg!(scores.get("Eve"), scores.len());` at the end of `main`, then run it again. Compare the effects of C++ `unordered_map::operator[]` and Rust `HashMap::get` on the map's size.

- [p0001](tests/p0001.rs) Two Sum · [p0217](tests/p0217.rs) Contains Duplicate · [p0242](tests/p0242.rs) Valid Anagram

**Checkpoint** — Can a reference returned by `get` stay in use across an insertion? Change the order of the last read and the insertion to test your prediction.

## 6. Enums, matching and missing values

Read chapters 10, 14 and 15. Run `learn/run 14 7` and [06_option_and_result](learn/labs/06_option_and_result.rs). Compare `std::optional<T>` with matching on `Some` and `None`.

- [p0020](tests/p0020.rs) Valid Parentheses · [p0155](tests/p0155.rs) Min Stack

**Checkpoint** — What happens on an empty stack? Identify the operations where the prompt guarantees an element exists.

## 7. Iterators and closures

Read chapters 12 and 13. Run `learn/run 13 3` and [07_iterators](learn/labs/07_iterators.rs). Compare a C++ range loop over references with Rust iteration by shared borrow, exclusive borrow and value.

- [p0136](tests/p0136.rs) Single Number · [p0268](tests/p0268.rs) Missing Number · [p0350](tests/p0350.rs) Intersection of Two Arrays II

**Checkpoint** — Rewrite one loop with iterator methods. State the item type and whether you can reuse the collection afterwards.

## 8. Owning a linked list

Read chapter 19 on `Box` and `Drop`. Run `learn/run 19 3` and [08_box_and_drop](learn/labs/08_box_and_drop.rs). Compare a nullable `std::unique_ptr<Node>` with `Option<Box<ListNode>>`.

- [p0206](tests/p0206.rs) Reverse Linked List · [p0021](tests/p0021.rs) Merge Two Sorted Lists · [p0083](tests/p0083.rs) Remove Duplicates from Sorted List

**Checkpoint** — Trace three nodes on paper. At each step, mark the owner of every live node. Which assignments can trigger a destructor?

## 9. Shared trees and runtime borrow checks

Read chapter 19 on `Rc` and `RefCell`. Run `learn/run 19 10` and [09_rc_and_refcell](learn/labs/09_rc_and_refcell.rs). Start with C++ `shared_ptr` as a model for ownership, then trace the separate borrow checks performed by `RefCell`.

- [p0104](tests/p0104.rs) Maximum Depth of Binary Tree · [p0226](tests/p0226.rs) Invert Binary Tree · [p0111](tests/p0111.rs) Minimum Depth of Binary Tree

**Checkpoint** — When does each borrow guard go out of scope? What happens to the subtree when the last strong handle is dropped?

## 10. Designing stateful types

Read chapters 9 and 11. Run `learn/run 9 19` and [10_lifetimes](learn/labs/10_lifetimes.rs). Compare C++ `const` methods with `&self` receivers. For any method that returns a reference, identify whose data it borrows.

- [p0232](tests/p0232.rs) Implement Queue using Stacks · [p0225](tests/p0225.rs) Implement Stack using Queues · [p0208](tests/p0208.rs) Implement Trie

**Checkpoint** — Which operations need `&mut self` even though the caller sees a read? Test two consecutive reads and a subsequent write.

## 11. Ownership across operations

Revisit chapter 19 and read chapter 24 on testing. Run `learn/run 24 4`. Think about C++ iterator invalidation when a vector grows. In Rust, check which handles remain valid after each mutation.

- [p0146](tests/p0146.rs) LRU Cache · [p0173](tests/p0173.rs) Binary Search Tree Iterator · [p0148](tests/p0148.rs) Sort List

**Checkpoint** — Write one invariant for each data structure and a test that would catch a violation. Separate the cost of the algorithm from the cost of comparing and dropping its output.

For further practice, choose a new problem in the [full exercise index](tests/README.md) and explain its ownership requirements before coding.
