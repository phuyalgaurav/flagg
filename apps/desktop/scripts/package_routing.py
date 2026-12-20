"""Combine tested desktop and service artifacts from the same Windows release."""
import argparse
import hashlib
import json
from io import BytesIO
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

PORTABLE = "flagg-desktop-windows-x64.zip"
FULL = "flagg-windows-x64-with-routing.zip"
SERVICE_FILES = ("flagg-windows-routing.exe", "Install-FlaggRouting.ps1", "windows-forwarding.md")


def checksums(files):
    return "".join(f"{hashlib.sha256(data).hexdigest()}  {name}\n" for name, data in sorted(files.items()))


def verified(folder, names):
    files = {name: (folder / name).read_bytes() for name in names}
    expected = (folder / "SHA256SUMS.txt").read_text(encoding="utf-8-sig")
    if sorted(expected.splitlines()) != sorted(checksums(files).splitlines()):
        raise ValueError(f"Unexpected files or checksum mismatch in {folder}")
    return files


def package(desktop, service, output, commit, version):
    info = json.loads((desktop / "BUILD-INFO.json").read_text(encoding="utf-8-sig"))
    if info["commit"] != commit or info["version"] != version:
        raise ValueError("Desktop artifact does not match the release commit and version")
    if (service / "COMMIT.txt").read_text(encoding="utf-8-sig").strip() != commit:
        raise ValueError("Routing service does not match the release commit")

    portable = verified(desktop, [PORTABLE])[PORTABLE]
    files = verified(service, SERVICE_FILES)
    with ZipFile(BytesIO(portable)) as archive:
        for name in ("flagg-desktop.exe", "Inter-OFL.txt"):
            files[name] = archive.read(name)
        guide = archive.read("Quick Start.txt").decode("utf-8-sig")
    if f"Flagg Desktop {version} " not in guide:
        raise ValueError("Wrong version in desktop quick start")
    guide = guide.replace("SHA256SUMS.txt", "SHA256SUMS-with-routing.txt")
    guide += """
Routing service installation

Read windows-forwarding.md before installation. Use an administrator account
to run Install-FlaggRouting.ps1 for the Windows user who plays the game.
The installer checks the WinDivert download and its driver signature.
Sign out and back in after installation to enroll this PC. Start the game,
choose an approved region and click Connect. Join a match to confirm traffic.
Direct session uses your normal connection. Check the reason shown in Flagg
before choosing Retry relay. Both Flagg executables are unsigned.
"""
    files["Quick Start.txt"] = guide.encode()
    files["SHA256SUMS.txt"] = checksums(files).encode()

    output.mkdir(parents=True, exist_ok=True)
    if any(output.iterdir()):
        raise ValueError("Output directory must be empty")
    # Stable order and timestamps allow draft retries to verify existing uploads.
    with ZipFile(output / FULL, "x") as archive:
        for name, data in sorted(files.items()):
            archive.writestr(ZipInfo("Flagg/" + name), data, compress_type=ZIP_DEFLATED)
    digest = checksums({FULL: (output / FULL).read_bytes()})
    (output / "SHA256SUMS-with-routing.txt").write_text(digest, encoding="ascii", newline="\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("desktop", type=Path)
    parser.add_argument("service", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--commit", required=True)
    parser.add_argument("--version", required=True)
    package(**vars(parser.parse_args()))
