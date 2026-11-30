---
title: Ch 4 - My mistakes and misunderstandings
tags: [rust, collections, mistakes, review]
---

# Ch 4 - My mistakes and misunderstandings

## Open mistakes (review these)

### 2026-10-22 - Owned text confused with Copy (string-views warm-up)
- **What I wrote:** "the difference between String and &str is that: String is a copy type and &str is borrowed"
- **Why it's wrong:** Owning text does not imply implicit copying. `String` does not implement `Copy`; assignment such as `let b = a;` transfers ownership. The first attempt repeated this move and then used `a`, producing E0382.
- **The rule:** `String` owns its text buffer; `&str` borrows text. Use `&` when access should be borrowed, and distinguish copying a shared reference from duplicating the text it references.
- **Status:** fresh - corrected with guidance and implemented; independent recall pending
- **See also:** [[strings]]; [[../02-ownership/ownership]]

### 2026-11-18 - `as` casts only its neighbour (median-mode, ex 1)
- **What I wrote:** `(numbers[middle] + numbers[middle - 1]) / 2 as f64`
- **Why it's wrong:** `as` binds tighter than `/`, so only the literal `2` became `f64`. The sum stayed `i32`, giving an `i32 / f64` mismatch, and integer addition/division would truncate anyway.
- **The rule:** Cast each operand before the arithmetic: `(a as f64 + b as f64) / 2.0`.
- **Status:** 🔴 fresh

### 2026-11-18 - `if`/`else` branches with different types (median-mode, ex 1)
- **What I wrote:** `if` branch `(... as f64 + ... as f64) / 2 as f64`, `else` branch `numbers[middle]`
- **Why it's wrong:** `if`/`else` is an expression producing one value for one variable, so every branch must have the same type. `f64` vs `i32` is E0308.
- **The rule:** When an `if` is assigned to a variable, check that each branch ends in the same type.
- **Status:** 🔴 fresh

### 2026-11-18 - Function body with no tail expression (median-mode, ex 1)
- **What I wrote:** `fn median_mode(number: Vec<i32>) -> (f64, i32){ let mut counts: HashMap<i32, usize> = HashMap::new(); }`
- **Why it's wrong:** A function returns its last expression without `;`. A body ending in a `let` statement returns `()`, which breaks the promised `(f64, i32)`.
- **The rule:** The returned value must be the final line with no semicolon, e.g. `(median, mode)`.
- **Status:** 🔴 fresh

### 2026-11-18 - Copying placeholders and examples literally (median-mode, ex 1)
- **What I wrote:** `*counts.entry(KEY).or_insert(0) += 1;` outside a loop; later pasted the `letters` / `letter_counts` example unchanged, so `counts` stayed `{}`; then `key; value;` as a loop body.
- **Why it's wrong:** `KEY` was a placeholder, not a variable (E0425). An analogous example shows a shape to adapt, not code to paste. A bare `key;` names a value and discards it (path statement with no effect).
- **The rule:** Map each name in an example to my own variables before typing. A `does not need to be mutable` or `unused variable` warning means the code meant to use that variable is missing.
- **Status:** 🔴 fresh

### 2026-11-18 - `mut` on the wrong binding after a move (median-mode, ex 1)
- **What I wrote:** `let mut numbers: Vec<i32> = vec![1, 1, 2, 2];` in `main`, with `fn median_mode(numbers: Vec<i32>)` still calling `numbers.sort()`
- **Why it's wrong:** Passing `numbers` moves the Vec into the function's parameter, a separate binding. Mutability belongs to the binding, so the parameter needs `mut` (E0596) and `main`'s binding does not.
- **The rule:** The variable that calls a `&mut self` method such as `sort()` is the one that needs `mut`; each new owner declares its own mutability.
- **Status:** 🔴 fresh

### 2026-11-18 - Stored the result of `sort()` in a variable (anagram-groups, ex 2)
- **What I wrote:** `let tray = letters.sort();` then `println!("{:?}", tray)`, which printed `()`
- **Why it's wrong:** `sort()` changes the Vec in place and returns nothing. "Nothing" in Rust is the unit value `()`, so `tray` holds `()`, not a sorted Vec. The sorted letters are in `letters`. Also removed `mut` from `letters` first because of the "does not need to be mutable" warning, although the missing `sort()` line was the real cause.
- **The rule:** `sort()` is a command, not a question: call it as a statement (`letters.sort();`) and then use the same variable. If a `{:?}` print shows `()`, the method returned nothing.
- **Status:** 🔴 fresh
- **See also:** [[vec]]

