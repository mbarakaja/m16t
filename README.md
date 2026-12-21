# Markdown Specs Kit (m16t)

Validate, link, and render Markdown specs. m16t gives Markdown documents
stable IDs for requirements, decisions, guideline rules, and terms, and uses
one Rust engine across the CLI, editor language server, and Zensical renderer.

## Install

On Apple Silicon or Intel macOS, install both the CLI and language server
with Homebrew:

```sh
brew tap mbarakaja/tap
brew trust --formula mbarakaja/tap/m16t
brew install mbarakaja/tap/m16t
```

Homebrew 7 requires the trust step for third-party formulae. Skip it if your
older Homebrew version doesn't have `brew trust`. To upgrade, run
`brew update` followed by `brew upgrade mbarakaja/tap/m16t`.

For a manual installation, download the CLI and LSP bundle for your platform from
[GitHub Releases](https://github.com/mbarakaja/m16t/releases). Extract the
archive and put `m16t` and `m16t-lsp` on your `PATH`.

Release targets: Linux x86-64 (Ubuntu 22.04 / glibc 2.35 baseline), macOS Intel,
macOS Apple Silicon, and Windows x64.

On Windows x64, once the package is available in the WinGet community catalog,
install both commands with:

```powershell
winget install --id mbarakaja.m16t --exact --source winget
```

Open a new terminal to run `m16t` and `m16t-lsp`. To update both, run the same
command with `upgrade` instead of `install`. If WinGet cannot find the package,
use the Windows ZIP from GitHub Releases when available.

To build from source instead, use stable Rust and run:

```sh
cargo install --locked --path apps/rs.m16t-cli
cargo install --locked --path apps/rs.m16t-lsp
```

## Use

```sh
m16t validate
m16t validate document docs/spec.md --json
m16t query graph EXPORT-SPEC-001/REQ-001
```

For editor integration, configure your Markdown LSP client to launch
`m16t-lsp` over stdio and pass the workspace root. No workspace config is
required. See the [documentation](docs/index.md) for syntax, optional
`m16t.toml` discovery settings, CLI commands, and LSP capabilities.

## Render with Zensical

Once the PyPI release is available, install the extension in an environment
that already has Zensical:

```sh
python -m pip install zensical-m16t
python -m pip check
```

Pip selects the matching `m16t-core` wheel automatically. No Rust, Cargo, CLI,
or language server is required. See the [platform matrix](docs/tools/zensical.md#supported-platforms).

Enable `zensical_m16t` in your site configuration. See the
[renderer guide](packages/py.zensical.m16t/README.md) and
[Python binding API](packages/py.m16t.core/README.md). Try the bundled example:

```sh
(cd examples/zensical && zensical build --clean --strict)
```

## Preview the documentation

From the repository root, with Python 3.12:

```sh
python3.12 -m venv .venv-docs
. .venv-docs/bin/activate
python -m pip install 'zensical==0.0.71' zensical-m16t
python -m zensical serve
```

Open <http://localhost:8000/>. To check the site before submitting changes, run
`python -m zensical build --clean --strict`. This builds the repository docs
from `docs/` into `site/`. To preview from a checkout before the PyPI release,
build and install the local wheels using the steps below. The traceability
demo under `examples/zensical/` is a separate site.

The [Documentation workflow](.github/workflows/docs.yml) checks pull requests
targeting `main`. On pushes to `main`, it publishes the same validated build to
[GitHub Pages](https://mbarakaja.github.io/m16t/).

## Develop

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace --all-targets
cargo llvm-cov --locked --workspace --all-targets --lcov --output-path rust.lcov

python3.12 -m venv .venv
. .venv/bin/activate
python -m pip install build coverage maturin pytest ruff zensical==0.0.71
ruff check
maturin build --locked --release --manifest-path packages/py.m16t.core/Cargo.toml --out dist
python -m build --wheel --outdir dist packages/py.zensical.m16t
python -m pip install dist/*.whl
python -m pip check
python -m coverage run --branch --source=zensical_m16t -m pytest packages/py.zensical.m16t/tests
python -m coverage report --include='*/zensical_m16t/presentation.py' --fail-under=80
(cd examples/zensical && zensical build --clean --strict)
```

Use an empty `dist/` when changing Python versions. `cargo llvm-cov` is
provided by the `cargo-llvm-cov` tool. See [release instructions](docs/releasing.md)
for build and artifact verification.

Licensed under [MIT](LICENSE).
