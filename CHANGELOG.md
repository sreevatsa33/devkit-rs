
# Changelog

All notable changes to DEVKIT are documented here.

## [0.1.0](https://github.com/sreevatsa33/devkit-rs/releases/tag/v0.1.0) - 2027-01-02

- Add versioned warning baselines with Clap help, explicit update and read-only
  CI checks. Ordinary dirty-tree warnings are excluded from comparisons.
- Preserve npm mismatch direction in explanations and sanitize Ollama output.
  Check installed models first and preserve reports on AI errors.
- Expand tracked environment names and IPv6 listener diagnostics. Check
  reachable IPv4 listeners before declaring a port available.
- Handle malformed npm metadata, optional packages, partial Node engine
  bounds and unsupported TypeScript syntax more conservatively.
- Avoid printing unsupported dependency URLs and reject nonregular config files.
- Harden installer destinations and add native CLI smoke checks.

## [0.0.1](https://github.com/sreevatsa33/devkit-rs/releases/tag/v0.0.1) - 2026-12-14

### Added
- Initial public release of DEVKIT.
- Rust-based developer diagnostics CLI.
- Project configuration diagnostics.
- Dependency and lockfile inspection.
- Local TCP port diagnostics.
- Git working-tree diagnostics.
- Structured JSON output.
- Optional local AI explanations.
- Linux, macOS and Windows release infrastructure.
- Platform-specific installation and removal scripts.
- Automated CI and release workflows.

### Security
- Local-first diagnostic execution.
- Read-only inspection by default.
- No automatic remediation.
- No automatic execution of suggested commands.

### Release notes
Platform compatibility and distribution packages remain subject to validation.
