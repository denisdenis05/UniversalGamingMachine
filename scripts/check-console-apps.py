#!/usr/bin/env python3
import hashlib
import importlib.util
from pathlib import Path
import subprocess
import tarfile
import tempfile
import unittest
from unittest.mock import patch

INSTALLER_PATH = Path(__file__).with_name("install-console-apps.py")
MODULE_SPECIFICATION = importlib.util.spec_from_file_location("console_apps", INSTALLER_PATH)
installer = importlib.util.module_from_spec(MODULE_SPECIFICATION)
MODULE_SPECIFICATION.loader.exec_module(installer)


class ApplicationInstallTests(unittest.TestCase):
    def test_local_archive_installs_versioned_executable_and_preserves_literal_arguments(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            executable = root / "fixture"
            executable.write_text('#!/bin/sh\nprintf "%s" "$1"\n')
            executable.chmod(0o755)
            archive_path = root / "archive.tar.gz"
            with tarfile.open(archive_path, "w:gz") as archive:
                archive.add(executable, arcname="fixture")
            application = {"name": "fixture", "version": "1", "format": "tar.gz", "command": "fixture", "executable": "fixture"}
            with patch.object(installer, "APPLICATION_DIRECTORY", root / "applications"), patch.object(installer, "COMMAND_DIRECTORY", root / "bin"):
                installer.install(application, archive_path)
                literal_argument = "$(touch should-not-exist) spaced game.iso"
                result = subprocess.check_output([str(root / "bin/fixture"), literal_argument], text=True)
                self.assertEqual(result, literal_argument)
                self.assertFalse((root / "should-not-exist").exists())
                installer.install(application, archive_path)

    def test_appimage_symlinked_extraction_moves_real_contents(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            image = root / "image"
            image.write_bytes(b"fixture image")
            application = {"name": "fixture", "version": "1", "format": "appimage", "command": "fixture", "executable": "AppRun"}
            def extract_image(*arguments, **keywords):
                staging = keywords["cwd"]
                (staging / "AppDir").mkdir()
                (staging / "AppDir/AppRun").write_text("fixture executable")
                (staging / "squashfs-root").symlink_to("AppDir", target_is_directory=True)
            with patch.object(installer, "APPLICATION_DIRECTORY", root / "applications"), patch.object(installer, "COMMAND_DIRECTORY", root / "bin"), patch.object(installer.subprocess, "run", extract_image):
                installer.install(application, image)
                installed = root / "applications/fixture/1"
                self.assertFalse(installed.is_symlink())
                self.assertEqual((installed / "AppRun").read_text(), "fixture executable")

    def test_download_rejects_mismatched_contents_before_installation(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            application = {"name": "fixture", "version": "1", "url": "https://example.invalid/fixture", "sha256": hashlib.sha256(b"expected").hexdigest()}
            def wrong_download(*arguments, **keywords):
                (root / "fixture-1").write_bytes(b"incorrect")
            with patch.object(installer, "CACHE_DIRECTORY", root), patch.object(installer.subprocess, "run", wrong_download):
                with self.assertRaisesRegex(ValueError, "Checksum mismatch"):
                    installer.download(application)

    def test_verified_cached_download_avoids_network(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            expected = b"verified fixture"
            (root / "fixture-1").write_bytes(expected)
            application = {"name": "fixture", "version": "1", "sha256": hashlib.sha256(expected).hexdigest()}
            with patch.object(installer, "CACHE_DIRECTORY", root), patch.object(installer.subprocess, "run") as download:
                installer.download(application)
                download.assert_not_called()


if __name__ == "__main__":
    unittest.main()
