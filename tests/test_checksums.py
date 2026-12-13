
import hashlib
import tempfile
import unittest
from pathlib import Path

from scripts.generate_checksums import generate_checksums

class ChecksumTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.directory = Path(self.temp.name)

    def tearDown(self):
        self.temp.cleanup()

    def test_generates_correct_sha256(self):
        content = b"DEVKIT release artifact"
        artifact = self.directory / "devkit.tar.gz"
        artifact.write_bytes(content)

        checksum_file = generate_checksums(self.directory)
        expected = hashlib.sha256(content).hexdigest()

        self.assertEqual(
            checksum_file.read_text(encoding="utf-8"),
            f"{expected}  devkit.tar.gz\n",
        )

    def test_generates_sorted_checksums(self):
        (self.directory / "z-release.zip").write_bytes(b"z")
        (self.directory / "a-release.tar.gz").write_bytes(b"a")

        checksum_file = generate_checksums(self.directory)
        lines = checksum_file.read_text(encoding="utf-8").splitlines()

        self.assertEqual(
            [line.split("  ", 1)[1] for line in lines],
            ["a-release.tar.gz", "z-release.zip"],
        )

    def test_excludes_existing_checksum_file(self):
        (self.directory / "release.zip").write_bytes(b"release")
        checksum_file = self.directory / "SHA256SUMS"
        checksum_file.write_text("old checksum\n", encoding="utf-8")

        generate_checksums(self.directory)
        content = checksum_file.read_text(encoding="utf-8")

        self.assertIn("release.zip", content)
        self.assertNotIn("SHA256SUMS", content)

    def test_repeated_generation_is_deterministic(self):
        (self.directory / "release.zip").write_bytes(b"release")

        checksum_file = generate_checksums(self.directory)
        first = checksum_file.read_bytes()

        generate_checksums(self.directory)
        second = checksum_file.read_bytes()

        self.assertEqual(first, second)

    def test_rejects_missing_directory(self):
        missing = self.directory / "missing"

        with self.assertRaises(FileNotFoundError):
            generate_checksums(missing)

    def test_rejects_empty_directory(self):
        with self.assertRaises(ValueError):
            generate_checksums(self.directory)

    def test_ignores_subdirectories(self):
        (self.directory / "release.zip").write_bytes(b"release")
        nested = self.directory / "nested"
        nested.mkdir()
        (nested / "internal.txt").write_bytes(b"internal")

        checksum_file = generate_checksums(self.directory)
        content = checksum_file.read_text(encoding="utf-8")

        self.assertIn("release.zip", content)
        self.assertNotIn("internal.txt", content)

if __name__ == "__main__":
    unittest.main()
