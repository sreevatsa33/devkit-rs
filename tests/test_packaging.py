
import tarfile
import tempfile
import unittest
import zipfile
from pathlib import Path

from scripts.package_release import package_release

class PackagingTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.target = "x86_64-unknown-linux-gnu"
        self.platform = "linux"
        self.version = "0.0.1"

        binary = self.root / "target" / self.target / "release" / "devkit"
        binary.parent.mkdir(parents=True)
        binary.write_bytes(b"test executable")

        for filename in ["README.md", "CHANGELOG.md", "LICENSE"]:
            (self.root / filename).write_text(filename, encoding="utf-8")

        docs = self.root / "docs"
        docs.mkdir()
        (docs / "installation.md").write_text("Installation", encoding="utf-8")

        packaging = self.root / "packaging" / self.platform
        packaging.mkdir(parents=True)
        (packaging / "install.sh").write_text("install", encoding="utf-8")
        (packaging / "uninstall.sh").write_text("uninstall", encoding="utf-8")

    def tearDown(self):
        self.temp.cleanup()

    def test_linux_archive_contains_required_files(self):
        archive = package_release(
            self.target, self.platform, self.version, self.root
        )

        self.assertTrue(archive.is_file())

        with tarfile.open(archive, "r:gz") as package:
            names = package.getnames()

        prefix = f"devkit-{self.version}-{self.target}"
        expected = [
            f"{prefix}/devkit",
            f"{prefix}/README.md",
            f"{prefix}/CHANGELOG.md",
            f"{prefix}/LICENSE",
            f"{prefix}/docs/installation.md",
            f"{prefix}/install.sh",
            f"{prefix}/uninstall.sh",
            f"{prefix}/manifest.json",
        ]

        for name in expected:
            self.assertIn(name, names)

    def test_windows_archive_contains_required_files(self):
        target = "x86_64-pc-windows-msvc"
        binary = self.root / "target" / target / "release" / "devkit.exe"
        binary.parent.mkdir(parents=True)
        binary.write_bytes(b"test executable")

        packaging = self.root / "packaging" / "windows"
        packaging.mkdir(parents=True)
        (packaging / "install.ps1").write_text("install", encoding="utf-8")
        (packaging / "uninstall.ps1").write_text("uninstall", encoding="utf-8")

        archive = package_release(target, "windows", self.version, self.root)

        with zipfile.ZipFile(archive) as package:
            names = package.namelist()

        prefix = f"devkit-{self.version}-{target}"
        self.assertIn(f"{prefix}/devkit.exe", names)
        self.assertIn(f"{prefix}/LICENSE", names)
        self.assertIn(f"{prefix}/install.ps1", names)
        self.assertIn(f"{prefix}/uninstall.ps1", names)
        self.assertIn(f"{prefix}/manifest.json", names)

    def test_rejects_unsupported_target(self):
        with self.assertRaises(ValueError):
            package_release(
                "aarch64-unknown-linux-gnu",
                "linux",
                self.version,
                self.root,
            )

    def test_rejects_invalid_version(self):
        with self.assertRaises(ValueError):
            package_release(
                self.target,
                self.platform,
                "latest",
                self.root,
            )

    def test_rejects_missing_license(self):
        (self.root / "LICENSE").unlink()

        with self.assertRaises(FileNotFoundError):
            package_release(
                self.target,
                self.platform,
                self.version,
                self.root,
            )

    def test_rejects_missing_binary(self):
        binary = (
            self.root / "target" / self.target / "release" / "devkit"
        )
        binary.unlink()

        with self.assertRaises(FileNotFoundError):
            package_release(
                self.target,
                self.platform,
                self.version,
                self.root,
            )

if __name__ == "__main__":
    unittest.main()
