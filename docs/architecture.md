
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
| `src/platform/` | Reserved directories only |
| `src/baseline.rs` | Versioned warning snapshots and count comparisons |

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

## Evidence and identity

Diagnostics use root file markers and version commands on PATH. Git status
uses porcelain output with optional index writes and fsmonitor disabled.
Use trusted checkouts and tools. External programs can have their own hooks,
configuration and network behavior. DevKit has no telemetry. Its built-in
network probes target loopback. Ollama runs only on request.

Issue grouping uses category scores and warning counts. Scores indicate
review priority, without establishing causation or exploitability.
Baseline format 1 stores category and title normalized by removing whitespace
and lowercasing. Their colon-separated pair determines the finding ID.
A separate fingerprint covers normalized detail. Both use 64-bit FNV-1a
for comparison. They provide no authenticity guarantee. Check compares
counts per pair and consumes matching fingerprints once each.
See [baseline behavior](commands.md#baselines).

The npm audit compares root names and resolved versions in package-lock
formats 1–3. Only v2/v3 have precise root declarations. Ranges support
full versions, caret, tilde, comparator sets, alternatives and some partial
bounds. Unsupported ranges and unresolved peers are informational.
Local package checks test direct directory presence, skipping optional
packages and detected Plug’n’Play projects. They cannot verify package
contents, hoisted workspaces or intentionally omitted dev dependencies.
