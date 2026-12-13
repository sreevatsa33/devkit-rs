
# Troubleshooting

## `devkit: command not found`

Check whether the installation directory exists and is included in PATH.

Linux/macOS:

```bash
echo "$PATH"
ls -la "$HOME/.local/bin"
```

Windows:

```powershell
$env:Path -split ';'
Get-ChildItem "$HOME\.local\bin"
```

## Permission denied

On Linux/macOS, ensure the installer and binary are executable:

```bash
chmod +x install.sh
chmod +x devkit
```

## Build failures

Check your Rust installation:

```bash
rustc --version
cargo --version
```

Update the stable toolchain:

```bash
rustup update stable
```

## Reporting an issue

Include:

- DEVKIT version.
- Operating system.
- CPU architecture.
- Command executed.
- Relevant error output.

Remove secrets, tokens and private project information before sharing logs.