```mermaid
flowchart LR
    A["letters: t, e, a"] -->|"letters.sort()"| B["letters: a, e, t"]
    A -.->|"return value of sort()"| C["() - nothing"]
    style B fill:#d4edda,stroke:#28a745
    style C fill:#f8d7da,stroke:#dc3545
```

### 2026-11-18 - Used a loop variable after the loop (anagram-groups, ex 2)
- **What I wrote:** `for word in words { let mut letters: Vec<char> = word.chars().collect(); letters.sort(); }` and then `println!("{:?}", letters);` below the closing `}` of the loop
- **Why it's wrong:** `letters` is created inside the loop body. A variable lives only until the `}` that closes the block where `let` created it. Each round of the loop makes a new `letters` and drops it at the `}`. After the loop, no `letters` exists (E0425: cannot find value in this scope).
- **The rule:** Use a variable inside the same `{ }` where `let` created it. Code that needs the value for each item goes inside the loop body.
- **Status:** 🔴 fresh
- **See also:** [[../01-fundamentals/variables]]

```mermaid
flowchart TD
    A["for word in words {"] --> B["let mut letters = ... (created)"]
    B --> C["letters.sort()"]
    C --> D["} - letters dropped here"]
    D --> E["println!(letters) - E0425, no such variable"]
    style B fill:#d4edda,stroke:#28a745
    style E fill:#f8d7da,stroke:#dc3545
```

### 2026-11-18 - Copied the counter line without adapting it (anagram-groups, ex 2)
- **What I wrote:** `*boxes.entry(*word).or_inssert(0) +=1;` as the first line of the loop body, above the lines that make `letters`
- **Why it's wrong:** Only the map name changed. The key was the word, but the map's key type is `Vec<char>` (the sorted letters), so `entry(*word)` is E0308. The start value `0` and the action `+= 1` belong to a counter, but each value here is a `Vec<String>` that needs `.push(word)`. The line also ran before `letters` existed, and `or_inssert` is a typo (E0599). Same pattern as the median-mode entry "Copying placeholders and examples literally".
- **The rule:** Before I reuse a line, name each part (map, key, start value, action) and replace every part for the new job. The key must have the type between `HashMap<` and the first comma. A line can only use a value that an earlier line made.
- **Status:** 🔴 fresh (second occurrence of this pattern)
- **See also:** [[hashmap]]

```mermaid
flowchart LR
    A["counter: *counts.entry(*number).or_insert(0) += 1"] --> B["map: counts to boxes"]
    A --> C["key: *number to letters"]
    A --> D["start value: 0 to Vec::new()"]
    A --> E["action: += 1 to .push(word)"]
    style B fill:#d4edda,stroke:#28a745
    style C fill:#f8d7da,stroke:#dc3545
    style D fill:#f8d7da,stroke:#dc3545
    style E fill:#f8d7da,stroke:#dc3545
```

### 2026-11-18 - Consumed the map inside the loop (anagram-groups, ex 2)
- **What I wrote:** `let group: Vec<Vec<String>> = boxes.into_values().collect();` inside the `for word in words { ... }` body, below the `boxes.entry(letters)...push(word);` line
- **Why it's wrong:** `into_values(self)` takes ownership of the map, so `boxes` is moved (gone) at the end of the first round. The second round calls `boxes.entry(...)` on a moved value: E0382 "value borrowed here after move ... in previous iteration of loop". The compiler suggests `.clone()`, but that hides the real problem, which is the position of the line.
- **The rule:** A line that uses a collection completely (`into_values`, `into_iter`, passing it by value) runs once, after the loop that fills the collection. Inside the loop, only fill.
- **Status:** 🔴 fresh
- **See also:** [[hashmap]]; [[../02-ownership/ownership]]

```mermaid
flowchart TD
    A["round 1: boxes.entry(...).push(word)"] --> B["round 1: boxes.into_values() - boxes moved"]
    B --> C["round 2: boxes.entry(...) - E0382, boxes is gone"]
    D["fix: fill boxes in every round"] --> E["after the loop: boxes.into_values() once"]
    style C fill:#f8d7da,stroke:#dc3545
    style E fill:#d4edda,stroke:#28a745
```

### 2026-11-23 - Mixed up a move with declaration scope (anagram-groups, ex 2 warm-up)
- **What I wrote:** "because if we declare the boxes after the for loop the word after loop can no t be used anymore"
- **Why it's wrong:** The fact about `word` is true (it moves into `boxes` and lives only inside the loop), but it does not explain the order. `boxes` must exist before the loop because the loop uses it, and it must live in a scope that covers both the loop and the `into_values` line after it.
- **The rule:** A value must be declared before its first use, in a scope that covers every place it is used. Moves are a separate rule.
- **Status:** 🔴 fresh

