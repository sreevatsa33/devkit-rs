
# Supported Platforms

## Planned V0.0.1 release targets

| Operating system | Architecture | Rust target |
|---|---|---|
| Linux | x86_64 | `x86_64-unknown-linux-gnu` |
| macOS | Intel | `x86_64-apple-darwin` |
| macOS | Apple Silicon | `aarch64-apple-darwin` |
| Windows | x86_64 | `x86_64-pc-windows-msvc` |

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
