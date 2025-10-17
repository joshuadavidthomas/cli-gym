# Agent Guidelines for cli-gym

## Project Overview
cli-gym is a Rust REPL for practicing CLI tool usage. Currently implements an interactive ripgrep (rg) REPL with working directory management and command history.

## Build/Test Commands
- Build: `cargo build`
- Check: `cargo check`
- Format: `cargo fmt`
- Lint: `cargo clippy`
- Test: `cargo test` (no tests currently in codebase)

**Note:** DO NOT use `cargo run` - it opens an interactive REPL that requires user input and will not exit automatically.

## Code Style
- **Language**: Rust 2024 edition
- **Imports**: Use `use` statements grouped by: std library, external crates, local modules (see repl.rs:1-8)
- **Error Handling**: Use `anyhow::Result` and `anyhow::Context` for error propagation; provide descriptive error messages
- **Naming**: snake_case for functions/variables, PascalCase for types/structs/traits
- **Types**: Explicit types for struct fields and public APIs; use trait objects when needed (see Tool trait)
- **Comments**: Inline comments for clarity when logic is non-obvious; no doc comments currently used
- **Formatting**: Standard rustfmt (4-space indents)
- **String Handling**: Use `&str` for borrowed strings, `String` for owned; prefer `format!()` for string building
- **Patterns**: Use `?` operator for error propagation; prefer `if let`/`match` for Option/Result handling
- **Dependencies**: Currently uses anyhow, dirs, rustyline, shlex, which - check Cargo.toml before adding new deps
