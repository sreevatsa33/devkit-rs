
import argparse
import json
import re
import shutil
import tarfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

TARGETS = {
    "linux": {"x86_64-unknown-linux-gnu"},
    "macos": {"x86_64-apple-darwin", "aarch64-apple-darwin"},
    "windows": {"x86_64-pc-windows-msvc"},
}

def package_release(target, platform, version, root=ROOT):
    if platform not in TARGETS or target not in TARGETS[platform]:
        raise ValueError(f"Unsupported target/platform combination: {target} / {platform}")

    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        raise ValueError(f"Invalid release version: {version}")

    executable = "devkit.exe" if platform == "windows" else "devkit"
    binary = root / "target" / target / "release" / executable

    if not binary.is_file():
        raise FileNotFoundError(f"Release binary not found: {binary}")

    archive_name = f"devkit-{version}-{target}"
    output_dir = root / "dist" / platform
    output_dir.mkdir(parents=True, exist_ok=True)

    staging_root = root / "target" / "release-packages"
    staging = staging_root / archive_name

    if staging.exists():
        shutil.rmtree(staging)

    staging.mkdir(parents=True)
    shutil.copy2(binary, staging / executable)

    for filename in ["README.md", "CHANGELOG.md", "LICENSE"]:
        source = root / filename
        if not source.is_file():
            raise FileNotFoundError(f"Required release file missing: {source}")
        shutil.copy2(source, staging / filename)

    docs = root / "docs"
    if not docs.is_dir():
        raise FileNotFoundError(f"Documentation directory missing: {docs}")

    documentation = [
        path for path in sorted(docs.rglob("*.md"))
        if path.is_file()
        and not any(part.startswith(".") for part in path.relative_to(docs).parts)
    ]

    if not documentation:
        raise FileNotFoundError("No documentation files found.")

    for source in documentation:
        destination = staging / "docs" / source.relative_to(docs)
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination)

    packaging_dir = root / "packaging" / platform
    installer_files = (
        ["install.ps1", "uninstall.ps1"]
        if platform == "windows"
        else ["install.sh", "uninstall.sh"]
    )

    for filename in installer_files:
        source = packaging_dir / filename
        if not source.is_file():
            raise FileNotFoundError(f"Required installer missing: {source}")
        shutil.copy2(source, staging / filename)

    manifest = {
        "name": "DEVKIT",
        "version": version,
        "target": target,
        "platform": platform,
        "executable": executable,
        "license": "AGPL-3.0-or-later",
    }

    (staging / "manifest.json").write_text(
        json.dumps(manifest, indent=2) + "\n",
        encoding="utf-8",
    )

    if platform == "windows":
        archive = output_dir / f"{archive_name}.zip"
        if archive.exists():
            archive.unlink()
        with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as package:
            for item in sorted(staging.rglob("*")):
                if item.is_file():
                    package.write(item, item.relative_to(staging_root))
    else:
        archive = output_dir / f"{archive_name}.tar.gz"
        if archive.exists():
            archive.unlink()
        with tarfile.open(archive, "w:gz") as package:
            package.add(staging, arcname=archive_name)

    return archive

def main():
    parser = argparse.ArgumentParser(description="Package DEVKIT release binaries")
    parser.add_argument("--target", required=True)
    parser.add_argument("--platform", choices=sorted(TARGETS), required=True)
    parser.add_argument("--version", required=True)
    args = parser.parse_args()

    archive = package_release(args.target, args.platform, args.version)
    print(f"Release archive created: {archive}")

if __name__ == "__main__":
    main()
