"""Verify the release tag and all first-party package versions agree."""

import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def load(path):
    with (ROOT / path).open("rb") as source:
        return tomllib.load(source)


version = load("Cargo.toml")["workspace"]["package"]["version"]
binding = load("packages/py.m16t.core/pyproject.toml")["project"]
renderer = load("packages/py.zensical.m16t/pyproject.toml")["project"]
assert sys.argv[1:] == [f"v{version}"], f"Expected release tag v{version}"
assert binding["version"] == renderer["version"] == version
assert f'{binding["name"]}=={version}' in renderer["dependencies"]
for member in load("Cargo.toml")["workspace"]["members"]:
    package = load(f"{member}/Cargo.toml")["package"]
    assert package["version"] == {"workspace": True}, member
    assert any(
        entry["name"] == package["name"]
        and entry["version"] == version
        and "source" not in entry
        for entry in load("Cargo.lock")["package"]
    ), f"Stale Cargo.lock entry for {package['name']}"
print(f"Release versions match v{version}")
