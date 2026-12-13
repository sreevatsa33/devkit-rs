
# Installation

DEVKIT is a local-first developer diagnostics toolkit.

## Release downloads

Download the archive matching your operating system and architecture from the GitHub Releases page.

Available release targets planned for V0.0.1:

| Platform | Architecture | Format |
|---|---|---|
| Linux | x86_64 | `.tar.gz` |
| macOS | Intel x86_64 | `.tar.gz` |
| macOS | Apple Silicon ARM64 | `.tar.gz` |
| Windows | x86_64 | `.zip` |

## Linux

1. Download and extract the Linux archive.
2. Open a terminal in the extracted directory.
3. Run:

```bash
chmod +x install.sh
./install.sh
```

## macOS

1. Download and extract the macOS archive.
2. Open Terminal in the extracted directory.
3. Run:

```bash
chmod +x install.sh
./install.sh
```

## Windows

1. Download and extract the Windows archive.
2. Open PowerShell in the extracted directory.
3. Run:

```powershell
Set-ExecutionPolicy -Scope Process Bypass
.\install.ps1
```

## Installation directories

By default, installers use:

- Linux: `~/.local/bin`
- macOS: `~/.local/bin`
- Windows: `%USERPROFILE%\.local\bin`

Linux and macOS users may need to add the installation directory to PATH.

## Build from source

Requirements:
- Rust stable
- Cargo

```bash
git clone https://github.com/sreevatsarajesh/devkit-rs.git
cd devkit-rs
cargo build --release
```

Release availability and platform compatibility must be confirmed against the published release.
