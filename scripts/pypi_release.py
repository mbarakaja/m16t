"""Define and check the release wheel set; stage only files missing from PyPI."""

import argparse
import hashlib
import json
import shutil
import time
from email import policy
from email.parser import BytesParser
from pathlib import Path
from urllib.error import HTTPError
from urllib.request import Request, urlopen
from zipfile import ZipFile

TARGETS = [
    {"platform": "macosx_10_12_x86_64", "os": "macos-15-intel", "deployment": "10.12"},
    {"platform": "macosx_11_0_arm64", "os": "macos-15", "deployment": "11.0"},
    {"platform": "win_amd64", "os": "windows-2025"},
    *(
        {
            "platform": f"{compatibility}_{arch}",
            "os": runner,
            "image": f"quay.io/pypa/{image}_{arch}",
            "compatibility": compatibility,
        }
        for compatibility, image in [
            ("manylinux_2_17", "manylinux2014"),
            ("musllinux_1_2", "musllinux_1_2"),
        ]
        for arch, runner in [
            ("x86_64", "ubuntu-24.04"),
            ("aarch64", "ubuntu-24.04-arm"),
        ]
    ),
]
PYTHONS = ["3.11", "3.12", "3.13", "3.14"]
PROJECTS = {"core": "m16t-core", "renderer": "zensical-m16t"}


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def check_wheels(root, version):
    """Reject missing, duplicate, unexpected, or incorrectly versioned wheels."""
    seen = set()
    platforms = {target["platform"] for target in TARGETS}
    for group, project in PROJECTS.items():
        prefix = f"{project.replace('-', '_')}-{version}"
        wheels = sorted((root / group).glob("*.whl"))
        expected = len(platforms) if group == "core" else 1
        require(
            len(wheels) == expected,
            f"Expected {expected} {project} wheels, found {len(wheels)}",
        )
        for wheel in wheels:
            parts = wheel.stem.split("-")
            require(
                "-".join(parts[:2]) == prefix and len(parts) == 5,
                f"Unexpected wheel: {wheel}",
            )
            if group == "core":
                tags = set(parts[4].split("."))
                matches = tags & platforms
                require(
                    parts[2:4] == ["cp311", "abi3"] and len(matches) == 1,
                    f"Unexpected tags: {wheel}",
                )
                target = matches.pop()
                aliases = (
                    {target.replace("manylinux_2_17", "manylinux2014")}
                    if target.startswith("manylinux_")
                    else set()
                )
                require(
                    target not in seen and tags <= ({target} | aliases),
                    f"Duplicate or unexpected platform: {wheel}",
                )
                seen.add(target)
            else:
                require(
                    parts[2:] == ["py3", "none", "any"],
                    f"Not a universal wheel: {wheel}",
                )
            with ZipFile(wheel) as archive:
                parse = BytesParser(policy=policy.default).parsebytes
                metadata = parse(archive.read(f"{prefix}.dist-info/METADATA"))
                wheel_info = parse(archive.read(f"{prefix}.dist-info/WHEEL"))
                require(
                    metadata["Name"] == project and metadata["Version"] == version,
                    f"Wrong metadata: {wheel}",
                )
                pure = group == "renderer"
                require(
                    wheel_info["Root-Is-Purelib"] == str(pure).lower(),
                    f"Wrong wheel type: {wheel}",
                )
                if pure:
                    needs = [
                        str(dep).replace(" ", "")
                        for dep in metadata.get_all("Requires-Dist", [])
                    ]
                    require(
                        [dep for dep in needs if dep.startswith("m16t-core")]
                        == [f"m16t-core=={version}"],
                        f"Wrong core dependency: {wheel}",
                    )
                    require(
                        not any(
                            Path(name).suffix.lower()
                            in {".so", ".pyd", ".dll", ".dylib", ".exe"}
                            for name in archive.namelist()
                        ),
                        f"Native binary in {wheel}",
                    )
    require(seen == platforms, f"Missing platforms: {sorted(platforms - seen)}")


def published_files(project, version):
    url = f"https://pypi.org/pypi/{project}/{version}/json"
    try:
        with urlopen(
            Request(url, headers={"Cache-Control": "no-cache"}), timeout=20
        ) as response:
            return json.load(response)["urls"]
    except HTTPError as error:
        if error.code != 404:
            raise
        return []


def missing_files(wheels, published):
    for entry in published:
        name = entry["filename"]
        require(name in wheels, f"Unexpected file already on PyPI: {name}")
        _, digest = wheels[name]
        require(
            not entry["yanked"] and digest == entry["digests"]["sha256"],
            f"PyPI file is yanked or differs from the tested artifact: {name}",
        )
    return wheels.keys() - {entry["filename"] for entry in published}


def pypi(args):
    project = PROJECTS[args.group]
    wheels = {}
    for path in (args.root / args.group).glob("*.whl"):
        with path.open("rb") as wheel:
            wheels[path.name] = (path, hashlib.file_digest(wheel, "sha256").hexdigest())
    require(wheels, f"No local wheels for {project}")
    attempts = 24 if args.command == "wait" else 1
    for attempt in range(attempts):
        missing = missing_files(wheels, published_files(project, args.version))
        if args.command == "stage":
            args.dest.mkdir(parents=True, exist_ok=False)
            for name in sorted(missing):
                shutil.copy2(wheels[name][0], args.dest)
            print(f"Staged {len(missing)} missing {project} wheels")
            return
        if not missing:
            print(f"All tested {project} wheels are available on PyPI")
            return
        print(f"Waiting for {len(missing)} {project} wheels on PyPI", flush=True)
        if attempt + 1 < attempts:
            time.sleep(15)
    raise SystemExit(f"Missing from PyPI: {', '.join(sorted(missing))}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("matrix")
    for command in ("check", "stage", "wait"):
        sub = commands.add_parser(command)
        sub.add_argument("root", type=Path)
        sub.add_argument("version")
        if command != "check":
            sub.add_argument("group", choices=PROJECTS)
        if command == "stage":
            sub.add_argument("dest", type=Path)
    args = parser.parse_args()
    if args.command == "matrix":
        print(f"targets={json.dumps({'include': TARGETS})}")
        print(
            f"tests={json.dumps({'include': [{**target, 'python': version} for target in TARGETS for version in PYTHONS]})}"
        )
    elif args.command == "check":
        check_wheels(args.root, args.version)
    else:
        pypi(args)


if __name__ == "__main__":
    main()
