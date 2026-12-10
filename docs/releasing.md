# Building a release

Keep the Cargo workspace version, both Python project versions, the renderer's
exact binding dependency, and the release tag in sync. Refresh the affected
workspace entries in Cargo.lock and run CI before tagging:

```sh
git tag -a v0.0.1 -m "Release 0.0.1"
git push origin v0.0.1
```

The release workflow tests the packaged Rust executables and the installed
matching wheels on their target platforms. It uploads the exact verified
files as workflow artifacts. Download those artifacts and inspect the archive
contents, bundled license notices, wheel metadata, and generated example
before creating the GitHub release. Upload the audited files rather than
rebuilding them after verification. Do not publish to registries as part of
the GitHub-only release.

Rust dependency license texts are collected in
[THIRD_PARTY_NOTICES.txt](https://github.com/mbarakaja/m16t/blob/HEAD/packages/py.m16t.core/THIRD_PARTY_NOTICES.txt).
Update the inventory when the lockfile changes. The native wheel and Rust
bundle include this file; the renderer wheel does not bundle its Python dependencies.

Linux binaries and native wheels target the Ubuntu 22.04 / glibc 2.35
baseline. The release workflow runs on that Linux baseline; Linux support does
not include musl. macOS builds target Intel and Apple Silicon separately.
