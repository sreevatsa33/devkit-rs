
# Architecture

DEVKIT is a Rust-based command-line application for local developer-environment diagnostics.

## Core objectives

- Local-first execution.
- Deterministic diagnostic findings.
- Read-only inspection by default.
- Actionable recommendations.
- Structured output.
- Platform-aware behavior.

## Source organization

| File | Responsibility |
|---|---|
| `src/main.rs` | CLI entry point and command orchestration |
| `src/extended.rs` | Extended diagnostic functionality |
| `src/intelligence.rs` | Optional intelligence and explanation functionality |
| `src/npm_semver.rs` | npm semantic-version handling |
| `src/platform/` | Platform-specific implementation area |

## Diagnostic workflow

1. Parse CLI arguments.
2. Resolve the requested project or diagnostic target.
3. Collect available local evidence.
4. Evaluate diagnostic conditions.
5. Generate findings and recommendations.
6. Render human-readable or JSON output.

## Distribution architecture

- `packaging/linux/`: Linux installation resources.
- `packaging/macos/`: macOS installation resources.
- `packaging/windows/`: Windows installation resources.
- `scripts/`: release packaging and checksum utilities.
- `dist/`: generated platform release archives.

## Trust boundaries

Project files, dependency metadata and process information are untrusted inputs.

DEVKIT should avoid exposing secret values, modifying inspected projects or executing suggested remediation commands.
