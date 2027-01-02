
# Release Process

This document describes how to prepare and publish a DEVKIT release.

## Before a release

1. Confirm the intended version in `Cargo.toml`.
2. Update `CHANGELOG.md`.
3. Verify the README and command reference against the current CLI.
4. Run formatting, tests, and Clippy locally.
5. Verify that the packaging scripts work for each supported target.
6. Review dependency licenses and security advisories.
7. Confirm that the release contains the correct license and attribution.

## Versioning

DEVKIT uses semantic versioning.

Release tags use the format:

```text
vMAJOR.MINOR.PATCH
```

The tag version must match the package version in `Cargo.toml`.

## Publishing

Only after approval, date the changelog, update publication status and
confirm the reviewed release commit has passed CI. Run the following
from that clean commit for 0.1.0. Pushing the tag triggers publication.

For a local rehearsal before tagging, use a fresh checkout with Python 3.11+
and the native Rust target. Example for Apple Silicon

```bash
cargo build --locked --release --target aarch64-apple-darwin
python3 scripts/package_release.py --target aarch64-apple-darwin --platform macos --version 0.1.0
python3 scripts/generate_checksums.py dist/macos
(cd dist/macos && shasum -a 256 -c SHA256SUMS)
```

Repeat for each [target](supported-platforms.md) on its host. Test the
extracted installers in isolated directories. Verify the executable version,
JSON, baseline checks and removal. Use a separate empty directory to collect
only the four archives for a combined checksum rehearsal.

### Approved publication

```bash
git tag v0.1.0
git push origin v0.1.0
```

The release workflow validates the version, runs quality checks, builds the supported targets, packages the binaries, generates SHA-256 checksums, and creates a GitHub Release.

## After publishing

1. Inspect every uploaded archive.
2. Verify the SHA-256 checksums.
3. Test installation and uninstallation on supported operating systems.
4. Confirm the release notes and source links.
5. Record any known limitations.

Do not describe a platform as validated until its release artifact has been tested on that platform.
