---
title: Daily Progress Tracker
tags: [rust, progress, log]
---

# Daily Progress Tracker

> One line per day. Don't skip days. Even "0 min — life happened" counts — it keeps the streak honest.
> Pair this with [[journal]] (deeper reflection) and [[study-plan]] (the calendar).

## How to use

1. At the start of each session, copy the **template** below into the next slot under "Daily log".
2. Fill it in as you go (1–2 min total per day).
3. On Sunday, fill in the **Weekly review** for the week you just finished.
4. Update the **Summary** stats table at the top.

## Summary

| Metric | Value |
|---|---|
| Streak (current) | 1 day |
| Streak (best) | 4 days |
| Total minutes | ~75 formally tracked + sessions with duration not recorded |
| Total sessions | 45 (formally tracked) |
| Exercises completed | 25 total (7 / 7 Ch 1 + 6 Ch 2 exercises + 8 / 8 Ch 3 exercises + 4 / 7 Ch 4 exercises) |
| Projects shipped | 5 (fizzbuzz, temp-converter, guessing-game, hand-written split/dedup, enum-driven state machine) |
| Current phase | Phase 3 — Types & data |
| Current week | Week 5 |
| Last session | 2026-11-30 - Pig Latin completed |
| Days since last session | 0 |

## Template

```
### YYYY-MM-DD — Topic
- Duration: 0 min
- Phase / chapter: Phase X · ChY · section
- What I did: ...
- Exercises: #N done · #M attempted
- Code: <project name> — created / updated / shipped
- Mood: 1–5 (1 = bounced off, 5 = flow)
- Tomorrow's first move: ...
```

Keep it terse. The journal is for prose; this is for facts.

## Daily log

### 2026-04-19 — FizzBuzz
- Duration: ~60 min (estimated)
- Phase / chapter: Phase 1 · Ch 1 · control flow + macros
- What I did: First hands-on Rust program. Wrote FizzBuzz with `if`/`else`, then refactored to `match (i % 3, i % 5)`.
- Exercises: Ch 1 #1 done (two of three required ways — `if` and `match`; iterator `map` version still owed)
- Code: `code/01-fundamentals/fizzbuzz` — shipped
- Mood: 5 — clean compile first try, only `cargo fmt` nits
- Tomorrow's first move: Temperature converter (Ch 1 #2)

### 2026-04-2X — Temperature converter
> Backfill this entry — code exists in `code/01-fundamentals/temp-converter` but no log was kept.
- Duration: — (estimate when you fill this in)
- Phase / chapter: Phase 1 · Ch 1 · stdin, String, parse, match
- What I did: CLI that prompts for unit (C/F) and a temperature, parses, converts both directions with separate functions `c_to_f` / `f_to_c`.
- Exercises: Ch 1 #2 done (working, but the spec asks for a single CLI arg like `25C` — current version uses two stdin prompts; refactor later)
- Code: `code/01-fundamentals/temp-converter` — shipped (commented-out original draft still in `main.rs` — clean it up)
- Mood: —
- Tomorrow's first move: Drill exercises 4–7

### 2026-04-28 — Workflow setup + code review
- Duration: ~60 min (workflow scaffolding) — the recurring 20:00 calendar block formally starts tomorrow
- Phase / chapter: Phase 1 · Ch 1 · meta (no new Rust concept learned today)
- What I did:
  - Set up the daily tracking workflow: `dashboard.html` (visual), `progress.md` (this file), `lessons/` folder + template + index, recurring Google Calendar block (Mon-Sat 20:00-21:00 Asia/Ho_Chi_Minh through 2026-09-15).
  - Re-read previously written code: FizzBuzz (match version with `(i % 3, i % 5)` tuple pattern) and the temperature converter (stdin-based, both directions). Code is solid — temp converter has commented-out scaffolding to clean up and the spec-asked CLI-arg variant is still owed.
  - Backfilled the FizzBuzz lesson summary at `lessons/2026-04-19-control-flow-and-match.md`.
- Exercises: 0 new today (Ch 1 still at 2 of 7)
- Code: none new — only re-read existing crates
- Mood: 4 — feels good to have the rails laid; minor itch that no new code was written
- Tomorrow's first move: Ch 1 exercise #4 (predict shadowing output) at 20:00 sharp

<!-- Add new entries below this line, newest at the bottom -->

### 2026-05-03 — Guessing game
- Duration: ~60 min (one session)
- Phase / chapter: Phase 1 · Ch 1 · `loop` + `match` on `Result` + first external crate
- What I did: Built guessing game end-to-end. Hit and fixed the "single-read, looped parse → infinite Too small!" bug. Wired up `rand` 0.10 (`use rand::RngExt; rand::rng().random_range(1..=100)`) after walking through why `thread_rng`/`gen_range` no longer exist. Heavy Q&A on `Result`, `Ok`/`Err` as enum variants, `match` as a keyword expression, and trait-method-in-scope rules.
- Exercises: Ch 1 #3 done (3 / 7)
- Code: `code/01-fundamentals/guessing-game` — shipped, clippy clean
- Mood: 4 — long detour through the type system but a lot landed
- Tomorrow's first move: Ch 1 exercise #4 (predict shadowing output) — paper exercise, no crate

### 2026-08-10 - Shadowing and integer types review
- Duration: ~15 min
- Phase / chapter: Phase 1 / Ch 1 / variables and data types
- What I did: Re-predicted the shadowing examples correctly, explained block-scoped shadowing, distinguished shadowing from assignment, and explained why `i32 + i64` requires an explicit conversion.
- Exercises: Ch 1 #4 and #5 reviewed successfully (Ch 1 remains 7 / 7 complete)
- Code: none - paper exercises
- Mood: -
- Tomorrow's first move: Ch 1 exercise #6 - rewrite `sign` using an `if` expression without `return`

### 2026-08-12 — `if` expressions and implicit returns
- Duration: not recorded
- Phase / chapter: Phase 1 · Ch 1 · functions and control flow
- What I did: Scaffolded and completed `sign` without `return`; corrected a discarded branch, connected the conditional chain, and used tail expressions.
- Exercises: Ch 1 #6 completed and verified (Ch 1 remains 7 / 7 complete)
- Code: `code/01-fundamentals/sign-expression` — completed; fmt, check, test, and Clippy clean
- Mood: —
- Tomorrow's first move: Finish the iterator-`map` version of FizzBuzz

### 2026-08-12 — String performance and heap follow-up
- Duration: not recorded
- Phase / chapter: Phase 1 · Ch 1 · strings, memory, and measurement
- What I did: Compared `&'static str` with owned `String` using a manual release benchmark and Criterion; explored `black_box`, `Instant`, `Duration`, median, allocations, drops, and heap reuse with an interactive visual.
- Exercises: Ch 1 #6 follow-up; no new exercise completed
- Code: `code/01-fundamentals/sign-expression` — added manual benchmark, Criterion benchmark, and heap visualization
- Mood: —
- Tomorrow's first move: Finish the iterator-`map` version of FizzBuzz

