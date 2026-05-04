# Contributing

Thanks for considering a contribution.

## Scope

This repo is intentionally small and dependency-light. Contributions should:
- keep examples runnable via `cargo run --release --example <name>`
- avoid adding heavy dependencies unless they materially improve the lesson
- keep docs precise (don’t claim “real HTTP/QPS” unless we actually measure it)

## Local checks

- Build everything: `cargo build --release --examples`
- Format: `cargo fmt`

## Style

- Prefer clear file names over numbered prefixes.
- Prefer “what this measures / what it doesn’t” explanations over big benchmark numbers.

