"""Check one native archive per platform before publishing a version tag."""

import hashlib
from pathlib import Path
import re
import sys
import tarfile
import tomllib
import zipfile

root = Path(__file__).resolve().parents[1]


def check(directory: Path, tag: str) -> None:
    manifest = tomllib.loads((root / "Cargo.toml").read_text())
    version = manifest["workspace"]["package"]["version"]
    if tag != f"v{version}" or not re.fullmatch(r"v\d+\.\d+\.\d+", tag):
        sys.exit("A stable version tag matching the workspace version is required.")

    expected = {
        "darwin": ("zip", "Russy.app/Contents/Resources/Russy.icns"),
        "linux": ("tar.gz", "bin/russy"),
        "windows": ("zip", "Russy.exe"),
    }
    hashes = []
    packages = set()
    for platform, (extension, required) in expected.items():
        matches = list(directory.glob(f"Russy-{version}-{platform}-*.{extension}"))
        if len(matches) != 1:
            sys.exit(f"Expected one {platform} archive.")
        package = matches[0]
        packages.add(package)
        if extension == "zip":
            with zipfile.ZipFile(package) as archive:
                names = archive.namelist()
                if archive.testzip() is not None:
                    sys.exit(f"Invalid package {package.name}")
        else:
            with tarfile.open(package, "r:gz") as archive:
                names = [name.removeprefix("./") for name in archive.getnames()]
        if required not in names or any(Path(item).name.startswith(".env") for item in names):
            sys.exit(f"Unexpected contents in {package.name}")
        with package.open("rb") as stream:
            digest = hashlib.file_digest(stream, "sha256").hexdigest()
        hashes.append(f"{digest}  {package.name}\n")

    if packages != set(directory.glob("Russy-*")):
        sys.exit("Unexpected additional archive in the release directory.")
    changelog = (root / "CHANGELOG.md").read_text(encoding="utf-8")
    section = changelog.split("\n## ", 2)[1]
    if section.split()[0] != version:
        sys.exit("The changelog and tag must identify the same version.")
    (directory / "SHA256SUMS").write_text("".join(hashes), encoding="utf-8")
    (directory / "release-notes.md").write_text(section.partition("\n")[2].strip(), encoding="utf-8")


if __name__ == "__main__":
    check(Path(sys.argv[1]), sys.argv[2])