### 2026-11-23 - A moved value is "empty" (anagram-groups, ex 2)
- **What I wrote:** "it casuse the error if i print the words after let groups because after use the words will be empty"
- **Why it's wrong:** `group_anagrams(words)` takes ownership. `words` in `main` is not empty, it is invalid: the name owns nothing, so any use is E0382 at compile time. An empty `Vec` would still print `[]`.
- **The rule:** Moved = the name is gone (compile-time check). Empty = the value exists with 0 items (runtime state).
- **Status:** 🔴 fresh
- **See also:** [[../02-ownership/ownership]]

### 2026-11-23 - Borrowed the input and copied every word (anagram-groups, ex 2)
- **What I wrote:** `fn group_anagrams(words: &mut Vec<String>)` with `.push(word.to_string())`, called as `group_anagrams(&mut words)`
- **Why it's wrong:** `&mut` gives write access the function never uses. And because `word` is now a borrow, `.to_string()` makes a new `String` for each word - the same cost as `.clone()`, which the brief warns against. The borrow kept `words` usable but moved the copy cost inside the function.
- **The rule:** Ask for the smallest access you need (`&` before `&mut`; `&[T]` not `&Vec<T>`). If the output must own the items, take the input by value and move them.
- **Status:** 🔴 fresh

### 2026-11-23 - Counted groups instead of loop rounds (anagram-groups, ex 2)
- **What I wrote:** Predicted 3 `letters:` lines for 6 input words
- **Why it's wrong:** The `println!` is inside `for word in words`, which runs once per word (6), not once per group (3).
- **The rule:** A line inside a loop runs once per item the loop goes over. Find what the loop iterates, then count.
- **Status:** 🔴 fresh

### 2026-11-27 - A moved value is "empty", again (frequency-top-n warm-up)
- **What I wrote:** "i think we can not use it, and for the second part i dont know why" (about an empty `Vec`)
- **Why it's wrong:** An empty `Vec` is a valid value with 0 items: `.len()`, `.push()`, printing all work. Only a *moved* name is unusable. Second time this mix-up appeared (see 2026-11-23).
- **The rule:** Moved = ownership question, checked by the compiler. Empty = value question, checked at runtime.
- **Status:** 🔴 fresh

### 2026-11-27 - Tuple type without its parentheses (frequency-top-n, ex 3)
- **What I wrote:** `fn top_n(text: &str, n: usize) -> Vec<&str, usize>`
- **Why it's wrong:** Inside `< >`, a comma separates *type parameters*. `Vec<&str, usize>` asks for a `Vec` with two parameters; the second is the unstable allocator, hence the `Allocator` / nightly error. A pair type needs its own `( )`.
- **The rule:** A `Vec` of pairs is `Vec<(A, B)>`. Commas inside `< >` mean "another type parameter".
- **Status:** 🔴 fresh

### 2026-11-27 - Treated an iterator like a list (frequency-top-n, ex 3)
- **What I wrote:** `println!("{:?}", split);` to see the words, `for word in text {` on a `&str`, and `let group: Vec<(&str, usize)> = count.into_iter();` without `.collect()`
- **Why it's wrong:** `split_whitespace()` and `into_iter()` return lazy iterators: they hand out items only when asked. Printing one shows its inner state, and assigning one to a `Vec` is E0308. A `&str` is not an iterator at all: you choose words / chars / bytes first.
- **The rule:** An iterator is not a collection. Ask it for items with `for` or `.collect()`.
- **Status:** 🔴 fresh

### 2026-11-27 - `for` names swapped and used before creation (frequency-top-n, ex 3)
- **What I wrote:** `for text in word { println!("{:?}", word) }` placed above `let split = text.split_whitespace();`
- **Why it's wrong:** The name after `in` must already exist; the name before `in` is new, made by the loop for each item. And Rust reads a body top to bottom, so `split` must exist before the loop (E0425).
- **The rule:** `for <new name> in <existing thing> { }`, and declare before use.
- **Status:** 🔴 fresh

### 2026-11-27 - Copied the anagram map type (frequency-top-n, ex 3)
- **What I wrote:** `let mut count: HashMap<Vec<char>, Vec<String>> = HashMap::new();` and `count.entry(word).or_default().push(word.to_string());`
- **Why it's wrong:** A map's key and value types follow the job. Anagram groups: sorted letters → list of words. Word count: word → number. Same copy-without-adapting pattern as 2026-11-18.
- **The rule:** Before writing a `HashMap` type, say aloud: "I look up ___ and keep ___ for it."
- **Status:** 🔴 fresh