### 2026-08-14 — Iterator `map` FizzBuzz follow-up
- Duration: not recorded
- Phase / chapter: Phase 1 / Ch 1 / iterators and expressions
- What I did: Completed the third FizzBuzz variant with `(1..=100).map(...)`; learned closure syntax, lazy transformation, `String` output, unit `()`, and the tail-expression semicolon rule.
- Exercises: Ch 1 FizzBuzz follow-up completed (official total remains 7 / 7)
- Code: `code/01-fundamentals/fizzbuzz` — iterator variant completed; fmt, check, test, and Clippy clean
- Mood: —
- Tomorrow's first move: Refactor the temperature converter to accept one CLI argument such as `25C`

### 2026-08-17 — Temperature converter CLI argument follow-up
- Duration: not recorded
- Phase / chapter: Phase 1 / Ch 1 / command-line arguments, parsing, and formatting
- What I did: Refactored the converter from two stdin prompts to one argument such as `25C`; inspected `Vec<String>` arguments, validated missing/empty input, split the numeric and unit parts, parsed `f64` with `Result`, dispatched with `match`, and formatted conversions to two decimal places.
- Exercises: Ch 1 temperature-converter follow-up; official total remains 7 / 7
- Code: `code/01-fundamentals/temp-converter` — CLI behavior works; temporary debug output, stale comments, formatting, and final verification remain
- Mood: —
- Tomorrow's first move: Remove debug/stale comments, run `cargo fmt`, then run fmt/check/test/Clippy before beginning Phase 2 ownership

### 2026-08-17 — Temperature converter verification and Phase 1 closeout
- Duration: not recorded
- Phase / chapter: Phase 1 / Ch 1 / verification and closeout
- What I did: Left the existing comments in place, formatted the crate, and verified it with `cargo fmt --check`, `cargo check`, `cargo test`, and `cargo clippy -- -D warnings`.
- Exercises: no new exercise; official Ch 1 total remains 7 / 7
- Code: `code/01-fundamentals/temp-converter` — verified; Phase 1 complete
- Mood: —
- Tomorrow's first move: Begin Phase 2 Week 2 by reading `topics/rust/02-ownership/ownership.md`

### 2026-08-17 — Ownership moves and shared borrowing
- Duration: not recorded
- Phase / chapter: Phase 2 / Ch 2 / ownership and borrowing
- What I did: Completed predict-and-fix snippets A and B; learned `String` moves, shared references with `&`, overlapping-borrow restrictions, `Vec` reallocation, and non-lexical lifetimes.
- Exercises: Ch 2 predict-and-fix A–B reviewed; official Ch 1 total remains 7 / 7
- Code: none — paper exercises
- Mood: —
- Tomorrow's first move: Read `topics/rust/02-ownership/slices.md`, then attempt Ch 2 predict-and-fix snippet D

### 2026-08-21 — Retrieval homework review
- Duration: not recorded
- Phase / chapter: Phase 2 / Ch 1 retrieval review
- What I did: Completed and reviewed all six questions in `topics/rust/homework/2026-08-18-retrieval-mixed.md`; practiced block values and unit, shadowing and assignment, loop values and binding scope, conditional return types, string-literal storage, and safe CLI parsing.
- Exercises: Retrieval homework 6 / 6 reviewed; official Ch 1 total remains 7 / 7
- Code: `code/01-fundamentals/homework-practice/` — saved Questions 4–6; Question 6 passed formatting, compilation, and runtime checks for missing, valid, text, and negative inputs
- Mood: —
- Tomorrow's first move: Resume Phase 2 by reading `topics/rust/02-ownership/slices.md`, then attempt Ch 2 predict-and-fix snippet D

### 2026-08-24 — String slices and borrowed return values
- Duration: not recorded
- Phase / chapter: Phase 2 / Ch 2 / slices and borrowing
- What I did: Completed predict-and-fix snippet D; confirmed that `first_word` returns a borrowed slice, improved its parameter from `&String` to `&str`, and reasoned about why the result cannot outlive its source `String`.
- Exercises: Ch 2 predict-and-fix D reviewed; official Ch 1 total remains 7 / 7
- Code: none — paper exercise
- Mood: —
- Tomorrow's first move: Ownership drills d01–d03 in `code/02-ownership/drills-ownership/` (`cargo test --test d01_move`); `strip_margin` comes after the drills

### 2026-08-25 - Ownership drills d01-d04: moves and borrow lifetimes
- Duration: not recorded
- Phase / chapter: Phase 2 / Ch 2 / ownership and borrowing
- What I did: Completed d01-d04; distinguished moves, `Copy`, shared and mutable borrowing, `Vec` reallocation risk, and how a borrow can end after a reference's last use before its surrounding scope ends.
- Exercises: ownership drills d01-d04 completed; official Ch 1 total remains 7 / 7
- Code: `code/02-ownership/drills-ownership/tests/` - individual d01-d04 test targets passed
- Mood: -
- Tomorrow's first move: Ownership drill d05 (`cargo test --test d05_for_consumes`)

### 2026-08-26 - Ownership drills d05-d09: borrowed iteration and slices
- Duration: not recorded
- Phase / chapter: Phase 2 / Ch 2 / ownership and borrowing
- What I did: Completed d05-d09; practiced borrowed iteration, deref coercion, owned returns, explicit lifetime relationships, and returning a word as a borrowed `&str` slice without allocation.
- Exercises: ownership drills d05-d09 completed; official Ch 1 total remains 7 / 7
- Code: `code/02-ownership/drills-ownership/tests/d05_for_consumes.rs` through `d09_slice_window.rs` - isolated tests passed
- Mood: -
- Tomorrow's first move: Ownership drill d10 (`cargo test --test d10_mut_through_ref`)

### 2026-08-27 - Ownership drills d10-d11: mutable slices and tail expressions
- Duration: not recorded
- Phase / chapter: Phase 2 / Ch 2 / ownership and borrowing
- What I did: Completed d10-d11; mutated elements through `&mut [i32]` and confirmed that a semicolon discards a tail expression's value, causing the enclosing block to evaluate to `()`.
- Exercises: ownership drills d10-d11 completed; official Ch 1 total remains 7 / 7
- Code: `code/02-ownership/drills-ownership/tests/d10_mut_through_ref.rs` and `d11_scoped_return.rs` - isolated tests passed
- Mood: -
- Tomorrow's first move: Ownership drill d12 (`cargo test --test d12_scanner_peek`)

