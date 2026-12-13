
# Contributing to DEVKIT

Thank you for your interest in contributing to DEVKIT.

## Development setup

Requirements:
- Rust stable toolchain
- Cargo
- Git

Clone the repository:

```bash
git clone https://github.com/sreevatsarajesh/devkit-rs.git
cd devkit-rs
cargo build
```

## Before submitting changes

Run:

```bash
cargo fmt --all -- --check
cargo test --all-targets --all-features
cargo clippy --all-targets --all-features -- -D warnings
```

## Contribution guidelines

- Keep diagnostic results deterministic.
- Prefer read-only inspection.
- Never expose secret values.
- Do not automatically modify inspected projects.
- Do not execute remediation commands automatically.
- Add tests for behavioral changes.
- Document platform-specific behavior.
- Keep documentation consistent with actual CLI behavior.

## Pull requests

Use focused changes, descriptive commit messages and clear explanations.

Include relevant test results when submitting a pull request.
