# Frequency top-N — Brief

> Liam writes this himself. Claude only sets up the runway.
> When it compiles, runs, and you say "done", run `/journal` to log it.

## Spec
**Frequency top-N** — given text, return top-N most frequent words.

Example: text `"the cat and the dog and the bird"`, N = 2 → `[("the", 3), ("and", 2)]`.

## Concepts in play
- Split text into words with `split_whitespace()`. Decide if `"The"` and `"the"` are the same word (`to_lowercase()`).
- Count with `HashMap<_, usize>` and the `entry` API — the same counter pattern as median-mode.
- A `HashMap` has no order. Move the pairs into a `Vec`, sort it by count (look at `sort_by` and `cmp`), then keep the first N.
- Ties: when two words have the same count, pick a rule (for example, alphabetical) so the output is the same on every run.

## Watch out for
`&String` parameters (pitfalls.md #6): take the text as `&str`. If the map keys borrow from that text, you do not need to allocate or clone each word.

## References (read first if stuck)
- Chapter: `topics/rust/04-collections/index.md`
- Specific notes: `topics/rust/04-collections/hashmap.md` (entry API), `topics/rust/04-collections/vec.md` (sorting)
- Cheatsheet: `topics/rust/cheatsheets/iterator-methods.md`

## Checklist
- [ ] Read the chapter notes above (or skim if already read)
- [ ] `cargo run` compiles and prints something — even a stub
- [ ] Implement the spec as `fn top_n(text: &str, n: usize) -> Vec<(…, usize)>` — you choose the word type
- [ ] Try the example above, empty text, N = 0, and N larger than the number of distinct words
- [ ] `cargo clippy -- -D warnings` is clean
- [ ] `cargo fmt` applied
- [ ] Tell Claude "done" → `/journal` logs it and ticks the roadmap
- [ ] Bonus (later): rewrite with only iterator chains, no explicit `for` loops

## Run
```
cd code/04-collections/frequency-top-n
cargo run
```
