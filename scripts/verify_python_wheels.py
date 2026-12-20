"""Install and exercise candidate wheels or a PyPI release in fresh environments."""

import argparse
import shutil
import subprocess
import sys
import tempfile
import venv
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
INDEX = "https://pypi.org/simple/"
ZENSICAL = "zensical==0.0.71"
PARSE_SAMPLE = """
import json
import m16t_core

source = '# Example\\n\\n## :td:smoke.test.term Sample term\\n\\nA sample definition.\\n'
document = json.loads(m16t_core.parse_document_json('example.md', source))
assert document['term_declarations'][0]['id'] == 'smoke.test.term', document
"""
CORE_ONLY = """
from importlib.metadata import version
from importlib.util import find_spec
assert version('m16t-core') == __import__('sys').argv[1]
assert find_spec('zensical') is None and find_spec('zensical_m16t') is None
"""
VERSION_PAIR = """
from importlib.metadata import version
import sys
assert version('zensical-m16t') == version('m16t-core') == sys.argv[1]
"""


def run(python, *args, cwd=ROOT):
    subprocess.run([python, *args], cwd=cwd, check=True)


def install(python, *packages):
    # Prohibit source builds for both first-party packages and their dependencies.
    run(
        python,
        "-m",
        "pip",
        "--isolated",
        "install",
        "--no-cache-dir",
        "--index-url",
        INDEX,
        "--only-binary=:all:",
        *packages,
    )


def fresh_python(directory):
    venv.create(directory, with_pip=True)
    return directory / (
        "Scripts/python.exe" if sys.platform == "win32" else "bin/python"
    )


def wheel(directory):
    files = list(directory.glob("*.whl"))
    if len(files) != 1:
        raise SystemExit(f"Expected exactly one wheel in {directory}, found {files}")
    return str(files[0].resolve())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("version")
    parser.add_argument(
        "--local", type=Path, help="Candidate directory with core/ and renderer/ wheels"
    )
    parser.add_argument(
        "--site-output", type=Path, help="Save the verified example site for review"
    )
    args = parser.parse_args()
    core = f"m16t-core=={args.version}"
    renderer = f"zensical-m16t=={args.version}"
    pair = (renderer,)  # Let pip find the matching core from PyPI.
    if args.local:
        core = wheel(args.local / "core")
        pair = (wheel(args.local / "renderer"), core)

    with tempfile.TemporaryDirectory(prefix="m16t-verify-") as directory:
        work = Path(directory)
        python = fresh_python(work / "core")
        install(python, core)
        run(python, "-m", "pip", "check")
        run(python, "-c", CORE_ONLY + PARSE_SAMPLE, args.version)

        python = fresh_python(work / "site")
        install(python, *pair)
        run(python, "-m", "pip", "check")
        run(python, "-c", VERSION_PAIR + PARSE_SAMPLE, args.version)
        install(python, "pytest", ZENSICAL)
        run(python, "-m", "pip", "check")
        run(python, "-m", "pytest", "packages/py.zensical.m16t/tests")
        example = work / "example"
        source = ROOT / "examples/zensical"
        shutil.copytree(source / "docs", example / "docs")
        shutil.copy2(source / "zensical.toml", example)
        run(python, "-m", "zensical", "build", "--clean", "--strict", cwd=example)
        if args.site_output:
            shutil.copytree(example / "site", args.site_output)


if __name__ == "__main__":
    main()
