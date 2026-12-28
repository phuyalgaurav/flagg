"""Build a reproducible, standalone source archive from reviewed routing packages."""
from pathlib import Path
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED

root = Path(__file__).resolve().parents[1]
routing = root / "routing"
packages = ("games", "pathprobe", "relays", "analytics", "dataplane", "destinationfeed")
files = {
    "LICENSE": (root / "LICENSE").read_bytes(),
    "go.mod": (routing / "go.mod").read_bytes().split(b"require")[0].rstrip() + b"\n",
    "README.md": b"""# Flagg routing

Archived Go packages from the Flagg game routing project in Nepal.
Use Go 1.27.4 or newer. Run `go test ./...` from this directory.
These packages use the standard library. No live service is required.

Start at internal/games/choice.go and its tests to compare direct and relay
measurements. See pathprobe for readiness, relays for node state, analytics
for reports, dataplane for traffic controls and destinationfeed for target review.

This is a source library, without a client or hosted network. Development
ended over licensing uncertainty in Nepal and the risk of game account bans
for proxy use. See LICENSE for the MIT terms.
""",
}
for package in packages:
    for path in sorted((routing / "internal" / package).glob("*")):
        if path.suffix == ".go" or path.name == "catalog.json":
            files[path.relative_to(routing).as_posix()] = path.read_bytes()

with ZipFile(root / "web/public/flagg-routing.zip", "w") as archive:
    for name, data in files.items():
        entry = ZipInfo("flagg-routing/" + name)
        entry.external_attr = 0o100644 << 16
        archive.writestr(entry, data, compress_type=ZIP_DEFLATED)