### 2026-08-27 - d12 borrowing-struct visual preview
- Duration: not recorded
- Phase / chapter: Phase 2 / Ch 2 / borrowing structs and lifetimes
- What I did: Previewed the unfamiliar `struct`, `impl`, lifetime, `&self`, and `&mut self` syntax using a bookmark-style SVG diagram; confirmed that no tldraw connector is installed in this Codex session.
- Exercises: ownership drill d12 previewed and deferred to Week 3
- Code: `topics/rust/02-ownership/visuals/d12-scanner-borrowing.svg` - created and XML-validated
- Mood: -
- Tomorrow's first move: Begin the Week 2 `strip_margin` exercise from `topics/rust/exercises/ch02-ownership.md`

### 2026-08-27 - `strip_margin`
- Duration: not recorded
- Phase / chapter: Phase 2 / Ch 2 / string slices and iterators
- What I did: Implemented `strip_margin` by iterating over lines, finding the prefix, returning the suffix as a borrowed slice, collecting the slices, and joining them into an owned `String`; reviewed the iterator and `Option` pipeline.
- Exercises: Ch 2 `strip_margin` completed (8 total exercises officially recorded)
- Code: `code/02-ownership/strip-margin` - formatted; check, test, and strict Clippy clean; no unit tests are defined yet
- Mood: -
- Tomorrow's first move: Scaffold and begin the Week 2 `split_at_mut` exercise

### 2026-08-27 - `split_at_mut`
- Duration: not recorded
- Phase / chapter: Phase 2 / Ch 2 / mutable slices, generics, and exclusive borrowing
- What I did: Implemented the generic `split_at_mut` wrapper, observed why two separately indexed mutable borrows are rejected, used the standard slice method that guarantees disjoint outputs, mutated through both returned slices, and checked split positions `0`, `len`, and beyond `len`.
- Exercises: Ch 2 `split_at_mut` completed (9 total exercises officially recorded)
- Code: `code/02-ownership/split-at-mut` - formatted; check, zero-test harness, strict Clippy, and runtime behavior verified
- Mood: -
- Tomorrow's first move: Resume ownership drill d12 in `code/02-ownership/drills-ownership/` by filling `PREDICT:` before running `cargo test --test d12_scanner_peek`

