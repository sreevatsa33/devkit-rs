<p align="center">
  <img src="assets/icons/devkit-mark.svg" width="120" alt="DEVKIT logo">
</p>

<h1 align="center">DEVKIT</h1>

<p align="center">
  A local-first developer diagnostics toolkit.
</p>

# DEVKIT

**A local-first developer diagnostics toolkit.**

DEVKIT is a command-line utility for inspecting development environments, identifying common project issues, and organizing diagnostic findings into actionable reports.

It brings project configuration checks, npm dependency analysis, runtime detection, Git diagnostics, local TCP port inspection, and optional local AI explanations into one CLI.

## Features

- **Project diagnostics** — inspect project structure and common development configuration.
- **npm dependency analysis** — examine declared dependencies, npm lockfile consistency, installed packages, and Node.js engine requirements.
- **Runtime detection** — identify available development runtimes and report missing or incompatible tools.
- **Configuration checks** — inspect TypeScript configuration, Docker availability, Git ignore configuration, and other common project settings.
- **Security-oriented checks** — identify environment files tracked by Git without reading their contents.
- **Git diagnostics** — report repository state and working-tree changes.
- **Port diagnostics** — inspect local TCP port availability and identify reachable local listeners.
- **Structured output** — generate JSON diagnostic reports.
- **Issue prioritization** — group warnings into categorized issues with priority scores and suggested actions.
- **Optional local AI explanations** — use Ollama to explain diagnostic findings without sending project diagnostic context to a hosted AI API.
- **Read-only project inspection** — diagnostics do not automatically modify inspected project files or execute suggested remediation commands.

## Commands

### General

```bash
devkit --help
devkit --version
```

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

Request a local AI explanation:

```bash
devkit diagnose --path ./my-project --ai
```

Choose an Ollama model:

```bash
devkit diagnose --path ./my-project --ai --model qwen2.5:3b
```

When a dependency is missing from the npm lockfile or appears only in its root dependencies, `--ai` uses the warning details and recommendations directly. For other warnings, install Ollama in PATH and make sure the selected model is available locally.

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

## Installation

DEVKIT provides platform-specific packaging and installation scripts.

The initial release targets:

- Linux x86_64 (GNU)
- macOS Intel (x86_64)
- macOS Apple Silicon (ARM64)
- Windows x86_64 (MSVC)

Download the archive matching your operating system and architecture from the GitHub Releases page when a release is published.

Extract the archive and run the included installer.

On Linux and macOS:

```bash
./install.sh
```

To uninstall:

```bash
./uninstall.sh
```

On Windows PowerShell:

```powershell
.\install.ps1
```

To uninstall:

```powershell
.\uninstall.ps1
```

The installer places the executable in the configured installation directory. The default is `~/.local/bin` on Unix-like systems and the corresponding `.local\bin` directory under the Windows user profile.

The `DEVKIT_INSTALL_DIR` environment variable can override the installation directory.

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

## Building from Source

DEVKIT is written in Rust.

Requirements:

- Rust stable toolchain
- Cargo

Clone the repository:

```bash
git clone https://github.com/sreevatsarajesh/devkit-rs.git
cd devkit-rs
```

Build:

```bash
cargo build --release
```

Run:

```bash
cargo run -- --help
```

Run the test suite:

```bash
cargo test --all-targets --all-features
```

## Project Structure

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

## Design Principles

1. Local-first execution.
2. Diagnostic findings backed by observable evidence.
3. Read-only inspection of project files.
4. No automatic remediation or destructive actions.
5. Avoid reading or exposing secret values.
6. Explicit reporting of unavailable or unsupported checks.
7. Recommendations remain separate from execution.

## Release Status

**Current version target: 0.0.1**

DEVKIT is undergoing initial release validation.

The native macOS Apple Silicon build, release archive, installation, uninstallation, and local Python packaging tests have been verified.

Linux, macOS Intel, and Windows release validation remains part of the initial release process.

Official release packages will be published through GitHub Releases after cross-platform validation.

## Author

Created and maintained by **Sreevatsa Rajesh**.

Original repository: [sreevatsarajesh/devkit-rs](https://github.com/sreevatsarajesh/devkit-rs).

## License

DEVKIT is licensed under the GNU Affero General Public License v3.0 or later (**AGPL-3.0-or-later**).

Copyright (C) 2026 Sreevatsa Rajesh.

See [LICENSE](LICENSE) for the full license text.

If you redistribute or modify DEVKIT, please comply with the AGPL-3.0-or-later terms and preserve the original copyright and attribution notices.