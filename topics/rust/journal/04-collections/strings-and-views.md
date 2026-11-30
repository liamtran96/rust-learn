---
title: Collections Journal - Strings And Borrowed Views
tags: [rust, journal, collections, strings]
---

# Strings And Borrowed Views

Return to [[../../journal|Journal index]].

## Entries

### 2026-10-22 - Owned string and borrowed view warm-up
**Working on:** `code/03-types-and-traits/string-views/` - introductory collections warm-up, not a numbered Chapter 4 exercise.
**What clicked:** Liam correctly predicted that using a moved `String` fails, then changed a move into `let b: &str = &a;` and printed both variables. The idiom is shared borrowing with conversion from `&String` to a string slice, `&str`.
**What didn't:** `String` was initially described as a `Copy` type. The first code submission still moved `a`; the next borrowed correctly but did not print `b`. Ownership terminology was corrected with guidance; independent explanation of the final owner/view relationship remains to be recalled.
**Questions asked this session:**
- **Q:** "what's next"
  - **Prompt context:** Resume the recorded first move after the Chapter 3 signature retrieval session.
  - **Prompt code:** -
  - **Liam's answer:** -
  - **Technical answer:** Resume the existing `string-views` scaffold and create, borrow, and print owned text. Official progress remains Phase 3 / Week 5, 21 numbered exercises and 5 shipped projects.
  - **Plain-English analogy / example:** A small ownership refresher before the collections exercises; no new crate is needed.
  - **See also:** `WORKFLOW.md`; `code/03-types-and-traits/string-views/BRIEF.md`
- **Q:** What is the difference between `String` and `&str`? (retrieval prompt)
  - **Prompt context:** Recall which type owns text before implementing an owner and borrowed view.
  - **Prompt code:** -
  - **Liam's answer:** "the difference between String and &str is that: String is a copy type and &str is borrowed"
  - **Technical answer:** `String` owns a text buffer and does not implement `Copy`, the trait permitting implicit duplication during assignment. A shared string slice, `&str`, borrows existing text without owning its buffer; copying that reference does not copy the text.
  - **Plain-English analogy / example:** `String` owns the book; `&str` is a view into its pages.
  - **See also:** `topics/rust/04-collections/strings.md`; `topics/rust/02-ownership/ownership.md`
- **Q:** Will the move example compile, and who owns the text afterward? (retrieval prompt)
  - **Prompt context:** Predict whether the original binding remains usable after assignment to another variable.
  - **Prompt code:**
    ```rust
    let a = String::from("hello");
    let b = a;
    println!("{a}");
    ```
  - **Liam's answer:** "no becasue a was gone"
  - **Technical answer:** The prediction is correct: assignment transfers ownership to `b`, so using `a` afterward fails. The text has not disappeared or been freed; `b` now owns it.
  - **Plain-English analogy / example:** Handing someone a book changes its owner without destroying the book.
  - **See also:** `topics/rust/02-ownership/ownership.md`
- **Q:** "done please check"
  - **Prompt context:** Review the first submitted owner/view implementation.
  - **Prompt code:**
    ```rust
    fn main() {
        let a = String::from("hello");
        let b = a;
        println!("Hello, world!{}",{a});
    }
    ```
  - **Liam's answer:** Submitted the code above.
  - **Technical answer:** `cargo check` produced E0382, meaning a value was used after its ownership moved, and warned that `b` was unused. This task requires a shared borrow using `&`, rather than cloning the text as the compiler's general suggestion proposed.
  - **Plain-English analogy / example:** Let a reader view your book while you retain ownership; do not hand it over or photocopy it.
  - **See also:** `topics/rust/02-ownership/borrowing.md`
- **Q:** "dotn" and subsequent "done" review requests
  - **Prompt context:** Verify the revised borrow and finish printing both bindings.
  - **Prompt code:**
    ```rust
    let a = String::from("hello");
    let b : &str = &a;
    println!("Hello, world!{}",{a});
    ```
  - **Liam's answer:** Initially submitted the code above; later added a second print using `b` and explicitly borrowed `a` in the first print.
  - **Technical answer:** The borrow compiled; the initial warning remained because `b` was unused. Printing both values removed it. The explicit `&a` inside the final print is valid; optional cleanup is to use named formatting such as `println!("{a}")` without extra argument blocks.
  - **Plain-English analogy / example:** Print the owner's text once and the reader's view once; both display the same text buffer.
  - **See also:** `topics/rust/04-collections/strings.md`