### 2026-08-28 - Ownership drill d12: borrowing struct scanner
- Duration: not recorded
- Phase / chapter: Phase 2 / Ch 2 / borrowing structs and lifetimes
- What I did: Implemented `Scanner<'a>::peek` and `advance`; decoded unfamiliar `struct`, `impl`, `Self`, method-receiver, lifetime, slicing, and `Option<char>` syntax; connected the scanner cursor pattern to parsers used in real applications.
- Exercises: ownership drill d12 completed; official exercise total remains 9
- Code: `code/02-ownership/drills-ownership/tests/d12_scanner_peek.rs` - formatting, isolated target, and full crate tests passed; strict Clippy is blocked by the earlier d07 `let_and_return` warning
- Mood: -
- Tomorrow's first move: Read `topics/rust/02-ownership/lifetimes.md`, then explain how `Scanner<'a>` prevents a borrowed scanner from outliving its source text


### 2026-09-03 - Ownership retrieval homework started
- Duration: not recorded
- Phase / chapter: Phase 2 / Ch 2 / ownership retrieval review
- What I did: Started Question 1 of topics/rust/homework/2026-08-28-retrieval-02-ownership.md; reviewed the differences between moving, copying, borrowing, and cloning, including who owns a String after each operation.
- Exercises: homework Question 1 attempted but not completed; official exercise total remains 9
- Code: none - retrieval review
- Mood: -
- Tomorrow's first move: Resume homework Question 1 by explaining why using .clone() only to silence the borrow checker can hide the intended ownership decision

### 2026-09-04 - Ownership retrieval homework completed
- Duration: not recorded
- Phase / chapter: Phase 2 / Ch 2 / ownership, borrowing, slices, and lifetimes
- What I did: Completed and reviewed all six questions in topics/rust/homework/2026-08-28-retrieval-02-ownership.md; added canonical reference answers after each complete question.
- Exercises: retrieval homework 6 / 6 reviewed; official exercise total remains 9
- Code: none - retrieval review; a temporary strip-margin experiment remains outside this closeout
- Mood: -
- Tomorrow's first move: Read topics/rust/02-ownership/lifetimes.md, then begin the full Scanner exercise from topics/rust/exercises/ch02-ownership.md

### 2026-09-07 - Borrowed Scanner implementation and tests
- Duration: not recorded
- Phase / chapter: Phase 2 / Ch 2 / borrowing structs, methods, Option, and tests
- What I did: Built the borrowed Scanner with guided syntax explanations; implemented peek and advance; wrote three tests; reviewed scope, method calls, match branch values, character versus string types, and UTF-8 byte positions. Codex removed the final redundant binding and formatted the crate at my request.
- Exercises: Ch 2 exercise 3 (borrowed Scanner) completed; official total is 10. Owned Scanner exercise 4 remains unstarted.
- Code: `code/02-ownership/scanner/` - fmt/check/three tests/strict Clippy passed; runtime printed Some('r'), Some('r'), Some('u'). Tests cover ASCII peeking, advancing, and end-of-text; Unicode behavior was explained but not tested.
- Mood: -
- Tomorrow's first move: After a short recall of method receivers and UTF-8 byte positions, begin Ch 2 exercise 4: refactor Scanner to own String in the existing crate.
- Tracker note: Streak restarts at 1 recorded session day after the unrecorded Saturday 2026-09-05; duration was not measured. No new chapter or shipping milestone completed.

### 2026-09-08 - Owned Scanner and allocation versus ownership
- Duration: not recorded
- Phase / chapter: Phase 2 / Ch 2 / owned fields, shared borrowing, and allocation
- What I did: Refactored Scanner to own String, removed the source lifetime parameter, converted all four initializers, and borrowed the field inside peek. Reviewed E0507, method receivers, caller-owned text, and why moving an existing String does not allocate another text buffer; correctly answered that the move example has just one buffer.
- Exercises: Ch 2 exercise 4 (owned Scanner and ownership comparison) completed with guided review; official total is 11.
- Code: `code/02-ownership/scanner/` - fmt/check/three tests/strict Clippy passed. Existing tests cover ASCII peeking, advancing, and end-of-text; Unicode behavior remains untested.
- Mood: -
- Tomorrow's first move: After a short recall of borrowing versus moving a String, scaffold and begin the Week 3 hand-written string-splitting task (`$new-exercise 02 split-text`).
- Tracker note: Phase 2 / Week 3 and 3 shipped projects remain unchanged. Reading checkboxes and the split/dedup shipping milestone remain open; no new chapter completion or automatic homework set.

### 2026-09-08 - Split-text scaffold and borrowing warm-up
- Duration: not recorded
- Phase / chapter: Phase 2 / Ch 2 / shared borrowing versus moving String
- What I did: Scaffolded the Week 3 splitting task and tried the supplied show_text example. Reviewed why passing &message to an &str parameter leaves message usable afterward; requested concrete code after the verbal ownership question was unclear.
- Exercises: borrowing warm-up verified; split-text implementation remains unfinished. Official totals remain 11 exercises and 3 shipped projects.
- Code: `code/02-ownership/split-text/` - formatted; fmt/check/zero-test harness/strict Clippy passed; runtime printed red,blue inside and after the call.
- Mood: -
- Tomorrow's first move: Explain why the final println in the show_text example works, then write a compiling split_text stub using the signature decoded in BRIEF.md.
- Tracker note: No week or chapter milestone completed; independent borrowing recall remains open.

### 2026-09-08 - Hand-written string splitting
- Duration: not recorded
- Phase / chapter: Phase 2 / Ch 2 / borrowed slices, vectors, and UTF-8 boundaries
- What I did: Implemented `split_text` without standard splitting methods by walking `char_indices`, slicing between byte positions, preserving empty pieces, and advancing past a separator by its UTF-8 width. Learned `Vec<T>`, generic type placeholders, built-in string methods, and Rust test syntax.
- Exercises: hand-written `split_text` completed (12 total exercises officially recorded). The combined split/dedup shipping milestone remains open.
- Code: `code/02-ownership/split-text/` - formatted; fmt/check/4 tests/strict Clippy/runtime clean. Tests cover normal, adjacent/edge, absent, empty, and Unicode cases.
- Mood: -
- Tomorrow's first move: After recalling why `char_indices` yields byte positions and why `len_utf8` matters, begin the hand-written `Vec::dedup` half of the Week 3 shipping task.
- Tracker note: Phase 2 / Week 3 and 3 shipped projects remain unchanged; no week or chapter completion and no automatic homework set.

### 2026-09-09 - Hand-written consecutive deduplication
- Duration: not recorded
- Phase / chapter: Phase 2 / Ch 2 / mutable vectors, generics, and in-place mutation
- What I did: Implemented generic `dedup_in_place` without `Vec::dedup` by walking neighboring elements with a mutable cursor, removing only consecutive duplicates, and keeping the cursor in place after removal so shifted elements are rechecked. Added five tests covering repeated runs, empty input, non-adjacent duplicates, duplicates at both edges, and `&str` elements.
- Exercises: Ch 2 exercise 5 completed (13 total exercises officially recorded); the combined hand-written split/dedup shipping milestone is complete.
- Code: `code/02-ownership/dedup-vec/` - check, 5 tests, strict Clippy, runtime, formatting, and final format check passed.
- Mood: -
- Tomorrow's first move: Read `topics/rust/02-ownership/lifetimes.md`, then explain how a lifetime annotation constrains a borrowed value without extending how long it lives.
- Tracker note: Phase 2 / Week 3 remains active with two lifetime-reading boxes unchecked; no chapter completion or automatic homework set.

### 2026-09-14 - Lifetime relationships and elision
- Duration: not recorded
- Phase / chapter: Phase 2 / Ch 2 / lifetimes
- What I did: Read the lifetime note, skimmed the lifetime cheatsheet, traced why a returned reference cannot outlive a shorter-lived input, and distinguished compile-time lifetime constraints from runtime branch selection. Recalled why an in-place dedup cursor stays at the same index after removal.
- Exercises: no new exercise; official total remains 13.
- Code: no repository code changed; a temporary `longest` snippet was compiled to confirm E0597 and then removed.
- Mood: -
- Tomorrow's first move: Without notes, explain the four compiler errors in the Ch 2 checkpoint; open the ownership, borrowing, or slices note only when an explanation is unclear.
- Tracker note: The two Week 3 lifetime-reading boxes are complete. Phase 2 / Week 3 remains active until the Ch 2 checkpoint is explained; the earlier combined Week 2 reading box remains unchecked, so no chapter completion or automatic homework set.

### 2026-09-14 - Chapter 2 ownership checkpoint
- Duration: not recorded
- Phase / chapter: Phase 2 / Ch 2 / ownership checkpoint
- What I did: Explained all four checkpoint diagnostics: overlapping shared and mutable access to a `Vec`, use after moving a `String`, incompatible returned-reference lifetime promises, and use of a reference after its owner is dropped. Corrected the idea that lifetime annotations can keep an owner alive.
- Exercises: no new exercise; official total remains 13. Chapter 2 checkpoint completed.
- Code: no exercise code changed; all 12 ownership drill test targets passed.
- Mood: -
- Tomorrow's first move: Review `topics/rust/02-ownership/ownership.md`, `borrowing.md`, and `slices.md`, then complete the remaining combined Week 2 reading checkbox before closing Chapter 2.
- Tracker note: Phase 2 / Week 3 remains active because the earlier combined Week 2 reading box is still unchecked. No chapter completion or automatic homework set yet.

### 2026-09-14 - Chapter 2 ownership closeout review
- Duration: not recorded
- Phase / chapter: Phase 2 / Ch 2 / ownership, borrowing, and slices review
- What I did: Recalled `String` moves and allocation count, corrected move-versus-drop terminology, reviewed overlapping shared and mutable `Vec` borrows and non-lexical lifetimes, and refreshed UTF-8 byte-boundary rules for string slices.
- Exercises: no new exercise; official total remains 13. Chapter 2 is complete.
- Code: no exercise code changed; paper retrieval review only
- Mood: -
- Tomorrow's first move: Begin Phase 3 / Week 4 with `topics/rust/03-types-and-traits/structs.md` and `enums.md`, then type the first examples.
- Tracker note: The remaining combined Week 2 reading checkbox is complete, advancing the official tracker to Phase 3 / Week 4. Projects shipped remain 4.

### 2026-09-14 - Shape enum and area method
- Duration: not recorded
- Phase / chapter: Phase 3 / Ch 3 / enums and pattern matching
- What I did: Modeled circles, rectangles, and triangles as data-carrying enum variants; implemented an exhaustive `area(&self)` match; demonstrated each variant; and added three unit tests.
- Exercises: Ch 3 `shape-area` completed (14 total exercises officially recorded).
- Code: `code/03-types-and-traits/shape-area/` - formatting, check, 3 tests, strict Clippy, and runtime output passed.
- Mood: -
- Tomorrow's first move: Read `topics/rust/03-types-and-traits/structs.md`, then explain how a struct differs from an enum before starting the next Ch 3 exercise.
- Tracker note: Phase 3 / Week 4 remains active; no week or chapter milestone was completed, so no homework set was generated.

### 2026-09-14 - Struct versus enum retrieval
- Duration: not recorded
- Phase / chapter: Phase 3 / Ch 3 / structs and enums
- What I did: Explained that a `Shape` enum has exactly one active variant and that each variant stores only its relevant fields; contrasted this with an all-in-one struct that could represent multiple shapes or no shape.
- Exercises: no new exercise; official total remains 14.
- Code: scaffolded `code/03-types-and-traits/network-state/` in the preceding commit; no solution code written.
- Mood: -
- Tomorrow's first move: Open `code/03-types-and-traits/network-state/BRIEF.md`, then type the enum and one initial state in `src/main.rs`.
- Tracker note: Phase 3 / Week 4 remains active; no milestone or automatic homework set.

### 2026-09-14 - Network connection state machine
- Duration: not recorded
- Phase / chapter: Phase 3 / Ch 3 / enums, pattern matching, methods, and tests
- What I did: Modeled four mutually exclusive connection states, implemented consuming transition methods for attempts, success, and failure, demonstrated successful and failed paths, and wrote three focused unit tests for the attempt count and stored strings.
- Exercises: Ch 3 network state machine completed (15 total exercises officially recorded).
- Code: `code/03-types-and-traits/network-state/` - formatting, check, 3 tests, strict Clippy, and runtime output passed.
- Mood: -
- Tomorrow's first move: After recalling `self` versus `Self` and `.` versus `::`, scaffold Ch 3 exercise 3 for the generic `largest` functions.
- Tracker note: Phase 3 / Week 4 remains active. The enum-driven state-machine library shipping milestone remains open; projects shipped remain 4.

### 2026-09-18 - Generic largest functions
- Duration: not recorded
- Phase / chapter: Phase 3 / Ch 3 / generics, trait bounds, borrowed slices, and `Option`
- What I did: Completed and reviewed three generic largest-value functions: a `Copy` version, an empty-safe owned version, and a borrowing version for non-`Copy` elements. Added four tests and clarified how `T`, trait bounds, `Option<T>`, and `Option<&T>` affect ownership.
- Exercises: Ch 3 generic `largest` exercise completed (16 total exercises officially recorded).
- Code: `code/03-types-and-traits/generic-largest/` - formatting, check, 4 tests, and strict Clippy passed.
- Mood: -
- Tomorrow's first move: Without notes, explain why an empty slice produces `None` and why a non-`Copy` winner is returned as `&T`; then begin Ch 3 exercise 4, `Pair<T, U>::swap`.
- Tracker note: Phase 3 / Week 4 remains active. The enum-driven state-machine library shipping milestone remains open; projects shipped remain 4.

### 2026-09-21 - Generic pair swap
- Duration: not recorded
- Phase / chapter: Phase 3 / Ch 3 / generic structs, consuming methods, and tests
- What I did: Recalled why an empty slice returns `None` and why a non-`Copy` winner is borrowed; implemented `Pair<T, U>::swap`, demonstrated it with two different field types, and added a focused unit test.
- Exercises: Ch 3 generic `Pair<T, U>::swap` exercise completed (17 total exercises officially recorded).
- Code: `code/03-types-and-traits/pair-swap/` - formatting, check, runtime output, 1 test, and strict Clippy passed.
- Mood: -
- Tomorrow's first move: After recalling the difference between a type parameter and a value, scaffold Ch 3 exercise 5 for the `Animal` trait (`$new-exercise 03 animal-trait`).
- Tracker note: Phase 3 / Week 4 remains active. The enum-driven state-machine library shipping milestone remains open; projects shipped remain 4.

### 2026-09-21 - Animal trait and default method
- Duration: not recorded
- Phase / chapter: Phase 3 / Ch 3 / traits, method receivers, and default methods
- What I did: Defined `Animal` with required and default methods; implemented it for `Dog` and `Cat`; demonstrated inherited behavior; and added two unit tests covering both implementations.
- Exercises: Ch 3 `Animal` trait exercise completed (18 total exercises officially recorded).
- Code: `code/03-types-and-traits/animal-trait/` - formatting, check, runtime output, 2 tests, and strict Clippy passed.
- Mood: -
- Tomorrow's first move: Recall required versus default trait methods, then scaffold Ch 3 exercise 6 (`$new-exercise 03 summary-trait`).
- Tracker note: Phase 3 / Week 4 remains active. The combined Ch 3 exercise checkbox and enum-driven state-machine shipping milestone remain open; projects shipped remain 4.

### 2026-09-22 - Static and dynamic trait dispatch
- Duration: not recorded
- Phase / chapter: Phase 3 / Ch 3 / trait bounds, trait objects, and dynamic dispatch
- What I did: Implemented `Summary` for two types, wrote generic `notify<T: Summary>` with static dispatch, wrote `notify_dyn` over a borrowed slice of boxed trait objects, and demonstrated a heterogeneous collection. Clarified why consumer functions belong outside the trait and how `Box<dyn Summary>` enables runtime dispatch.
- Exercises: Ch 3 `Summary` notification exercise completed (19 total exercises officially recorded).
- Code: `code/03-types-and-traits/summary-trait/` - formatting, check, runtime output, zero-test harness, and strict Clippy passed.
- Mood: -
- Tomorrow's first move: Recall why `Vec<Box<dyn Summary>>` can mix concrete types, then scaffold Ch 3 exercise 7 (`$new-exercise 03 typed-ids`).
- Tracker note: Phase 3 / Week 4 remains active. The combined Ch 3 exercise checkbox and enum-driven state-machine shipping milestone remain open; projects shipped remain 4.

### 2026-09-23 - Typed IDs with newtypes
- Duration: not recorded
- Phase / chapter: Phase 3 / Ch 3 / tuple structs and the newtype pattern
- What I did: Created distinct `UserId` and `OrderId` wrappers around `u64`, wrote a function that accepts only `UserId`, and observed compiler error E0308 when intentionally passing `OrderId`. Reviewed why `Vec<Box<dyn Summary>>` has one concrete outer element type while hiding different inner implementors.
- Exercises: Ch 3 typed-ID newtype exercise completed (20 total exercises officially recorded).
- Code: `code/03-types-and-traits/typed-ids/` - formatting, check, runtime output, zero-test harness, and strict Clippy passed.
- Mood: -
- Tomorrow's first move: Recall why two newtypes remain distinct despite wrapping the same primitive, then scaffold Ch 3 exercise 8 (`$new-exercise 03 point-derives`).
- Tracker note: Phase 3 / Week 4 remains active. The combined Ch 3 exercise checkbox and enum-driven state-machine shipping milestone remain open; projects shipped remain 4.

### 2026-09-23 - Point derives started
- Duration: not recorded
- Phase / chapter: Phase 3 / Ch 3 / structs, derives, and trait-generated behavior
- What I did: Scaffolded `Point`, derived six standard traits, learned that derive generates trait implementations at compile time, and added passing tests for `Debug` formatting and `PartialEq` equality. Corrected an assertion that compared formatted `String` output with a `Point` value.
- Exercises: Ch 3 point-derives exercise remains in progress; official total remains 20.
- Code: `code/03-types-and-traits/point-derives/` - formatting clean and 2 tests pass; `cargo check` reports dead code and strict Clippy fails because the normal binary does not construct `Point`. `Clone`, `Copy`, `Eq`, and `Hash` verification remains.
- Mood: -
- Tomorrow's first move: Construct and debug-print one `Point` in `main`, then rerun `cargo clippy -- -D warnings` before adding the remaining trait tests.
- Tracker note: Phase 3 / Week 4, 20 exercises, and 4 shipped projects remain unchanged; no week or chapter milestone was completed.

### 2026-09-23 - Point derives completed
- Duration: not recorded
- Phase / chapter: Phase 3 / Ch 3 / derives, generic trait bounds, and hash-based collections
- What I did: Constructed and debug-printed `Point`; verified `Copy` through post-assignment use, `Clone` and `Eq` through generic trait-bound checks, and `Hash` by storing `Point` in a `HashSet`. Clarified generic substitution, test-only item scope, and why `contains` borrows its lookup value.
- Exercises: Ch 3 point-derives exercise completed (21 total exercises officially recorded; Ch 3 exercises are 8 / 8 complete).
- Code: `code/03-types-and-traits/point-derives/` - formatting, check, 6 tests, and strict Clippy passed.
- Mood: -
- Tomorrow's first move: Begin the Week 4 enum-driven state-machine library shipping milestone.
- Tracker note: Phase 3 / Week 4 and 4 shipped projects remain unchanged. The Ch 3 exercise checkbox is complete; the state-machine shipping milestone and reading checkboxes remain open.

### 2026-09-24 - Enum-driven state-machine library shipped
- Duration: not recorded
- Phase / chapter: Phase 3 / Ch 3 / enums, library visibility, crate paths, and transition tests
- What I did: Moved `ConnectionState` and its consuming transition methods into `src/lib.rs`, exposed the public API, imported it into the binary with `use network_state::ConnectionState`, and added a retry-after-failure transition test. Reviewed enum variants, state-machine events, wildcard match arms, `pub`, library versus binary targets, crate paths, test syntax, and statement semicolons.
- Exercises: no new numbered exercise; official total remains 21. The separate Week 4 enum-driven state-machine shipping milestone is complete.
- Code: `code/03-types-and-traits/network-state/` - formatting, check, 4 tests, strict Clippy, and runtime output passed.
- Mood: -
- Tomorrow's first move: Complete the Week 4 structs/enums reading checkbox by reviewing `topics/rust/03-types-and-traits/structs.md` and `enums.md`, then type one small example from memory.
- Tracker note: Phase 3 / Week 4 remains active with three reading checkboxes open. Projects shipped advances to 5; exercise total remains 21.

### 2026-09-28 - Struct and enum retrieval review
- Duration: not recorded
- Phase / chapter: Phase 3 / Ch 3 / structs and enums
- What I did: Reviewed the structs and enums notes, recalled that struct fields coexist while enum variants are mutually exclusive, identified invalid states permitted by an all-optional shape struct, and reconstructed a `User` struct plus unit, named-field, and tuple-style `Access` variants and constructors.
- Exercises: no new numbered exercise; official total remains 21. The Week 4 structs/enums reading checkbox is complete.
- Code: none - retrieval review typed in the learning session
- Mood: -
- Tomorrow's first move: Review `topics/rust/03-types-and-traits/pattern-matching.md`, then type one small exhaustive `match` from memory.
- Tracker note: Phase 3 / Week 4 remains active with two reading checkboxes open. Projects shipped remains 5; exercise total remains 21.

### 2026-09-30 - Pattern-matching retrieval review
- Duration: not recorded
- Phase / chapter: Phase 3 / Ch 3 / pattern matching
- What I did: Reviewed the pattern-matching note and reported completing one small exhaustive `match` from memory. The typed snippet was not saved in the repository or shared in the session, so its exact syntax was not independently reviewed.
- Exercises: no new numbered exercise; official total remains 21. The Week 4 pattern-matching reading checkbox is complete.
- Code: none - retrieval review
- Mood: -
- Tomorrow's first move: Review `topics/rust/03-types-and-traits/generics.md`, `traits.md`, and `trait-objects.md`, then type one small example that contrasts static and dynamic dispatch.
- Tracker note: Phase 3 / Week 4 remains active with one combined reading checkbox open. Projects shipped remains 5; exercise total remains 21.


### 2026-09-30 - Traits, dispatch, and Chapter 3 closeout
- Duration: not recorded
- Phase / chapter: Phase 3 / Ch 3 / generics, traits, and trait objects
- What I did: Reconstructed `Summary`, corrected the notification statement to call `item.summarize()`, reviewed trait bounds versus shared borrowing, and explained that mixed boxed values retain their concrete types. Reviewed `Box` ownership and heap storage using a news-feed example. Clarified that "run both" referred to the whole feed loop, not one boxed item. Reported completing the generics, traits, and trait-objects reading review.
- Exercises: no new numbered exercise; official total remains 21. Chapter 3 and Week 4 are complete.
- Code: none changed - guided retrieval in chat; no Cargo checks run for this review
- Mood: -
- Tomorrow's first move: Answer Question 1 of `topics/rust/homework/2026-09-30-retrieval-03-types-and-traits.md` from memory; after retrieval, begin Week 5 collections.
- Tracker note: Advanced to Phase 3 / Week 5; projects shipped remains 5. Boxed trait objects still need independent recall. Duration is unknown, so no additional streak day or minutes were inferred.

### 2026-09-30 - Signature and trait-bound retrieval
- Duration: not recorded
- Phase / chapter: Phase 3 / Ch 3 / function signatures, generic bounds, borrowing, and static dispatch
- What I did: Completed homework Question 1 with guided wording corrections; learned function-signature terminology; distinguished T, T: Label, &T, Receipt, and receipt; correctly explained trait eligibility and compile-time dispatch. Recorded review questions in the topic journal and attempts in the homework file.
- Exercises: no new numbered exercise; official total remains 21. Homework Question 1 complete; Questions 2-6 remain.
- Code: none changed - chat retrieval; no Cargo checks run
- Mood: -
- Tomorrow's first move: Open `code/03-types-and-traits/string-views/BRIEF.md`, then replace the Hello World line in `src/main.rs` with an owned `String`, borrow it as `&str`, and print both. Use `topics/rust/04-collections/strings.md` if stuck; the scaffold is ready and the exercise is not yet completed.
- Tracker note: Phase 3 / Week 5 and 5 shipped projects remain unchanged. No new chapter or week completion and no new homework set. Duration unknown; no additional minutes or streak day inferred.

### 2026-10-22 - Owned string and borrowed view warm-up
- Duration: not recorded
- Phase / chapter: Phase 3 / Week 5 / Ch 4 introduction / strings and shared borrowing
- What I did: Corrected the claim that String is Copy, predicted use-after-move, replaced an ownership transfer with an explicitly typed &str borrow, and printed both the owner and view. Codex applied cargo fmt; ownership explanations were guided, with independent recall still pending.
- Exercises: string-views warm-up completed; not a numbered Chapter 4 exercise. Official total remains 21; Chapter 3 remains complete.
- Code: `code/03-types-and-traits/string-views/` - fmt/check/test/strict Clippy/run passed; test harness has 0 tests; both output lines were `Hello, world!hello`.
- Mood: -
- Tomorrow's first move: Recall why `a` remains the owner after `let b: &str = &a;`, then begin Chapter 4 exercise 1 (median and mode) from `topics/rust/exercises/ch04-collections.md`; clarify the requirements before scaffolding a new crate.
- Tracker note: Phase 3 / Week 5, 21 exercises, and 5 shipped projects remain unchanged. All four Week 5 study-plan boxes remain unchecked. Duration unknown; no additional minutes or streak day inferred. No chapter completion or new homework set.

### 2026-11-18 - Median and mode
- Duration: not recorded
- Phase / chapter: Phase 3 / Week 5 / Ch 4 / Vec sorting, HashMap counting, numeric casts
- What I did: Finished `median_mode(mut numbers: Vec<i32>) -> (f64, i32)`: sorted the Vec, averaged the two middle values for even lengths by casting each operand to `f64`, counted values with `*counts.entry(*number).or_insert(0) += 1`, and picked the mode with a best-so-far loop. Worked through E0308 (mismatched `if`/`else` branch types, missing tail expression), E0425 (placeholder `KEY` copied literally), and E0596 (`mut` on `main`'s binding instead of the parameter). Five mistakes logged in `topics/rust/04-collections/mistakes.md`; questions in `topics/rust/journal/04-collections/vec-and-hashmap.md`.
- Exercises: Ch 4 #1 done; official total is now 22. Ch 4 stands at 1 / 7.
- Code: `code/04-collections/median-mode/` - completed; strict Clippy clean and `cargo run` prints `median:7 mode:7` for `[7]`. Empty input panics by documented choice. `code/04-collections/anagram-groups/` scaffolded, not started.
- Mood: -
- Tomorrow's first move: Recall why `(a + b) / 2 as f64` does not compile, then open `code/04-collections/anagram-groups/BRIEF.md` and stub `fn group_anagrams(words: Vec<String>) -> Vec<Vec<String>>` in `src/main.rs`. Use `topics/rust/04-collections/hashmap.md` if stuck.
- Tracker note: Backfilled on 2026-11-18 from the journal entry, commits, and crate. Phase 3 / Week 5 and 5 shipped projects unchanged. All four Week 5 study-plan boxes remain unchecked (Ch 4 is 1 / 7, Ch 5 not started). Duration unknown; no additional minutes or streak day inferred. Open questions: `Option<(f64, i32)>` for empty input, and tie-breaking for the mode.

### 2026-11-18 - Anagram groups, part 1
- Duration: not recorded
- Phase / chapter: Phase 3 / Week 5 / Ch 4 / HashMap grouping with the entry API, `chars()`, scope, moves
- What I did: Built the grouping logic in `main` in small guided steps: cut a word into a `Vec<char>` with `.chars().collect()`, sorted it to make the key, looped over a `Vec<String>`, grouped with `boxes.entry(letters).or_insert(Vec::new()).push(word)`, and took the groups out with `boxes.into_values().collect()`. Worked through E0425 (variable used after the loop body), E0308 (wrong key type, wrong pushed value), E0599 (typo), and E0382 (map consumed inside the loop). Also asked how to print a `HashMap` (`{:?}`) and how `insert` differs from `entry().or_insert()`. Five mistakes logged in `topics/rust/04-collections/mistakes.md`.
- Exercises: Ch 4 #2 in progress - part 1 (grouping) works; not counted. Official total remains 22. Ch 4 stands at 1 / 7.
- Code: `code/04-collections/anagram-groups/` - updated; `cargo run` prints `[["tan"], ["eat", "tea"]]` (group order varies). Strict Clippy has one finding: `or_insert(Vec::new())` should be `or_default()`. No journal entry yet; it is due when the exercise is done.
- Mood: -
- Tomorrow's first move: Part 2 of anagram groups. Below `main`, write `fn group_anagrams(words: Vec<String>) -> Vec<Vec<String>> { }`, move the `boxes` line, the `for` loop, and the `into_values` line into it, and end the body with `group` (no `;`). Call it from `main` with `let groups = group_anagrams(words);` and print `groups`. Then part 3: full example from the brief, empty `Vec`, single word, Clippy finding, `cargo fmt`.
- Tracker note: Phase 3 / Week 5 and 5 shipped projects unchanged. All four Week 5 study-plan boxes remain unchecked. Duration unknown; no additional minutes or streak day inferred. Explanations this session used the Feynman style and Simplified Technical English at Liam's request; hints given as a full list did not work, one small step per message did.

### 2026-11-23 - Anagram groups, parts 2 and 3
- Duration: not recorded
- Phase / chapter: Phase 3 / Week 5 / Ch 4 / functions over owned collections, moves, edge cases
- What I did: Review warm-up first (streak rule: Thu-Sat missed): why `boxes` is declared before the loop. Moved the grouping logic into `fn group_anagrams(words: Vec<String>) -> Vec<Vec<String>>` with `group` as the tail; saw E0308 for the empty body and the `dead_code` warning before calling it. Predicted E0382 for using `words` after the call; tried a `&mut Vec<String>` + `to_string()` version and went back to the owned version. Ran the brief's 6-word example (matches) and an empty `Vec` (`[]`). Clippy `or_default()` fix and `cargo fmt` applied by tool at Liam's request. Four mistakes logged in `topics/rust/04-collections/mistakes.md`.
- Exercises: Ch 4 #2 anagram groups completed (23 total). Ch 4 stands at 2 / 7.
- Code: `code/04-collections/anagram-groups/` - `cargo run`, strict Clippy and `cargo fmt --check` pass. Single-word test skipped. `main` now holds only the 6-word example.
- Mood: -
- Tomorrow's first move: Recall the difference between a moved `Vec` and an empty `Vec`, then scaffold Ch 4 exercise 3 (`/new-exercise 04 frequency-top-n`).
- Tracker note: Phase 3 / Week 5 and 5 shipped projects unchanged. All four Week 5 study-plan boxes remain unchecked (Ch 4 is 2 / 7, Ch 5 not started). Streak stays at 1 after the missed days.

### 2026-11-27 - Frequency top-N
- Duration: not recorded
- Phase / chapter: Phase 3 / Week 5 / Ch 4 / HashMap counting, iterators, sorting with closures
- What I did: Recall warm-up on moved vs empty `Vec` (still unclear); the review redo was skipped at Liam's request. Wrote `fn top_n(text: &str, n: usize) -> Vec<(&str, usize)>` step by step: `split_whitespace()`, `*count.entry(word).or_insert(0) += 1`, `into_iter().collect()`, `sort_by` with a count rule and an A-Z tie rule via `.then(...)`, `truncate(n)`. Fixed E0382 by moving a `println!` above the move, not with `.clone()`. Tested empty text, `n = 0` and `n = 10`. Cleanup (debug prints, `cargo fmt`, Clippy `needless_borrow`) done by the agent at Liam's request. Eight mistakes logged in `topics/rust/04-collections/mistakes.md`.
- Exercises: Ch 4 #3 frequency top-N completed (24 total). Ch 4 stands at 3 / 7.
- Code: `code/04-collections/frequency-top-n/` - `cargo run` prints `[("the", 3), ("and", 2)]`; strict Clippy and `cargo fmt --check` pass.
- Mood: -
- Tomorrow's first move: Say in one sentence why an empty `Vec` can still be used and a moved one cannot. Then scaffold Ch 4 exercise 4 (`/new-exercise 04 pig-latin`).
- Tracker note: Phase 3 / Week 5 and 5 shipped projects unchanged. All four Week 5 study-plan boxes remain unchecked. Streak stays at 1 after missing 2026-11-24 to 2026-11-26. Agent rules added this session: `CLAUDE.md` imports `AGENTS.md`; syntax-shape examples and cleanup-after-correct notes in `.agents/memory/`.

### 2026-11-27 - Pig Latin started
- Duration: not recorded
- Phase / chapter: Phase 3 / Week 5 / Ch 4 / strings, UTF-8, `chars()`, `Option<char>`
- What I did: Scaffolded `code/04-collections/pig-latin/` and added the Rust Book Pig Latin rules to the Ch 4 spec. Wrote a stub `fn pig_latin(sentence: &str) -> String`, got the first letter with `chars().next()`, and matched on `Option<char>` with a vowel check via `"aeiou".contains(c)`. First attempt to build the result does not compile: E0369 (`&str + &str`) and E0277 (slicing a `&str` with an `Option<char>`). Learned why `&str` slicing uses byte positions and why `&s[1..]` panics on `Ñandú`; compared Rust UTF-8 with JavaScript UTF-16 code units against the official docs. Wrote `topics/rust/04-collections/strings-are-bytes.md` (Vietnamese article).
- Exercises: Ch 4 #4 Pig Latin in progress (not counted). Ch 4 stays at 3 / 7.
- Code: `code/04-collections/pig-latin/` - work in progress, does not compile yet.
- Mood: -
- Tomorrow's first move: In `code/04-collections/pig-latin/src/main.rs`: (1) fix the `+` error with `format!`; (2) fix the slice error with `c.len_utf8()`; (3) make the `match` the last expression of the function, with every arm giving a `String`; (4) handle upper-case vowels. Then test `"first"`, `"apple"`, `"Apple"`, `""` and `"Ñandú"`.
- Tracker note: Phase 3 / Week 5 and 5 shipped projects unchanged. Week 5 study-plan boxes remain unchecked.

### 2026-11-30 - Pig Latin completed
- Duration: not recorded
- Phase / chapter: Phase 3 / Week 5 / Ch 4 / strings, `char` methods, tail expressions, `split_whitespace` + `join`
- What I did: Fixed E0599 two times (`len_utf8()` on `Option<char>`, then on `&str`) by sorting out the three names `sentence`, `first` and `c`. Made each branch hand back a `String` as a tail expression and made the `match` the last expression of the function (E0308 two times). Handled upper-case vowels with `c.to_ascii_lowercase()` after a first version that lower-cased the full text. Saw `"first apple"` give `irst apple-fay`, then cut the sentence in `main` with `split_whitespace()`, collected into a `Vec<String>` and joined with `" "`. Asked what a panic is. Cleanup (debug prints, `cargo fmt`) done by the agent per the repository rule. Four mistakes logged in `topics/rust/04-collections/mistakes.md`; questions in `topics/rust/journal/04-collections/strings-and-views.md`.
- Exercises: Ch 4 #4 Pig Latin completed (25 total). Ch 4 stands at 4 / 7.
- Code: `code/04-collections/pig-latin/` - `cargo run` prints `"irst-fay apple-hay"`; fmt check, check, test (0 tests) and strict Clippy pass. Liam also ran `"first"`, `"apple"`, `"Apple"`, `""` and `"Ñandú"`.
- Mood: -
- Tomorrow's first move: Say in one sentence why a branch that ends with `println!` does not hand back a `String`. Then scaffold Ch 4 exercise 5 (`/new-exercise 04 employee-directory`).
- Tracker note: Phase 3 / Week 5 and 5 shipped projects unchanged. All four Week 5 study-plan boxes remain unchecked (Ch 4 is 4 / 7, Ch 5 not started). Streak stays at 1 after the missed Saturday 2026-11-28. Optional refactor left open: move the loop into `fn pig_latin_sentence(sentence: &str) -> String` and rename the one-word parameter to `word`.

## Weekly review

> Fill in on Sunday. Five lines max. Be honest, not aspirational.

### Week 1 — Toolchain & syntax (complete)
- Sessions this week: —
- Minutes this week: —
- Shipped: FizzBuzz (three ways), temperature converter (single CLI argument), guessing game
- Skipped: none
- Where I'm slipping: session durations are not consistently recorded
- Adjustment for next week: begin ownership with move/copy/drop and keep logging each session

## Streak rules

- A "session" is **20 minutes or more** of focused work — reading, typing code, or doing exercises.
- A 0-minute day is allowed in the log but **breaks the streak** (this is intentional — the streak is the point).
- Sundays are off by design (per study plan). Sundays do not break the streak.
- If you miss two non-Sunday days in a row, the next session must be a **review** session (re-read last week's notes, redo one solved exercise) before any new material.

## Quick links

- [[study-plan|Calendar — what's planned for this week]]
- [[journal|Journal — confusions, aha-moments]]
- [[lessons/index|Lesson summaries — TL;DR per concept]]
- [[exercises/index|All exercises]]
- [[roadmap|Full roadmap]]
