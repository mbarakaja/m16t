# Markdown Specs Kit (m16t)

Validate, link, and render Markdown specs. m16t gives Markdown documents
stable IDs for requirements, decisions, guideline rules, and terms, and uses
one Rust engine across the CLI, editor language server, and Zensical renderer.

## Install

Download the CLI and LSP bundle for your platform from
[GitHub Releases](https://github.com/mbarakaja/m16t/releases). Extract the
archive and put `m16t` and `m16t-lsp` on your `PATH`.

Supported targets: Linux x86-64 (Ubuntu 22.04 / glibc 2.35 baseline), macOS Intel,
and macOS Apple Silicon. Windows is not in the release matrix.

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

Download the native wheel matching your system and CPython version (3.11–3.14)
and the universal renderer wheel from the same release. In a fresh virtual
environment, with only the matching native wheel in the current directory:

```sh
python -m pip install ./m16t_core-0.0.1-*.whl ./zensical_m16t-0.0.1-py3-none-any.whl zensical
python -m pip check
```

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
python -m pip install 'zensical==0.0.71'
python -m zensical serve
```

Open <http://localhost:8000/>. To check the site before submitting changes, run
`python -m zensical build --clean --strict`. This builds the repository docs
from `docs/` into `site/`. The traceability demo under `examples/zensical/`
is a separate site and needs the renderer wheels described above.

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
