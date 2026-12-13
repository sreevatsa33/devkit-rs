
# Security Policy

DEVKIT is designed as a local-first developer diagnostics toolkit.

## Reporting vulnerabilities

Do not disclose security vulnerabilities through public issues.

Please contact the repository maintainer privately through GitHub to coordinate responsible disclosure.

## Security principles

- Diagnostic execution should remain local by default.
- Project contents should not be transmitted without explicit user action.
- Secret values should not appear in diagnostic output.
- Inspected projects should not be modified automatically.
- Suggested remediation commands should never execute automatically.
- Project files and command output must be treated as untrusted input.

## Scope

Security reports involving:
- Arbitrary command execution
- Sensitive information exposure
- Unsafe filesystem access
- Dependency inspection
- Release packaging
- Installer behavior

are welcome.
