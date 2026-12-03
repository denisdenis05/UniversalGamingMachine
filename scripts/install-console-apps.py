#!/usr/bin/env python3
import argparse
import concurrent.futures
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile

REPOSITORY = Path(__file__).resolve().parent.parent
MANIFEST = REPOSITORY / "config/console-apps.json"
APPLICATION_DIRECTORY = Path("/opt/gaming-console-apps")
COMMAND_DIRECTORY = Path("/usr/local/bin")
CACHE_DIRECTORY = Path("/var/cache/gaming-console-apps")
DOWNLOAD_TIMEOUT_SECONDS = 1200
DOWNLOAD_ATTEMPTS = 3
DOWNLOAD_WORKERS = 3
EXTRACTION_TIMEOUT_SECONDS = 120


def digest(path):
    with path.open("rb") as contents:
        return hashlib.file_digest(contents, "sha256").hexdigest()


def download(application):
    cached = CACHE_DIRECTORY / (application["name"] + "-" + application["version"])
    if not cached.exists() or digest(cached) != application["sha256"]:
        subprocess.run([
            "curl", "--fail", "--location", "--retry", str(DOWNLOAD_ATTEMPTS),
            "--connect-timeout", "15", "--max-time", str(DOWNLOAD_TIMEOUT_SECONDS),
            "--silent", "--show-error", "--output", str(cached), application["url"],
        ], check=True)
    with cached.open("rb") as downloaded:
        actual = hashlib.file_digest(downloaded, "sha256").hexdigest()
    if actual != application["sha256"]:
        raise ValueError(f"Checksum mismatch: {application['name']}")
    print(f"Verified {application['name']} {application['version']}", flush=True)
    return application, cached


def install(application, cached):
    destination = APPLICATION_DIRECTORY / application["name"] / application["version"]
    if not (destination / application["executable"]).is_file():
        destination.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(prefix=".install-", dir=destination.parent) as temporary:
            temporary_directory = Path(temporary)
            if application["format"] == "appimage":
                extracted_image = temporary_directory / "application.AppImage"
                shutil.copyfile(cached, extracted_image)
                extracted_image.chmod(0o755)
                subprocess.run([str(extracted_image), "--appimage-extract"], cwd=temporary_directory,
                               check=True, stdout=subprocess.DEVNULL, timeout=EXTRACTION_TIMEOUT_SECONDS)
                contents = (temporary_directory / "squashfs-root").resolve(strict=True)
                if not contents.is_relative_to(temporary_directory):
                    raise ValueError("Extracted AppImage directory escapes staging")
            else:
                contents = temporary_directory / "contents"
                contents.mkdir()
                with tarfile.open(cached) as archive:
                    archive.extractall(contents, filter="data")
            executable = contents / application["executable"]
            if not executable.is_file():
                raise ValueError(f"Executable missing in {application['name']}")
            if destination.exists():
                raise ValueError(f"Incomplete destination already exists: {destination}")
            shutil.move(str(contents), destination)
            destination.chmod(0o755)
    command = COMMAND_DIRECTORY / application["command"]
    command.parent.mkdir(parents=True, exist_ok=True)
    wrapper = f'#!/bin/sh\nexec "{destination / application["executable"]}" "$@"\n'
    with tempfile.NamedTemporaryFile(mode="w", dir=command.parent, delete=False) as temporary:
        temporary.write(wrapper)
        replacement = Path(temporary.name)
    replacement.chmod(0o755)
    replacement.replace(command)
    print(f"Installed {command}", flush=True)


def main():
    parser = argparse.ArgumentParser(description="Install checksum-pinned official Linux applications")
    parser.add_argument("--apply", action="store_true")
    options = parser.parse_args()
    applications = json.loads(MANIFEST.read_text())
    if not options.apply:
        print(json.dumps(applications, indent=2))
        return
    if os.geteuid() != 0:
        parser.error("--apply requires root")
    CACHE_DIRECTORY.mkdir(parents=True, exist_ok=True)
    with concurrent.futures.ThreadPoolExecutor(max_workers=DOWNLOAD_WORKERS) as executor:
        downloaded_applications = list(executor.map(download, applications))
    for application, cached in downloaded_applications:
        install(application, cached)


if __name__ == "__main__":
    main()
