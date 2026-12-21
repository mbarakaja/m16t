# Getting started

This guide walks through installing m16t, creating a minimal set of connected
Markdown specifications, and validating them from the command line.

## Install

### Homebrew on macOS

The [m16t tap](https://github.com/mbarakaja/homebrew-tap) installs both the CLI
and language server on Apple Silicon and Intel Macs:

```sh
brew tap mbarakaja/tap
brew trust --formula mbarakaja/tap/m16t
brew install mbarakaja/tap/m16t
```

Homebrew 7 requires the trust step for third-party formulae. Skip it if your
older Homebrew version doesn't have `brew trust`.

To upgrade both tools:

```sh
brew update
brew upgrade mbarakaja/tap/m16t
```

### GitHub Releases

Download the `m16t` CLI and `m16t-lsp` language server archive for your platform
from [GitHub Releases](https://github.com/mbarakaja/m16t/releases), extract it,
and place both binaries on your `PATH`.

Release targets are Linux x86-64 (Ubuntu 22.04 / glibc 2.35 baseline), macOS Intel,
macOS Apple Silicon, and Windows x64.

### Install with WinGet on Windows x64

Once the package is available in the WinGet community catalog, install the CLI
and language server together:

```powershell
winget install --id mbarakaja.m16t --exact --source winget
```

Open a new terminal to pick up the `m16t` and `m16t-lsp` aliases. To update both:

```powershell
winget upgrade --id mbarakaja.m16t --exact --source winget
```

If the package is not listed yet, use the Windows ZIP from GitHub Releases when
available.

### Build from source

With a stable Rust toolchain:

```sh
cargo install --locked --path apps/rs.m16t-cli
cargo install --locked --path apps/rs.m16t-lsp
```

### Verify the installation

```sh
m16t --version
m16t-lsp --version
```

## Create your first connected specs

Create a `docs/` directory with a product requirements document (PRD), an
architecture decision record (ADR), and a terminology page.

### 1. Define a product requirement

Create `docs/export-prd.md` with required frontmatter and a `:rc:` requirement
declaration (see [How to define a requirement](how-to.md#how-to-define-a-requirement)
for all supported styles):

```markdown title="docs/export-prd.md" linenums="1"
---
id: EXPORT-PRD-001
type: prd
title: Order exports
version: 1.0.0
owner: product-team
updated_at: 2026-01-15
status: draft
---

# Order exports

## Export reports as CSV :rc:REQ-001

A :tr:acme.orders.export allows admins to download order history as CSV.
```

### 2. Record a technical decision

Create `docs/export-adr.md` with a `:dc:` decision declaration that references
the requirement using `:rr:` (see
[How to record a decision](how-to.md#how-to-record-a-decision) for more styles):

```markdown title="docs/export-adr.md" linenums="1"
---
id: EXPORT-ADR-001
type: adr
title: CSV export format
version: 1.0.0
owner: platform-team
updated_at: 2026-01-15
status: draft
depends_on:
  - EXPORT-PRD-001
---

# CSV export format

## Use RFC 4180 CSV :dc:D1

The export endpoint implements :rr:EXPORT-PRD-001/REQ-001 using RFC 4180 CSV so
files open directly in common spreadsheet applications.
```

### 3. Define shared terminology

Create `docs/terminology.md`. Ordinary Markdown pages that only define terms do
not need frontmatter:

```markdown title="docs/terminology.md" linenums="1"
# Terminology

## :td:acme.orders.export Order export

An Order export is a downloadable snapshot of a tenant's order history.
```

## Validate and query the workspace

Run `m16t validate` from the repository root:

```sh
m16t validate
```

m16t discovers Markdown files below the workspace root, checks frontmatter and
marker syntax, verifies that IDs are unique, and resolves every cross-document
reference.

Next, inspect how `EXPORT-PRD-001/REQ-001` is connected to other documents:

```sh
m16t query graph EXPORT-PRD-001/REQ-001
```

You can also list documents by type or look up a term:

```sh
m16t query documents --type prd
m16t query term acme.orders.export
```

Add `--json` to any command for machine-readable output.

## Configure workspace discovery (optional)

By default, m16t scans all Markdown files under the workspace root while
ignoring hidden paths and common build or dependency directories. To narrow or
customize discovery, add an `m16t.toml` file at the repository root:

```toml
[workspace]
includes = ["docs/", "rfcs/"]
excludes = ["docs/drafts/", "**/archive/"]
```

All paths and globs in `m16t.toml` are relative to the workspace root.

## Next steps

- Read the [How-to](how-to.md) guide for all ways to create specs, define
  requirements, record decisions, and write guideline rules.
- Browse the [Frontmatter](reference/frontmatter.md),
  [Markers](reference/markers.md), and [Documents](reference/documents/index.md)
  references.
- Connect your editor with the [language server](tools/lsp.md) or publish a site
  with the [Zensical renderer](tools/zensical.md).
