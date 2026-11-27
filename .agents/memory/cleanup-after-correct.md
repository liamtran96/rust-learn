# Memory: do the cleanup after the code is correct

Recorded: 2026-11-27, at the end of `code/04-collections/frequency-top-n`.

## Fact

When Liam has typed the full solution and it is correct, he wants the agent to do the cleanup. He said: "after i type all the thing is correct help me clean up".

## Why

The learning is in writing the logic and reading the compiler errors. The cleanup is mechanical. In this session, he asked "do it for me" at the cleanup step.

## How to apply

1. Liam writes all the logic himself, as before. Do not do the cleanup before the code runs and gives the correct output.
2. When the code is correct, do the cleanup without asking first:
   - delete debug `println!` lines and commented-out code
   - put `main` back to the brief's example
   - run `cargo fmt`
   - run `cargo clippy -- -D warnings` and apply its fixes
   - run `cargo run` (and `cargo test` if the crate has tests) again
3. After the cleanup, tell Liam each change. Explain each Clippy finding in plain words, because Clippy findings are learning material.