### 2026-11-27 - Fixed a type error by changing the wrong side (frequency-top-n, ex 3)
- **What I wrote:** `let group: Vec<Vec<(&str, usize)>> = count.into_values().collect();` after E0277 said the items were `usize`
- **Why it's wrong:** The target type was correct; the *method* produced the wrong items (`into_values` = values only). Changing the type made a second error (E0308 on the return).
- **The rule:** When types mismatch, find which side is wrong before editing. The function signature is usually the fixed side.
- **Status:** 🔴 fresh

### 2026-11-27 - `.clone()` to silence E0382 (frequency-top-n, ex 3)
- **What I wrote:** `count.clone().into_iter().collect()` and commented out `println!("count{:?}", count);`. Predicted that printing `count` after `into_iter()` would print the map.
- **Why it's wrong:** `into_iter()` takes ownership of `count`, so a later use is E0382. The clone copied the whole map only to print it. Moving the `println!` above the `into_iter()` line fixed it with no copy.
- **The rule:** Look before you give away: reorder uses before the move instead of cloning (pitfalls #4).
- **Status:** 🔴 fresh

### 2026-11-27 - Compared whole tuples and chained after `sort_by` (frequency-top-n, ex 3)
- **What I wrote:** `group.sort_by(|a, b| b.cmp(a));`, then `|word, count| count.1.cmp(&word.1)`, then `group.sort_by(|a, b| b.1.cmp(&a.1)).truncate(&n);`
- **Why it's wrong:** Tuples compare field by field from the left, so `b.cmp(a)` sorted by word (Z–A). Closure inputs are two whole pairs, so `word`/`count` names mislead. `sort_by` returns `()`, so `.truncate` on it is E0599, and `truncate` takes `usize`, not `&usize`.
- **The rule:** Compare the field you mean (`.1`); name closure inputs for what they are; in-place `Vec` methods each get their own line.
- **Status:** 🔴 fresh

### 2026-11-30 - Used the wrong one of three names (pig-latin, ex 4)
- **What I wrote:** `let size = first.len_utf8();` (E0599 on `Option<char>`), then `let size = sentence.len_utf8();` (E0599 on `&str`), `let result = &c[size..];` and `format!("{c}-hay")`
- **Why it's wrong:** After the first error I swapped the names in every line, and did not ask what type each line needs. `first` is the box (`Option<char>`), `c` is the one letter (`char`), `sentence` is the full text (`&str`). `len_utf8()` exists only on a `char`; a slice works only on a `&str`.
- **The rule:** Before a fix, write the type and the value of each name for one input. Then ask what the line needs: a number, one letter, or text.
- **Status:** 🔴 fresh

### 2026-11-30 - Printed the result and did not hand it back (pig-latin, ex 4)
- **What I wrote:** Each branch ended with `println!("{:?}",result);` and the function ended with `String::new()`. When told "last line, no `;`", I removed the `;` from the `println!` lines.
- **Why it's wrong:** `println!` shows a value and gives `()`. The `String` was in the variable `result` and was dropped at the end of the block. The caller got the empty `String` from the last line. A `match` followed by more code is only a step, so its arms must give `()` (E0308).
- **The rule:** To hand back a value, the last line of the block is the value itself with no `;`. Each `if` branch and each `match` arm must give the same type.
- **Status:** 🔴 fresh

### 2026-11-30 - Lower-cased the full text to test one letter (pig-latin, ex 4)
- **What I wrote:** `let lower_sentence = sentence.to_ascii_lowercase();` and then used `lower_sentence` for the first letter, the slice, and the output
- **Why it's wrong:** The question was about one letter, but the change made a second full `String` and also changed the output (`Apple` gave `apple-hay`). The fix was `"aeiou".contains(c.to_ascii_lowercase())`.
- **The rule:** Change a copy of only the data that the question needs. Do not change data that goes to the output.
- **Status:** 🔴 fresh

### 2026-11-30 - Expected a one-word function to know words (pig-latin, ex 4)
- **What I wrote:** `pig_latin("first apple")` gave `irst apple-fay`, and I asked why the result was strange
- **Why it's wrong:** A space is a character like any other. `chars().next()` gives the first character of the full text, and the slice keeps everything after it. The parameter name `sentence` hid the fact that the code handles one word.
- **The rule:** A `&str` has no words until I cut it (`split_whitespace()`). Name a parameter for what the code handles.
- **Status:** 🔴 fresh
