
# Command Reference

DEVKIT is a local-first developer diagnostics CLI.

## General help

```bash
devkit --help
```

## Project diagnostics

Inspect a project directory:

```bash
devkit diagnose --path /path/to/project
```

Use the current directory:

```bash
devkit diagnose --path .
```

Request machine-readable output where supported:

```bash
devkit diagnose --path . --json
```

## Port diagnostics

Inspect local development ports:

```bash
devkit ports
```

## Build from source

```bash
cargo build --release
```

## Run tests

```bash
cargo test
```

## Design guarantees

DEVKIT is designed to provide diagnostic information without silently changing the inspected project.

It must not:
- Modify project files during diagnostics.
- Install or remove project dependencies.
- Automatically terminate processes.
- Execute remediation commands without explicit user action.
- Expose secret values in diagnostic output.

## Command availability

This document describes the initial command interface. Options and behavior must match the actual CLI implementation. Run `devkit --help` for the authoritative interface of the installed build.
