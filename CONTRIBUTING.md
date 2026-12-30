# Contributing

Thanks for helping improve BloodUp.

## Development Setup
- Rust 1.88+ (2024 edition)
- Run checks before opening a pull request:
  ```sh
  cargo fmt --all -- --check
  cargo clippy --locked --workspace --all-targets -- -D warnings
  cargo test --locked --workspace
  ```

## Conventions
- Keep `unsafe_code = "forbid"` across the entire workspace.
- Keep source files focused and under 500 lines.
- Write unit tests for new parsers, extractors, diagnostics, and CLI paths.
- Keep commit messages lowercase, imperative, and concise.
- Use plain technical writing with no promotional fluff.
