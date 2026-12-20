#!/usr/bin/env bash
# Run inside a PyPA manylinux2014 or musllinux_1_2 container.
set -euo pipefail

case "$1" in
  build)
    compatibility=$2
    case "$compatibility" in
      manylinux_2_17) libc=gnu ;;
      musllinux_1_2) libc=musl ;;
      *) echo "Unsupported compatibility policy: $compatibility" >&2; exit 1 ;;
    esac
    target="$(uname -m)-unknown-linux-$libc"
    export RUSTFLAGS=--remap-path-prefix=/io=.
    if [[ "$libc" == musl ]]; then
      # The extension is a shared library loaded by an existing musl process.
      RUSTFLAGS+=' -C target-feature=-crt-static'
    fi
    curl -fsSL https://sh.rustup.rs -o /tmp/rustup-init.sh
    sh /tmp/rustup-init.sh -y --profile minimal --default-host "$target"
    export PATH="$HOME/.cargo/bin:$PATH"
    python=/opt/python/cp311-cp311/bin/python
    "$python" -m pip install --only-binary=:all: maturin==1.14.0
    "$python" -m maturin build --locked --release --interpreter "$python" \
      --target "$target" --compatibility "$compatibility" --auditwheel repair \
      --manifest-path packages/py.m16t.core/Cargo.toml --out dist/core
    auditwheel show dist/core/*.whl
    ;;
  verify)
    tag="cp${2/./}"
    shift 2
    "/opt/python/$tag-$tag/bin/python" scripts/verify_python_wheels.py "$@"
    ;;
  *) echo "Expected build or verify" >&2; exit 1 ;;
esac
