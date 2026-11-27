# Pig Latin — Brief

> Liam writes this himself. Claude only sets up the runway.
> When it compiles, runs, and you say "done", run `/journal` to log it.

## Spec
**Pig Latin** — transform a sentence per the standard rules. Beware: input may have non-ASCII.

Standard rules (from the Rust Book, ch. 8 exercises). Apply them to each word.

**Rule 1: the word starts with a consonant** (a letter that is not a vowel). Move that first letter to the end, then add `-` + that letter + `ay`:

| Word | First letter | Result |
|---|---|---|
| `first` | `f` | `irst-fay` |
| `dog` | `d` | `og-day` |

**Rule 2: the word starts with a vowel** (`a e i o u`). Keep the word and add `-hay` to the end:

| Word | Result |
|---|---|
| `apple` | `apple-hay` |
| `egg` | `egg-hay` |

Full sentence: `"first apple"` → `"irst-fay apple-hay"`.

## Concepts in play
- Split the sentence into words with `split_whitespace()`, change each word, then join the results back with spaces.
- Get the first letter of a word as a `char` with `chars().next()`. It returns `Option<char>`, so handle the empty case.
- Build a new `String` with `format!` or `push_str`. A `&str` cannot change in place.
- Decide which letters are vowels (`a e i o u`, upper and lower case). Decide what a word that starts with a digit or `é` gives.

## Watch out for
`&str` indexing by number (pitfalls.md #12): `word[1..]` panics when the first letter takes more than one byte (`"été"`). Use `char` methods, or get the byte length of the first `char` with `len_utf8()`.

## References (read first if stuck)
- Chapter: `topics/rust/04-collections/index.md`
- Specific notes: `topics/rust/04-collections/strings.md` (UTF-8, `chars`, slicing)
- Cheatsheet: `topics/rust/cheatsheets/string-conversions.md`

## Checklist
- [ ] Read the chapter notes above (or skim if already read)
- [ ] `cargo run` compiles and prints something — even a stub
- [ ] Implement `fn pig_latin(sentence: &str) -> String`
- [ ] Try `"first apple"`, an empty string, one word, and a non-ASCII word such as `"été"` or `"ñandú"` — no panic
- [ ] `cargo clippy -- -D warnings` is clean
- [ ] `cargo fmt` applied
- [ ] Tell Claude "done" → `/journal` logs it and ticks the roadmap

## Run
```
cd code/04-collections/pig-latin
cargo run
```