**Verification:** `cargo fmt` applied by Codex. Final fmt/check/test/strict Clippy/run passed; the test harness contains 0 tests. Runtime printed `Hello, world!hello` on each of two lines. No solution logic was written by Codex.
**Official sources:** [Ownership and moves](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html), [String slices](https://doc.rust-lang.org/book/ch04-03-slices.html), [Shared references and Copy](https://doc.rust-lang.org/std/marker/trait.Copy.html), [println!](https://doc.rust-lang.org/std/macro.println.html).
**Question to answer later:** Independently explain why `a` still owns the text after `let b: &str = &a;`.
**Next:** Begin Chapter 4 exercise 1, median and mode; first recall the owner/view distinction, then clarify the median and mode requirements before scaffolding.

### 2026-11-30 — Pig Latin: tail expressions, `char` vs `&str`, and UTF-8-safe slicing
**Working on:** Ch 4 exercise 4, Pig Latin - `code/04-collections/pig-latin/`
**What clicked:** `len_utf8()` belongs to one `char`, and the slice `[size..]` belongs to a `&str`. A `match` or `if` gives a value only when each arm ends with that value and no `;`. `c.to_ascii_lowercase()` answers the vowel question and keeps the capital letter in the output. `split_whitespace()` + `Vec<String>` + `push` + `join(" ")` changes a one-word function into a sentence tool.
**What didn't:** Which of the three names (`sentence: &str`, `first: Option<char>`, `c: char`) to use on each line; it took three attempts. The difference between `println!` (show) and a tail expression (hand back); a full list of hints did not work, one small step per message did.
**Questions asked this session:**
- **Q:** "what is panic in rust"
  - **Technical answer:** A panic is an emergency stop while the program runs. Rust prints the file, line, and cause, drops the values that are alive (this is named unwinding), and the program exits with an error code. A panic is for a bug that must never occur in correct code. `Option` (a value or nothing) and `Result` (a value or an error) are for conditions that can occur in normal use, such as empty input. `unwrap()` and `expect()` cause a panic on `None` or `Err`, so the house rule keeps them out of real code.
  - **Plain-English analogy / example:** The red emergency button on a factory machine: the line stops and a lamp shows where the jam is.
    ```rust
    let numbers: Vec<i32> = vec![10, 20, 30];
    println!("start");
    let x = numbers[7]; // panic: index out of bounds, len is 3
    println!("end: {x}"); // never runs
    ```
  - **See also:** `topics/rust/05-error-handling/result-option.md`, `topics/rust/pitfalls.md`
- **Q:** "i dont understand that" (after the explanation of how a `match` hands back a `String`)
  - **Technical answer:** A block hands back the value of its last expression when that expression has no `;`. This is named the tail expression. `println!` shows a value on the screen and gives `()` (the unit type, which means "nothing"), so a branch that ends with `println!` hands back nothing. Each branch of an `if`/`else` and each arm of a `match` must give the same type, and the `match` must be the last thing in the function for its value to go to the caller.
  - **Plain-English analogy / example:** `println!` is a photo of the dish. The tail expression is the dish on the table.
    ```rust
    fn make_greeting() -> String {
        let text = format!("hello");
        println!("{text}"); // a step: show only
        text                // no `;`: handed back to the caller
    }
    ```
  - **See also:** `topics/rust/01-fundamentals/functions.md`, `topics/rust/pitfalls.md`
- **Q:** "the result is apple-fay it werid why is that?" (input `"first apple"`, full output `irst apple-fay`)
  - **Technical answer:** A space is a character like any other, so the function saw one text of 11 characters. It took the first `char` (`'f'`), sliced from byte 1 to the end (`"irst apple"`), and added `-fay` at the end of the full text. The function was correct for one word. The code that cuts a sentence into words was not there yet: `split_whitespace()` gives each word as a `&str` view (a borrowed part of the initial text), and `join(" ")` puts the results together.
  - **Plain-English analogy / example:** A stamp machine handles one sheet. Give it a book and it puts one stamp on the cover.
    ```rust
    let line = "red green";
    let mut tray: Vec<String> = Vec::new();
    for part in line.split_whitespace() {
        tray.push(part.to_uppercase());
    }
    println!("{}", tray.join(" ")); // RED GREEN
    ```
  - **See also:** `topics/rust/04-collections/strings.md`, `topics/rust/04-collections/strings-are-bytes.md`
**Verification:** Debug prints removed and `cargo fmt` applied by the agent per the repository cleanup rule. `cargo fmt --check`, `cargo check`, `cargo test` (0 tests), and `cargo clippy -- -D warnings` passed. `cargo run` printed `"irst-fay apple-hay"`. Liam also ran `"first"`, `"apple"`, `"Apple"`, `""` and `"Ñandú"`; he reported an empty result for `""` and no panic for `"Ñandú"`.
**Official sources:** [Unrecoverable errors with `panic!`](https://doc.rust-lang.org/book/ch09-01-unrecoverable-errors-with-panic.html), [Rust Book ch. 8 summary (Pig Latin exercise)](https://doc.rust-lang.org/book/ch08-03-hash-maps.html#summary), [`char::len_utf8`](https://doc.rust-lang.org/std/primitive.char.html#method.len_utf8), [`char::to_ascii_lowercase`](https://doc.rust-lang.org/std/primitive.char.html#method.to_ascii_lowercase).
**Question to answer later:** Why must a `match` in the middle of a function give `()`? Is the letter `y` a vowel or a consonant for this exercise? Optional refactor: move the loop from `main` into `fn pig_latin_sentence(sentence: &str) -> String` and rename the one-word parameter to `word`.
**Next:** Ch 4 exercise 5, Employees by department (`HashMap<String, Vec<String>>`).
