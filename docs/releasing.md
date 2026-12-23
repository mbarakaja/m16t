# Releasing

## Prepare and test a release

Keep the Cargo workspace version, both Python package versions, and the
extension's exact `m16t-core` dependency pin in sync. Refresh the workspace
entries in `Cargo.lock`. Land the aligned version bump on `main`, wait for
CI to pass on that commit, then tag that commit and push the tag. Replace
`X.Y.Z` and `MAIN_COMMIT_SHA` with the version and the SHA that passed CI:

```sh
version=X.Y.Z
git tag -a "v$version" MAIN_COMMIT_SHA -m "Release $version"
git push origin "v$version"
```

The tag push is the only full **Release** workflow run needed in the normal
flow. To test release workflow changes without publishing, optionally run
**Release** manually (`workflow_dispatch`).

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

1. Confirm the shared release gate passed. It requires CI, all four binary
   builds (including Windows), the candidate install tests, and the complete
   wheel-set check. Review the workflow artifacts, including the example site.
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

The CLI and LSP ship together in GitHub Releases. The Linux x86-64 binary
baseline remains Ubuntu 22.04 (glibc 2.35); Intel and Apple Silicon macOS builds
are separate. The Windows x64 MSVC build ships as
`m16t-<version>-windows-x86_64.zip` with both executables at the archive root.
The archives and native wheels include
[THIRD_PARTY_NOTICES.txt](https://github.com/mbarakaja/m16t/blob/HEAD/packages/py.m16t.core/THIRD_PARTY_NOTICES.txt);
update that inventory when the lockfile changes.

On pull requests and release runs, the Windows job extracts its ZIP, checks
both versions, validates the example workspace, and runs the CLI and LSP
integration suites against the extracted executables. On a tag push, the
release workflow uploads the tested archives from that run only after the
shared release gate passes. It does not rebuild the archives for publication.

If a tag run leaves a partial upload, choose **Re-run failed jobs** on the
original run while its tested artifacts are available. Do not choose **Re-run
all jobs**: rebuilding can change archive bytes even when the binaries are
identical, and the publisher will not overwrite an asset with a different
checksum. If the original artifacts are gone or still conflict, release a new
version. If the GitHub Release is still a draft, the job attaches any missing
archives but fails until you review and publish the draft. Then rerun the failed
job to confirm the assets are public.

## Submit or update the WinGet package

Use the **public** GitHub Release ZIP, not the Actions artifact. The WinGet
community package `mbarakaja.m16t` installs both executables. Set `$version` to
the exact published version without the leading `v`, then run:

```powershell
$asset = "m16t-$version-windows-x86_64.zip"
$url = "https://github.com/mbarakaja/m16t/releases/download/v$version/$asset"
Invoke-WebRequest -Uri $url -OutFile $asset
(Get-FileHash -Algorithm SHA256 $asset).Hash
```

1. For the first submission, use [WinGet Create](https://github.com/microsoft/winget-create)
   (`wingetcreate new $url`) or author the version, default-locale, and installer
   manifests directly. Set the package identifier to `mbarakaja.m16t`, the
   publisher to `mbarakaja`, the package name to `m16t`, and the license to MIT.
   For updates, copy the previous accepted manifests into the new version directory
   and update `PackageVersion` in all of them, plus `InstallerUrl` and
   `InstallerSha256` in the installer manifest. Keep the identifier and aliases
   stable so existing users can upgrade.
2. Check that the installer manifest describes a ZIP with two portable nested
   files. Use the computed SHA-256 for the entire ZIP, not for either executable:

   ```yaml
   InstallerType: zip
   NestedInstallerType: portable
   NestedInstallerFiles:
   - RelativeFilePath: m16t.exe
     PortableCommandAlias: m16t
   - RelativeFilePath: m16t-lsp.exe
     PortableCommandAlias: m16t-lsp
   Installers:
   - Architecture: x64
     InstallerUrl: <public release ZIP URL>
     InstallerSha256: <SHA-256 of downloaded ZIP>
   ```

3. Place the files in `manifests/m/mbarakaja/m16t/<version>/` in a fork of
   [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs). Run
   `winget validate --manifest <path-to-version-directory>` on Windows, then
   open a pull request from the fork. Do not replace the published ZIP after
   submitting its checksum; ship a new version if the ZIP needs to change.
4. Once the manifest is merged and listed, install on a clean Windows x64
   machine using `winget install --id mbarakaja.m16t --exact --source winget`.
   Open a fresh terminal and check `m16t --version` and `m16t-lsp --version`.
   From a checkout, run `m16t validate --workspace examples/zensical/docs --json`
   and confirm `"valid": true`. Launch `m16t-lsp` over stdio in a Markdown LSP
   client and confirm the `initialize` request succeeds. With the previous
   version installed, repeat the checks after `winget upgrade --id mbarakaja.m16t
   --exact --source winget` when a second catalog version is available.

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
