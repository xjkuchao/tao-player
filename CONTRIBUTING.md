# Contributing to Tao Player

Thank you for your interest in contributing to Tao Player!

[Click here for the Chinese version (中文版)](CONTRIBUTING_CN.md)

## How to Contribute

1.  **Fork the repository** on GitHub.
2.  **Clone your fork** locally.
3.  **Create a branch** for your changes.
4.  **Make your changes** and commit them.
    - Please follow the coding style (Rustfmt for Rust, ESLint/Prettier for TypeScript).
    - Add tests for new features or bug fixes.
5.  **Push your branch** to your fork.
6.  **Open a Pull Request** (PR) against the `main` branch of the original repository.

## Pre-Commit Checklist

Before submitting a PR, please ensure:

```bash
# Rust
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets --no-fail-fast

# Frontend
bun run build
```

## Reporting Issues

If you find a bug or have a feature request, please open an issue on GitHub.

## Development Process

- This project is developed with heavy AI assistance (Claude, Gemini, Codex, etc.).
- Human supervision is required for all AI-generated code.
- The multimedia engine is provided by the [Tao](../tao) project; player-specific features belong in this repository.

## Contact

For any questions, please contact **xjkuchao@gmail.com** (Subject: Tao Player).
