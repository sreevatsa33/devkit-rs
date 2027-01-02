
$ErrorActionPreference = "Stop"

$SourceDir = $PSScriptRoot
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

$Binary = Join-Path $SourceDir "devkit.exe"
$Destination = Join-Path $InstallDir "devkit.exe"
$TemporaryBinary = Join-Path $InstallDir ([IO.Path]::GetRandomFileName())

if (!(Test-Path -LiteralPath $Binary -PathType Leaf)) {
    throw "DEVKIT binary not found: $Binary"
}

if ($InstallDir.Contains(';') -or (Test-Path -LiteralPath $Destination -PathType Container)) {
    throw "Invalid installation destination."
}

New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null

try {
    Copy-Item -LiteralPath $Binary -Destination $TemporaryBinary -Force
    Move-Item -LiteralPath $TemporaryBinary -Destination $Destination -Force
} finally {
    if (Test-Path -LiteralPath $TemporaryBinary) {
        Remove-Item -LiteralPath $TemporaryBinary -Force
    }
}

$UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
$Entries = @($UserPath -split ";" | Where-Object { ![string]::IsNullOrWhiteSpace($_) })
$NormalizedInstallDir = $InstallDir.TrimEnd('\', '/')
$PathExists = $false

foreach ($Entry in $Entries) {
    $NormalizedEntry = $Entry.Trim().Trim('"').TrimEnd('\', '/')
    if ($NormalizedEntry -ieq $NormalizedInstallDir) {
        $PathExists = $true
        break
    }
}

if (!$PathExists) {
    $NewEntries = @($Entries) + $InstallDir
    $NewPath = $NewEntries -join ";"
    [Environment]::SetEnvironmentVariable("Path", $NewPath, "User")
}

$ProcessEntries = @($env:Path -split ";" | Where-Object { ![string]::IsNullOrWhiteSpace($_) })
$ProcessPathExists = $false

foreach ($Entry in $ProcessEntries) {
    $NormalizedEntry = $Entry.Trim().Trim('"').TrimEnd('\', '/')
    if ($NormalizedEntry -ieq $NormalizedInstallDir) {
        $ProcessPathExists = $true
        break
    }
}

if (!$ProcessPathExists) {
    $env:Path = (@($ProcessEntries) + $InstallDir) -join ";"
}

Write-Host "DEVKIT installed successfully."
Write-Host "Location: $Destination"
Write-Host "Open a new terminal if DEVKIT is not immediately available."
