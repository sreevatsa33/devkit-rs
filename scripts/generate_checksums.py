
import argparse
import hashlib
import os
import tempfile
from pathlib import Path

CHUNK_SIZE = 1024 * 1024
CHECKSUM_FILENAME = "SHA256SUMS"

def calculate_sha256(path):
    digest = hashlib.sha256()

    with path.open("rb") as source:
        while chunk := source.read(CHUNK_SIZE):
            digest.update(chunk)

    return digest.hexdigest()

def generate_checksums(directory):
    directory = Path(directory)

    if not directory.is_dir():
        raise FileNotFoundError(f"Directory does not exist: {directory}")

    files = sorted(
        path for path in directory.iterdir()
        if path.is_file()
        and not path.is_symlink()
        and path.name != CHECKSUM_FILENAME
    )

    if not files:
        raise ValueError("No release files found.")

    lines = [
        f"{calculate_sha256(path)}  {path.name}"
        for path in files
    ]

    content = "\n".join(lines) + "\n"
    checksum_file = directory / CHECKSUM_FILENAME
    temporary_path = None

    try:
        with tempfile.NamedTemporaryFile(
            mode="w",
            encoding="utf-8",
            newline="\n",
            dir=directory,
            prefix=".SHA256SUMS.",
            delete=False,
        ) as output:
            temporary_path = Path(output.name)
            output.write(content)
            output.flush()
            os.fsync(output.fileno())

        os.replace(temporary_path, checksum_file)
    finally:
        if temporary_path is not None and temporary_path.exists():
            temporary_path.unlink()

    return checksum_file

def main():
    parser = argparse.ArgumentParser(
        description="Generate SHA-256 checksums for DEVKIT release files."
    )
    parser.add_argument(
        "directory",
        nargs="?",
        default="release-assets",
        help="Directory containing release files.",
    )
    args = parser.parse_args()

    try:
        checksum_file = generate_checksums(args.directory)
    except (FileNotFoundError, ValueError, OSError) as error:
        parser.exit(1, f"Error: {error}\n")

    print(f"Checksums generated: {checksum_file}")

if __name__ == "__main__":
    main()
