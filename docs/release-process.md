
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

Push a version tag to GitHub:

```bash
git tag v0.0.1
git push origin v0.0.1
```

The release workflow validates the version, runs quality checks, builds the supported targets, packages the binaries, generates SHA-256 checksums, and creates a GitHub Release.

## After publishing

1. Inspect every uploaded archive.
2. Verify the SHA-256 checksums.
3. Test installation and uninstallation on supported operating systems.
4. Confirm the release notes and source links.
5. Record any known limitations.

Do not describe a platform as validated until its release artifact has been tested on that platform.
