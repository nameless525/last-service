"""Build and test the Finder drag-install image on macOS with Xcode tools.

Run tools/bundle first. Packaging dependencies are only needed on the build Mac.
    python3 -m venv target/macpack/env
    target/macpack/env/bin/python -m pip install -r packaging/macos/requirements.txt
    target/macpack/env/bin/python packaging/macos/installer.py --smoke
Use --verify-only --smoke to retest the existing disk image without rebuilding.
"""
import argparse
import os
from pathlib import Path
from subprocess import check_call
from tempfile import TemporaryDirectory

import dmgbuild
from ds_store import DSStore


ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / "target/macpack"
APP = ROOT / "Last Service.app"
IMAGE = ROOT / "dist/Last-Service-macOS-Apple-Silicon.dmg"
ICONS = {APP.name: (197, 305), "Applications": (563, 305)}


def check_bundle(app):
    check_call(["codesign", "--verify", "--strict", "--deep", "--verbose=2", app])
    check_call(["lipo", app / "Contents/MacOS/LastService", "-verify_arch", "arm64"])


def build(destination):
    check_bundle(APP)
    check_call(["swift", "-module-cache-path", WORK / "modules",
                "packaging/macos/background.swift"], cwd=ROOT)
    dmgbuild.build_dmg(str(destination), "Last Service", settings={
        "format": "UDZO",
        "files": [str(APP)],
        "symlinks": {"Applications": "/Applications"},
        "icon": str(APP / "Contents/Resources/Station.icns"),
        "background": str(WORK / "background.png"),
        "window_rect": ((140, 120), (760, 460)),
        "icon_locations": ICONS,
        "icon_size": 100,
        "text_size": 13,
    })


def test_install(image, folder, smoke, all_districts=False):
    check_call(["hdiutil", "verify", image])
    mount = folder / "mounted"
    installed = folder / "Applications" / APP.name
    installed.parent.mkdir()
    check_call(["diskutil", "image", "attach", "--readOnly", "--nobrowse",
                "--mountPoint", mount, image])
    try:
        if os.readlink(mount / "Applications") != "/Applications":
            raise RuntimeError("Unexpected Applications link")
        with DSStore.open(str(mount / ".DS_Store"), "r") as layout:
            if not layout["."]["icvp"]["backgroundImageAlias"] or not (mount / ".background.tiff").is_file():
                raise RuntimeError("Missing Finder background")
            for name, position in ICONS.items():
                if layout[name]["Iloc"] != position:
                    raise RuntimeError(f"Incorrect icon layout for {name}")
        check_call(["ditto", mount / APP.name, installed])
    finally:
        check_call(["diskutil", "eject", mount])
    check_bundle(installed)
    if smoke or all_districts:
        # LaunchServices doesn't propagate app exit codes. Require the success marker
        # that the game emits only after every scripted control assertion passes.
        with (WORK / "smoke.log").open("w") as report:
            for i in range(12 if all_districts else 1):
                log = folder / f"run-{i}.log"
                log.touch()
                flags = ["--smoke", "--controls", "--silent", "--district", str(i % 6)]
                if i >= 6:
                    flags.append("--horde")
                check_call(["open", "-n", "-W", "--stderr", log, installed,
                            "--args", *flags], timeout=45)
                messages = log.read_text()
                print(messages, end="")
                report.write(messages.replace(str(folder), "<test directory>"))
                tags = ("Decoded 105 audio files", str(installed), "Renderer Metal",
                        f"District {i % 6} / jump, dash, map [true, true, true]",
                        "Camera toggle and return [true, true]",
                        "Control check: Play", "Presented 120 frames at ")
                if not all(tag in messages for tag in tags):
                    raise RuntimeError(f"Installed app did not pass {flags}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verify-only", action="store_true")
    parser.add_argument("--smoke", action="store_true", help="Launch a temporary installed copy")
    parser.add_argument("--all-districts", action="store_true",
                        help="Test the installed game across six districts in Escape and Horde")
    args = parser.parse_args()
    WORK.mkdir(exist_ok=True, parents=True)
    with TemporaryDirectory(dir=WORK) as temp:
        folder = Path(temp)
        image = IMAGE if args.verify_only else folder / IMAGE.name
        if not args.verify_only:
            build(image)
        test_install(image, folder, args.smoke, args.all_districts)
        if not args.verify_only:
            IMAGE.parent.mkdir(exist_ok=True)
            image.replace(IMAGE)
    print(f"Verified {IMAGE}")
