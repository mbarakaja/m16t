# Releasing

## Prepare and test a release

Keep the Cargo workspace version, both Python package versions, and the
extension's exact `m16t-core` dependency pin in sync. Refresh the workspace
entries in `Cargo.lock`. Run the **Release** workflow manually on the branch
to build and verify candidates without publishing, then tag the verified
commit:

```sh
git tag -a v0.0.1 -m "Release 0.0.1"
git push origin v0.0.1
```

The tag run checks version alignment and produces one universal
`zensical-m16t` wheel and seven `m16t-core` wheels. The PyO3 bindings use the
CPython 3.11 stable ABI (`abi3`). The same macOS arm64 wheel passed the extension
suite and strict example build on CPython 3.11–3.14 in local testing. The
release workflow still exercises all 28 combinations in the
[platform matrix](tools/zensical.md#supported-platforms) before publishing.
Linux builds and tests run in the actual glibc 2.17 and musl 1.2 compatibility
environments; maturin audits and repairs native dependencies for the requested
wheel policy.

## Configure and approve PyPI publication

Set up these GitHub Actions environments and PyPI Trusted Publishers before
pushing a release tag:

| PyPI project | GitHub environment |
| --- | --- |
| `m16t-core` | `pypi-core` |
| `zensical-m16t` | `pypi-renderer` |

In GitHub, require reviewers and restrict deployment to release tags (`v*`)
for both environments. Protect creation of those tags with a repository
ruleset. In PyPI configure each Trusted Publisher for owner `mbarakaja`, repo
`m16t`, workflow `release.yml`, and its corresponding environment. Use a
pending publisher for any project that does not yet exist. No PyPI token is
required.

1. Confirm CI, all candidate install tests, and the complete wheel-set check
   have passed. Review the workflow artifacts, including the example site.
2. Approve `pypi-core`. The job publishes only tested wheels and waits until
   PyPI reports every required core wheel with the expected SHA-256 digest.
3. Approve `pypi-renderer` once the core job succeeds. It publishes the exact
   tested universal wheel. Neither job rebuilds anything.
4. Confirm the final matrix passes. Every job installs the tagged versions
   from PyPI into fresh environments, verifies the standalone engine and
   `pip check`, runs the extension tests, and builds `examples/zensical`
   with `--clean --strict`.

## Resume a partial PyPI release

Re-run **failed jobs** in the original tag run while its tested artifacts are
still available. Approve the protected environments again if prompted. The
publishing jobs compare any files already on PyPI with the original artifacts,
reject unexpected, different, or yanked files, and upload only missing files.
If the final verification fails after publication, investigate and re-run the
failed verification jobs for transient failures. Do not re-tag or rebuild and
try to replace files at the same version. If the original artifacts are gone,
files conflict, or the published content is faulty, correct the problem and
release a new version of both packages. Consider yanking a broken release so
pip does not select it by default.

## GitHub Release binaries

The CLI and LSP still ship separately in GitHub Releases. Their Linux x86-64
binary baseline remains Ubuntu 22.04 (glibc 2.35); Intel and Apple Silicon macOS
builds are separate. Download, inspect, and attach the tested archives from the
workflow instead of rebuilding them. The archives and native wheels include
[THIRD_PARTY_NOTICES.txt](https://github.com/mbarakaja/m16t/blob/HEAD/packages/py.m16t.core/THIRD_PARTY_NOTICES.txt);
update that inventory when the lockfile changes.

## Update the Homebrew formula

After publishing the GitHub Release, download its two verified macOS archives
and compute their SHA-256 checksums. Replace `X.Y.Z` with the release version:

```sh
version=X.Y.Z
gh release download "v$version" --repo mbarakaja/m16t --pattern "*-macos-*.tar.gz"
shasum -a 256 "m16t-$version-macos-arm64.tar.gz" "m16t-$version-macos-x86_64.tar.gz"
```

1. In [`Formula/m16t.rb`](https://github.com/mbarakaja/homebrew-tap/blob/main/Formula/m16t.rb),
   update the URL and checksum in both the `on_arm` and `on_intel` blocks.
   Homebrew infers the formula version from the archive filename. Use the
   published archives; do not rebuild or replace them for the tap.
2. Publish the formula update to the tap's `main` branch. Check the tap's
   **Test Homebrew install** workflow. Clean Apple Silicon and Intel runners
   install the formula, run `brew test`, and verify that both commands are on
   `PATH` and report the formula version. The workflow also tests upgrades
   when the previous formula targets a different version.

The workflow verifies the formula; it does not publish it. Homebrew users
pick up the updated formula with `brew update` and install the new binaries
with `brew upgrade mbarakaja/tap/m16t`.
