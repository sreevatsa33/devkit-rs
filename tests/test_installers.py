
import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PLATFORMS = ["linux", "macos"]

class InstallerTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.install_dir = self.root / "custom-bin"
        self.install_dir.mkdir()

    def tearDown(self):
        self.temp.cleanup()

    def run_script(self, platform, script, source_dir=None, install_dir=None):
        original_script = ROOT / "packaging" / platform / script
        execution_dir = source_dir if source_dir is not None else original_script.parent
        execution_dir.mkdir(parents=True, exist_ok=True)

        if source_dir is not None:
            script_path = execution_dir / script
            shutil.copy2(original_script, script_path)
        else:
            script_path = original_script

        env = os.environ.copy()
        env["DEVKIT_INSTALL_DIR"] = str(
            install_dir if install_dir is not None else self.install_dir
        )

        return subprocess.run(
            ["bash", str(script_path)],
            env=env,
            capture_output=True,
            text=True,
            check=False,
        )

    def create_binary(self, directory):
        directory.mkdir(parents=True, exist_ok=True)
        binary = directory / "devkit"
        binary.write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
        binary.chmod(0o755)
        return binary

    def test_rejects_directory_and_symlink_destinations(self):
        for platform in PLATFORMS:
            source = self.root / platform
            self.create_binary(source)
            dest = self.install_dir / "devkit"
            dest.mkdir()
            self.assertNotEqual(self.run_script(platform, "install.sh", source).returncode, 0)
            dest.rmdir()
            dest.symlink_to(source)
            self.assertNotEqual(self.run_script(platform, "install.sh", source).returncode, 0)
            dest.unlink()

    def test_install_and_uninstall(self):
        for platform in PLATFORMS:
            with self.subTest(platform=platform):
                source = self.root / platform
                self.create_binary(source)

                install = self.run_script(
                    platform, "install.sh", source_dir=source
                )

                self.assertEqual(install.returncode, 0, install.stderr)

                installed = self.install_dir / "devkit"
                self.assertTrue(installed.is_file())
                self.assertTrue(os.access(installed, os.X_OK))
                self.assertEqual(
                    installed.read_bytes(),
                    (source / "devkit").read_bytes(),
                )

                uninstall = self.run_script(platform, "uninstall.sh")

                self.assertEqual(uninstall.returncode, 0, uninstall.stderr)
                self.assertFalse(installed.exists())
                self.assertTrue(self.install_dir.is_dir())

    def test_install_rejects_missing_binary(self):
        for platform in PLATFORMS:
            with self.subTest(platform=platform):
                source = self.root / f"missing-{platform}"
                source.mkdir()

                result = self.run_script(
                    platform, "install.sh", source_dir=source
                )

                self.assertNotEqual(result.returncode, 0)
                self.assertFalse((self.install_dir / "devkit").exists())

    def test_install_rejects_non_executable_binary(self):
        for platform in PLATFORMS:
            with self.subTest(platform=platform):
                source = self.root / f"non-executable-{platform}"
                source.mkdir()
                binary = source / "devkit"
                binary.write_text("not executable", encoding="utf-8")
                binary.chmod(0o644)

                result = self.run_script(
                    platform, "install.sh", source_dir=source
                )

                self.assertNotEqual(result.returncode, 0)
                self.assertFalse((self.install_dir / "devkit").exists())

    def test_install_rejects_root_directory(self):
        for platform in PLATFORMS:
            with self.subTest(platform=platform):
                source = self.root / f"root-check-{platform}"
                self.create_binary(source)

                result = self.run_script(
                    platform,
                    "install.sh",
                    source_dir=source,
                    install_dir="/",
                )

                self.assertNotEqual(result.returncode, 0)
                self.assertFalse(Path("/devkit").exists())

    def test_uninstall_is_idempotent(self):
        for platform in PLATFORMS:
            with self.subTest(platform=platform):
                first = self.run_script(platform, "uninstall.sh")
                second = self.run_script(platform, "uninstall.sh")

                self.assertEqual(first.returncode, 0, first.stderr)
                self.assertEqual(second.returncode, 0, second.stderr)
                self.assertTrue(self.install_dir.is_dir())

if __name__ == "__main__":
    unittest.main()
