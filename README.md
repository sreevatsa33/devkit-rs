# DevKit

DevKit is a Rust CLI for debugging local project setup. Run it after a
clone, when a build works on one machine but fails on another, or before
starting a development server. It reports what it found, groups warnings
by category and suggests actions. You decide what to run.

The most detailed checks are for Node.js projects. DevKit compares direct
dependencies with npm lockfile records, looks for missing local packages
and checks the installed Node version against supported engine ranges.
It also detects Rust, Python, Go, Java, .NET, PHP and Ruby projects using
root files and checks for relevant tools on PATH.

## Install and try it

**This README describes the unreleased 0.1.0 source.** Use stable Rust and
Cargo, with Cargo's bin directory on PATH.

```bash
git clone https://github.com/sreevatsa33/devkit-rs.git
cd devkit-rs
cargo install --path . --locked
devkit diagnose
devkit ports --port 5000 --port 5173
```

Example from a macOS run

```text
DEVKIT PORT DIAGNOSTICS
5000  IN USE OR UNAVAILABLE
5173  AVAILABLE
```

`ports` checks IPv4 loopback connectivity and bind availability. Results
can change immediately. `diagnose` separately probes common IPv4 and IPv6
loopback listeners. A port number alone cannot identify a service.

Remove a Cargo installation with `cargo uninstall devkit-cli`.

[Published v0.0.1 binaries](https://github.com/sreevatsa33/devkit-rs/releases/tag/v0.0.1)
cover Linux x86_64 GNU, Intel and Apple Silicon macOS, and Windows x64 MSVC.
They predate baselines and later diagnostic fixes. The current source was
run on Apple Silicon macOS. See [installation](docs/installation.md) and
[platform validation](docs/supported-platforms.md) for checksums and test scope.

## Project reports and CI

```bash
devkit diagnose --path ./my-project --json
devkit ports --json
```

Diagnostic JSON includes individual findings, grouped issues and suggested
actions. A completed scan exits successfully even with warnings. To gate
CI on increases in warning counts, run these from the project root.

```bash
# Once locally, then review and commit .devkit-baseline.json
devkit baseline update

# In CI, after setting up the same runtimes and dependencies
devkit baseline check
```

Check leaves the file unchanged and exits 2 for regressions or baseline
errors. It compares counts per category and title. Changed details at the
same count pass, even when a grouped warning covers more packages.
Ordinary working-tree changes remain visible in reports and are excluded
from baselines. Run update again to accept a reviewed change or record
fewer warnings. See the [command reference](docs/commands.md).

## Optional explanations

```bash
ollama list
devkit diagnose --ai --model qwen2.5:3b
```

Use an installed model and a trusted local Ollama endpoint. Standard checks
run independently of AI. For certain npm discrepancies DevKit explains
the evidence directly. Otherwise it can send warning details to Ollama.
Model responses may be incorrect. An AI error preserves the report and
exits 1. DevKit never applies recommendations automatically.

## Limits and privacy

- Checks focus on one directory. npm range support is partial. Workspace
  layouts and production-only installs can affect local package checks.
- TypeScript checks read strict JSON and look for explicit `strict: false`.
  Inherited settings and JSONC are unresolved. Docker checks test CLI
  availability. Git ignore checks test file presence.
- Git checks flag selected tracked environment filenames without scanning
  their values. Templates are excluded. This cannot distinguish placeholders
  from credentials or establish that a repository is secret-free.
- Use trusted project checkouts and PATH tools. Reports can include local
  paths, package names, runtime versions and process details. Review them
  before sharing. DevKit has no telemetry.

## Development

```bash
cargo build --release
cargo fmt --all -- --check
cargo test --all-targets --all-features
cargo clippy --all-targets --all-features -- -D warnings
python3 -m unittest discover -s tests -v
cargo deny check
```

Tests require Git and permission to open local sockets. Install cargo-deny
with `cargo install cargo-deny --locked`. Windows installer tests run via
`./tests/test_windows_installers.ps1` in PowerShell.

See [architecture](docs/architecture.md), [troubleshooting](docs/troubleshooting.md),
[release process](docs/release-process.md) and [changelog](CHANGELOG.md).
Discuss changes first under the [contribution guidelines](https://github.com/sreevatsa33/devkit-rs/blob/master/CONTRIBUTING.md).
Report [security issues](https://github.com/sreevatsa33/devkit-rs/blob/master/SECURITY.md) privately.

Copyright © 2026 Sreevatsa Rajesh. Licensed under [AGPL-3.0-or-later](LICENSE).
