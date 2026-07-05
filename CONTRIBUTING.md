# Contributing to PocketDB

Thanks for your interest in contributing! Here's how to get started.

## Getting Started

1. Fork the repository
2. Clone your fork
3. Create a new branch for your feature or fix
4. Make your changes
5. Submit a pull request

## Development Setup

```bash
# Clone the repo
git clone https://github.com/<your-username>/PocketDB.git
cd PocketDB

# Build
cargo build

# Run tests
cargo test

# Run clippy
cargo clippy --all-targets

# Format code
cargo fmt
```

## Requirements

- Rust edition 2024 (requires Rust 1.85+)
- Zero compiler warnings
- All tests must pass
- Code must be formatted with `cargo fmt`

## Code Standards

- `#![forbid(unsafe_code)]` — no unsafe code allowed
- `#![deny(missing_docs, dead_code)]` — all public items must have docstrings
- Use `parking_lot` for synchronization primitives
- Keep dependencies minimal and justified

## Pull Requests

- Keep changes focused and atomic
- Add tests for new functionality
- Update documentation if needed
- Ensure `cargo clippy` and `cargo fmt` pass
- Write clear commit messages

## Reporting Issues

- Use the issue templates provided
- Include minimal reproduction code
- Mention your Rust version and OS

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
