 <p align="center">
  <img src="assets/icons/devkit-mark.svg" width="120" alt="DEVKIT logo">
</p>

<h1 align="center">DEVKIT</h1>

<p align="center">
  A local-first developer diagnostics toolkit.
</p>

DEVKIT is a command-line tool for inspecting development environments, finding common project issues, and turning diagnostic findings into actionable reports.

It brings project configuration checks, npm dependency analysis, runtime detection, Git diagnostics, local TCP port inspection, and optional local AI explanations into one CLI.

## Features

- **Project diagnostics** — inspect project structure and common development configuration.
- **npm dependency analysis** — check declared dependencies, lockfile consistency, installed packages, and Node.js engine requirements.
- **Runtime detection** — identify available development runtimes and report missing or incompatible tools.
- **Configuration checks** — inspect TypeScript configuration, Docker availability, Git ignore configuration, and other common project settings.
- **Security-oriented checks** — identify environment files tracked by Git without reading their contents.
- **Git diagnostics** — report repository state and working-tree changes.
- **Port diagnostics** — inspect local TCP port availability and identify reachable local listeners.
- **Structured output** — generate JSON diagnostic reports.
- **Issue prioritization** — group warnings into categorized issues with priority scores and suggested actions.
- **Optional local AI explanations** — use Ollama to explain findings locally; AI explanations are optional and are not required for deterministic diagnostics.
- **Read-only inspection** — diagnostics do not automatically modify inspected project files or execute suggested remediation commands.

## Quick start

DEVKIT requires no AI service for its standard diagnostics.

After installing it, run:

```bash
devkit diagnose
```

Inspect a specific project:

```bash
devkit diagnose --path ./my-project
```

Generate a machine-readable report:

```bash
devkit diagnose --path ./my-project --json
```

Inspect common development ports:

```bash
devkit ports
```

See all available commands and options:

```bash
devkit --help
```

## Installation

### Install from source

DEVKIT is written in Rust. You need the stable Rust toolchain and Cargo.

Clone the repository:

```bash
git clone https://github.com/sreevatsa33/devkit-rs.git
cd devkit-rs
```

Install the CLI:

```bash
cargo install --path .
```

Make sure Cargo's binary directory is on your `PATH` (normally `~/.cargo/bin` on Linux and macOS, and `%USERPROFILE%\.cargo\bin` on Windows). Then run:

```bash
devkit --help
devkit diagnose
```

To build without installing:

```bash
cargo build --release
```

The executable will be available at `target/release/devkit` (or `target\release\devkit.exe` on Windows).

To uninstall a source-installed copy:

```bash
cargo uninstall devkit-cli
```

### Prebuilt releases

Prebuilt archives will be listed on the [GitHub Releases page](https://github.com/sreevatsa33/devkit-rs/releases) as they become available. Check the release notes and attached assets for the supported operating systems and architectures before downloading.

The initial packaging targets are:

- Linux x86_64 (GNU)
- macOS Intel (x86_64)
- macOS Apple Silicon (ARM64)
- Windows x86_64 (MSVC)

Do not assume an archive is available for a platform unless it is attached to a published release.

## Commands

### Project diagnostics

Inspect the current directory:

```bash
devkit diagnose
```

Inspect a specific project:

```bash
devkit diagnose --path ./my-project
```

Generate JSON output:

```bash
devkit diagnose --path ./my-project --json
```

### Optional local AI explanations

DEVKIT can use [Ollama](https://ollama.com/) to provide explanations of diagnostic findings. The regular diagnostic commands do not require Ollama.

Request an explanation:

```bash
devkit diagnose --path ./my-project --ai
```

Choose a model that is already available in your local Ollama installation:

```bash
devkit diagnose --path ./my-project --ai --model qwen2.5:3b
```

The selected model must be available locally. AI explanations are supplementary: diagnostic findings come from DEVKIT's checks, not from the language model.

### Port diagnostics

Inspect the default development ports:

```bash
devkit ports
```

Inspect specific ports:

```bash
devkit ports --port 3000
devkit ports --port 3000 --port 5173
```

Generate JSON output:

```bash
devkit ports --json
```

Port checks use local TCP connections. A reachable port does not establish the identity or application protocol of the service using it.

## Documentation

| Document | Description |
|---|---|
| [Installation](docs/installation.md) | Installation and setup |
| [Commands](docs/commands.md) | CLI command reference |
| [Supported Platforms](docs/supported-platforms.md) | Platform compatibility |
| [Architecture](docs/architecture.md) | Internal architecture |
| [Troubleshooting](docs/troubleshooting.md) | Common problems |
| [Changelog](CHANGELOG.md) | Release history |
| [Contributing](CONTRIBUTING.md) | Contribution guidelines |
| [Security](SECURITY.md) | Security policy |

## Building and testing

Build the project:

```bash
cargo build --release
```

Run the Rust test suite:

```bash
cargo test --all-targets --all-features
```

Run formatting and lint checks:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
```

The repository's CI workflow also runs the Python tests, dependency audit, Windows installer tests, and platform build jobs.

## Project structure

```text
devkit-rs/
├── .github/
│   └── workflows/
├── assets/
├── docs/
├── packaging/
│   ├── linux/
│   ├── macos/
│   └── windows/
├── scripts/
├── src/
└── tests/
```

## Design principles

1. **Local-first execution** — standard diagnostics run locally.
2. **Evidence-backed findings** — report issues based on observable project state.
3. **Read-only inspection** — do not modify the inspected project automatically.
4. **No automatic remediation** — recommendations are separate from execution.
5. **Secret-conscious checks** — avoid reading or exposing secret values.
6. **Explicit uncertainty** — report unavailable or unsupported checks rather than guessing.
7. **Optional AI** — language-model explanations supplement deterministic checks; they do not replace them.

## Project status

DEVKIT is at an early release stage (version target: `0.0.1`). The native macOS Apple Silicon build, release archive, installation, uninstallation, and local Python packaging tests have been verified. Linux, macOS Intel, and Windows release validation remains in progress.

Check the [GitHub Releases page](https://github.com/sreevatsa33/devkit-rs/releases) for published binaries and platform-specific availability. Until an appropriate prebuilt archive is published, install from source using the instructions above.

## Author

Created and maintained by **Sreevatsa Rajesh**.

Repository: [sreevatsa33/devkit-rs](https://github.com/sreevatsa33/devkit-rs).

## License

DEVKIT is licensed under the GNU Affero General Public License v3.0 or later (**AGPL-3.0-or-later**).

Copyright (C) 2026 Sreevatsa Rajesh.

See [LICENSE](LICENSE) for the full license text.

If you redistribute or modify DEVKIT, comply with the AGPL-3.0-or-later terms and preserve the original copyright and attribution notices.
