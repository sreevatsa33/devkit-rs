
$ErrorActionPreference = "Stop"

$InstallDir = if (![string]::IsNullOrWhiteSpace($env:DEVKIT_INSTALL_DIR)) {
    $env:DEVKIT_INSTALL_DIR
} else {
    Join-Path $HOME ".local\bin"
}

$InstallDir = [System.IO.Path]::GetFullPath($InstallDir)
$Root = [System.IO.Path]::GetPathRoot($InstallDir)

if ($InstallDir.TrimEnd('\', '/') -eq $Root.TrimEnd('\', '/')) {
    throw "Invalid installation directory: $InstallDir"
}

$Binary = Join-Path $InstallDir "devkit.exe"

if (Test-Path -LiteralPath $Binary -PathType Leaf) {
    Remove-Item -LiteralPath $Binary -Force
    Write-Host "DEVKIT removed from $InstallDir."
} else {
    Write-Host "DEVKIT installation not found."
}

Write-Host "The PATH entry was preserved. Remove it manually if you no longer need it."
