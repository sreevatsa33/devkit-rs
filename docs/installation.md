# Installation

## Current source

Use current stable Rust and Cargo (edition 2024).

```bash
git clone https://github.com/sreevatsa33/devkit-rs.git
cd devkit-rs
cargo install --path . --locked
devkit --version
devkit --help
```

Cargo installs the **devkit** executable from the **devkit-cli** package.
Add Cargo's bin directory to PATH (normally ~/.cargo/bin or
%USERPROFILE%\.cargo\bin). Remove it with `cargo uninstall devkit-cli`.
For a standalone build use `cargo build --release --locked` and run
`target/release/devkit` or `target\release\devkit.exe`.

## Published archives

Download the [v0.0.1 archive and SHA256SUMS](https://github.com/sreevatsa33/devkit-rs/releases/tag/v0.0.1).
This older release lacks baselines. Use [the target table](supported-platforms.md)
to choose the archive yourself. Installers copy the supplied binary without
detecting architecture or checking its hash. Verify before extracting.
Checksums from the same release detect corruption, but provide no independent
signature. Use a trusted directory and a normal user account.

### Linux and macOS

Run `uname -m`. Linux x86_64 uses x86_64-unknown-linux-gnu,
Intel macOS uses x86_64-apple-darwin and native arm64 macOS uses
aarch64-apple-darwin. Example for native Apple Silicon in a clean download directory
with one archive and SHA256SUMS (replace the target as needed).

```bash
archive=devkit-0.0.1-aarch64-apple-darwin.tar.gz
grep -F "  $archive" SHA256SUMS | shasum -a 256 -c - &&
  tar -xzf "$archive"
cd "${archive%.tar.gz}"
bash install.sh
export PATH="$HOME/.local/bin:$PATH"
devkit --version
```

Linux can use `sha256sum -c -` in place of `shasum -a 256 -c -`.
Persist the export in your shell profile if needed. From the same extracted
directory run `bash uninstall.sh` to remove the executable.

### Windows x64

In PowerShell compare the two hashes before continuing.

```powershell
$archive = 'devkit-0.0.1-x86_64-pc-windows-msvc.zip'
$expected = (Select-String -Path SHA256SUMS -SimpleMatch "  $archive").Line
if ($expected -ne "$((Get-FileHash $archive -Algorithm SHA256).Hash)  $archive") { throw 'Checksum mismatch' }
Expand-Archive $archive -DestinationPath .\devkit-download
Set-Location .\devkit-download\devkit-0.0.1-x86_64-pc-windows-msvc
.\install.ps1
devkit --version
```

Follow your organization's script execution policy. The installer adds
%USERPROFILE%\.local\bin to user and current PATH. Open a new terminal if needed.
Run `.\uninstall.ps1` to remove devkit.exe. PATH is preserved.

### Existing installations

Archive scripts default to ~/.local/bin. Set DEVKIT_INSTALL_DIR to an
absolute private directory before both installation and removal to override it.
An existing same-named executable may be replaced or removed without prompting.
Check `command -v devkit` or `Get-Command devkit` for competing copies.
