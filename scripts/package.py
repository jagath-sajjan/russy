#!/usr/bin/env python3
"""Package the native release binary for the current host, without publishing."""
import os
from pathlib import Path
import platform
import plistlib
import shutil
import subprocess
import sys
import tempfile
import tomllib

root = Path(__file__).resolve().parents[1]
assets = root / "apps" / "desktop" / "assets"
version = tomllib.loads((root / "Cargo.toml").read_text())["workspace"]["package"]["version"]
target = Path(os.getenv("CARGO_TARGET_DIR", root / "target"))
os_name = platform.system().lower()
name = f"Russy-{version}-{os_name}-{platform.machine()}"
dist = target / "dist"
dist.mkdir(parents=True, exist_ok=True)
exe = target / "release" / ("desktop.exe" if sys.platform == "win32" else "desktop")
if not exe.is_file():
    sys.exit("Run cargo build --release --locked -p desktop first")

with tempfile.TemporaryDirectory(dir=target) as temp:
    stage = Path(temp)
    for doc in ["LICENSE", "README.md", "SECURITY.md", "CHANGELOG.md", "ROADMAP.md", "CONTRIBUTING.md"]:
        shutil.copy(root / doc, stage)
    for section, suffix in [
        ("architecture", "md"), ("development", "md"), ("screenshots", "png")
    ]:
        folder = Path("docs") / section
        (stage / folder).mkdir(parents=True, exist_ok=True)
        for doc in (root / folder).glob(f"*.{suffix}"):
            shutil.copy(doc, stage / folder)
    shutil.copytree(root / "docs" / "licenses", stage / "docs" / "licenses")
    shutil.copytree(root / "docs" / "licenses", stage / "licenses")
    if sys.platform == "darwin":
        app = stage / "Russy.app"
        contents = app / "Contents"
        (contents / "MacOS").mkdir(parents=True)
        shutil.copytree(stage / "licenses", contents / "Resources" / "licenses")
        shutil.copy2(assets / "russy.icns", contents / "Resources" / "Russy.icns")
        shutil.copy2(exe, contents / "MacOS" / "Russy")
        info = dict(CFBundleIdentifier="org.russy.desktop", CFBundleName="Russy",
                    CFBundleIconFile="Russy.icns",
                    CFBundleExecutable="Russy", CFBundlePackageType="APPL",
                    CFBundleShortVersionString=version.split("-")[0],
                    CFBundleVersion="1", NSHighResolutionCapable=True,
                    LSApplicationCategoryType="public.app-category.social-networking")
        (contents / "Info.plist").write_bytes(plistlib.dumps(info))
        subprocess.run(["codesign", "--force", "--sign", "-", str(app)], check=True)
        subprocess.run(["codesign", "--verify", "--strict", str(app)], check=True)
        archive = dist / (name + ".zip")
        subprocess.run(["ditto", "-c", "-k", str(stage), str(archive)], check=True)
    elif sys.platform == "win32":
        shutil.copy2(exe, stage / "Russy.exe")
        archive = shutil.make_archive(str(dist / name), "zip", stage)
    elif sys.platform.startswith("linux"):
        (stage / "bin").mkdir()
        shutil.copy2(exe, stage / "bin" / "russy")
        icons = stage / "share/icons/hicolor/512x512/apps"
        icons.mkdir(parents=True)
        shutil.copy2(assets / "russy.png", icons / "org.russy.desktop.png")
        desktop = stage / "share/applications"
        desktop.mkdir(parents=True)
        (desktop / "org.russy.desktop.desktop").write_text(
            "[Desktop Entry]\nName=Russy\nType=Application\nExec=russy\n"
            "Icon=org.russy.desktop\nTerminal=false\nCategories=Network;InstantMessaging;\n")
        archive = shutil.make_archive(str(dist / name), "gztar", stage)
    else:
        sys.exit("Unsupported packaging host")
    print(archive)
