
$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$OriginalUserPath = [Environment]::GetEnvironmentVariable("Path", "User")
$OriginalProcessPath = $env:Path
$TempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ([Guid]::NewGuid().ToString())
$Passed = 0

function Assert-Condition {
    param(
        [bool]$Condition,
        [string]$Message
    )

    if (!$Condition) {
        throw "FAILED: $Message"
    }

    Write-Host "PASS: $Message"
    $script:Passed++
}

try {
    $SourceDir = Join-Path $TempRoot "package"
    $InstallDir = Join-Path $TempRoot "install"
    New-Item -ItemType Directory -Force -Path $SourceDir | Out-Null

    $Installer = Join-Path $Root "packaging\windows\install.ps1"
    $Uninstaller = Join-Path $Root "packaging\windows\uninstall.ps1"

    Copy-Item $Installer $SourceDir
    Copy-Item $Uninstaller $SourceDir

    $Binary = Join-Path $SourceDir "devkit.exe"
    [System.IO.File]::WriteAllBytes($Binary, [byte[]](77, 90, 0, 0))

    $env:DEVKIT_INSTALL_DIR = $InstallDir

    & (Join-Path $SourceDir "install.ps1")

    $InstalledBinary = Join-Path $InstallDir "devkit.exe"
    Assert-Condition (Test-Path $InstalledBinary -PathType Leaf) "Installer copies DEVKIT executable"

    $InstalledBytes = [System.IO.File]::ReadAllBytes($InstalledBinary)
    $SourceBytes = [System.IO.File]::ReadAllBytes($Binary)
    Assert-Condition ([Convert]::ToBase64String($InstalledBytes) -eq [Convert]::ToBase64String($SourceBytes)) "Installed executable matches source"

    $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $PathEntries = @($UserPath -split ";" | Where-Object { $_ })
    $NormalizedInstallDir = $InstallDir.TrimEnd('\', '/')
    $PathMatch = $false

    foreach ($Entry in $PathEntries) {
        if ($Entry.Trim().Trim('"').TrimEnd('\', '/') -ieq $NormalizedInstallDir) {
            $PathMatch = $true
        }
    }

    Assert-Condition $PathMatch "Installer adds installation directory to user PATH"

    & (Join-Path $SourceDir "uninstall.ps1")

    Assert-Condition (!(Test-Path $InstalledBinary)) "Uninstaller removes DEVKIT executable"
    Assert-Condition (Test-Path $InstallDir -PathType Container) "Uninstaller preserves installation directory"

    $MissingSource = Join-Path $TempRoot "missing-package"
    New-Item -ItemType Directory -Force -Path $MissingSource | Out-Null
    Copy-Item $Installer $MissingSource
    $MissingInstallDir = Join-Path $TempRoot "missing-install"
    $env:DEVKIT_INSTALL_DIR = $MissingInstallDir

    $MissingRejected = $false

    try {
        & (Join-Path $MissingSource "install.ps1")
    } catch {
        $MissingRejected = $true
    }

    Assert-Condition $MissingRejected "Installer rejects missing executable"
    Assert-Condition (!(Test-Path $MissingInstallDir)) "Missing executable does not create installation directory"

    Write-Host ""
    Write-Host "Windows installer tests passed: $Passed"
} finally {
    [Environment]::SetEnvironmentVariable("Path", $OriginalUserPath, "User")
    $env:Path = $OriginalProcessPath
    Remove-Item Env:DEVKIT_INSTALL_DIR -ErrorAction SilentlyContinue

    if (Test-Path $TempRoot) {
        Remove-Item $TempRoot -Recurse -Force
    }
}
