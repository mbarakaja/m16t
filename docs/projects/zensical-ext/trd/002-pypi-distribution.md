---
id: ZENSICAL-EXT-TRD-002
type: trd
title: PyPI distribution
version: 0.1.0
owner: zensical-ext-engineering
updated_at: 2026-12-20
status: draft
depends_on:
  - ZENSICAL-EXT-PRD-001
  - ZENSICAL-EXT-TRD-001
---

# PyPI distribution

Defines how `m16t-core` and `zensical-m16t` are built, verified, and published on PyPI so users can install the extension with `python -m pip install zensical-m16t` without a Rust toolchain.

## Build and packaging

### :rc:TECH-001 Split native engine and pure-Python extension into separate PyPI packages

Package the compiled Rust bindings (`m16t-core`) and the Zensical extension (`zensical-m16t`) as two separate PyPI distributions at the same release version, with `zensical-m16t` pinning `m16t-core==<version>`.

??? info "How it works & reasoning"
    **How it works:** `m16t-core` is built with `maturin` + `PyO3` as platform-specific binary wheels containing the compiled Rust core and Python bindings. `zensical-m16t` is built with `hatchling` as a single universal pure-Python wheel (`py3-none-any`) with no native binaries. When a user runs `pip install zensical-m16t`, `pip` automatically selects the matching `m16t-core` wheel for their OS, CPU, and Python version; Python apps that only need the parser can run `pip install m16t-core` without Zensical.

    **Reasoning:** Lets Python applications adopt `m16t-core` without pulling in Zensical, keeps `zensical-m16t` as a single universal wheel, and prevents runtime mismatches between the extension and native bindings.

### :rc:TECH-002 Match Zensical's supported platforms and CPython versions with prebuilt wheels

Build precompiled native `m16t-core` wheels targeting the CPython 3.11 stable ABI (`abi3`) across all platforms where Zensical publishes wheels—macOS (`x86-64`, `arm64`), Linux `glibc 2.17+` (`x86-64`, `arm64`), Linux `musl 1.2+` (`x86-64`, `arm64`), and Windows (`x64`)—and verify across CPython 3.11–3.14.

??? info "How it works & reasoning"
    **How it works:** GitHub Actions compiles 7 `abi3` native wheels per release: native macOS (`macos-15-intel`, `macos-15`) and Windows (`windows-2025`) runners build their respective wheels, while Linux x86-64 and ARM64 runners build and audit wheels inside official `manylinux2014` (`glibc 2.17`) and `musllinux_1_2` (`musl 1.2`) containers via `maturin`. Every target is then tested across CPython 3.11, 3.12, 3.13, and 3.14 (28 combinations) with real imports, parsing, `pip check`, and a strict Zensical build.

    **Reasoning:** Users should be able to run `pip install zensical-m16t` anywhere Zensical runs—including older glibc Linux CI runners, Alpine (musl) containers, Apple Silicon/Intel Macs, and Windows x64—without installing Rust, Cargo, the CLI, or the LSP. Using `abi3` yields one native wheel per platform instead of multiplying builds per Python minor version, while excluding platforms outside Zensical's matrix bounds CI cost.

## PyPI publication

### :rc:TECH-003 Authenticate GitHub Actions to PyPI via Trusted Publishing (OIDC)

Publish both packages from GitHub Actions using PyPI Trusted Publishers (OIDC) tied to protected GitHub release environments (`pypi-core` and `pypi-renderer`) rather than username/password credentials or long-lived PyPI API tokens.

??? info "How it works & reasoning"
    **How it works:** On PyPI, each project (`m16t-core` and `zensical-m16t`) is registered with a Trusted Publisher (or Pending Publisher before the first release) bound to owner `mbarakaja`, repo `m16t`, workflow `release.yml`, and its GitHub environment (`pypi-core` or `pypi-renderer`). Both GitHub environments require manual reviewer approval and only run on release tags (`v*`). Once approved, GitHub Actions mints a short-lived OIDC token automatically and exchanges it with PyPI to upload the wheels—no username, password, or secret token is stored in GitHub.

    **Reasoning:** PyPI does not allow password-based uploads from CI, and static API tokens are a credential-leak risk. Trusted Publishing eliminates stored secrets and enforces human approval before publication.

### :rc:TECH-004 Publish verified wheels in dependency order without rebuilding

Upload the exact wheel artifacts that passed CI verification in dependency order—all `m16t-core` wheels first, then `zensical-m16t`—and verify fresh `pip install` from PyPI across the full 28-combination matrix afterward.

??? info "How it works & reasoning"
    **How it works:** Release publish jobs download the already-tested wheel artifacts from earlier workflow jobs without recompiling. The `pypi-core` job verifies SHA-256 digests, uploads only missing `m16t-core` wheels (allowing safe resume of partial publishes), and polls PyPI until all 7 core wheels are live with matching digests. Only then does `pypi-renderer` upload the universal `zensical-m16t` wheel, followed by post-publish matrix jobs that install both packages fresh from PyPI and run tests.

    **Reasoning:** Publishing without rebuilding guarantees users receive the exact binaries that passed tests, publishing `m16t-core` first ensures `zensical-m16t`'s pinned dependency is immediately installable, and post-publish matrix checks catch PyPI metadata or missing-wheel issues right away.
