# Memory: show the syntax shape

Recorded: 2026-11-27, during `code/04-collections/frequency-top-n`.

## Fact

Liam is not familiar with Rust syntax yet. He said: "please rember that iam not familiar with the syntax of rust".

## Why

He understands the concept, but a hint in words only does not tell him how to type it. In this session, hints in words caused several failed tries in a row:

- `for text in word` (the two names in the `for` line were swapped)
- `group.sort_by(...).truncate(&n)` (a chain after a method that returns `()`, and `&` on a `usize`)
- a closure `|word, count|` where both inputs were whole pairs

A short example with different data worked at once: the `people.sort_by(|a, b| b.1.cmp(&a.1))` example.

## How to apply

1. When a step needs syntax that Liam has not typed before, show the shape of that syntax.
2. Use a different example: other variable names and other data. Do not show the line for his own exercise.
3. Label each part of the example (name, method, input, `;`).
4. Give one small step in each message.
5. Liam still types the line for his own code. The rule "do not write his solution" stays.
