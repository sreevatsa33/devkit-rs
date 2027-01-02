
# Supported Platforms

## Published v0.1.0 archives

| Operating system | Architecture | Rust target |
|---|---|---|
| Linux | x86_64 | `x86_64-unknown-linux-gnu` |
| macOS | Intel | `x86_64-apple-darwin` |
| macOS | Apple Silicon | `aarch64-apple-darwin` |
| Windows | x86_64 | `x86_64-pc-windows-msvc` |

[Release assets](https://github.com/sreevatsa33/devkit-rs/releases/tag/v0.1.0)
use `devkit-0.1.0-<target>.tar.gz` (Windows uses `.zip`).

The 0.1.0 code passed native CLI smoke tests on Linux x86_64, Intel macOS
and Windows x64 in CI. Apple Silicon macOS was tested locally, including
archive installation and removal. Installer fixtures alone do not establish
end-to-end installation on other platforms.

## Support policy

A configured build target does not automatically mean that the platform is fully supported.

A platform must pass:

- Successful compilation.
- CLI execution.
- Diagnostic functionality checks.
- Installation checks.
- Uninstallation checks.

## Not included in the initial release

- Linux ARM64.
- Windows ARM64.
- Native `.deb` and `.rpm` packages.
- macOS notarization.
- Windows code signing.
- Native MSI installers.

These may be considered for future releases.
