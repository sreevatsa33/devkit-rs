
# Supported Platforms

## Published v0.0.1 archives

| Operating system | Architecture | Rust target |
|---|---|---|
| Linux | x86_64 | `x86_64-unknown-linux-gnu` |
| macOS | Intel | `x86_64-apple-darwin` |
| macOS | Apple Silicon | `aarch64-apple-darwin` |
| Windows | x86_64 | `x86_64-pc-windows-msvc` |

[Release assets](https://github.com/sreevatsa33/devkit-rs/releases/tag/v0.0.1)
use `devkit-0.0.1-<target>.tar.gz` (Windows uses `.zip`). All four
checksums and executable formats were checked. Only the Apple Silicon
archive was installed, launched and removed during this audit.

The 0.1.0 candidate is unpublished. Local build and runtime testing covered
Apple Silicon macOS. Linux, Intel macOS and Windows remain build targets
pending native validation of this revision. Script fixtures do not establish
runtime compatibility. Earlier master builds succeeded on those three
targets. The hosted Apple Silicon job failed to acquire a runner.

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
