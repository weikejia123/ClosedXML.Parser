#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DIST="$ROOT/dist"
IMAGE="${RUST_IMAGE:-rust:1.98-slim}"
PLATFORM="${PLATFORM:-linux/amd64}"
VERSION="${VERSION:-$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)}"
cd "$ROOT"
mkdir -p "$DIST"

# Deterministic source package (no target/, no .git, no previous dist/).
docker run --rm \
  --platform "$PLATFORM" \
  -v "$ROOT":/work \
  -v "$DIST":/dist \
  -e VERSION="$VERSION" \
  "$IMAGE" \
  sh -euc '
    cd /work
    tar --sort=name \
        --mtime="2026-12-22 00:00:00Z" \
        --owner=0 --group=0 --numeric-owner \
        --exclude=target --exclude=.git --exclude=dist \
        -cf "/dist/closedxml-parser-${VERSION}-src.tar.gz" .
  '

# Linux x86_64 runtime package.
docker run --rm \
  --platform "$PLATFORM" \
  -v "$ROOT":/work \
  -v "$DIST":/dist \
  -e CARGO_TARGET_DIR=/tmp/target-linux \
  -e VERSION="$VERSION" \
  "$IMAGE" \
  sh -euc '
    cd /work
    cargo build --release --offline
    PKG="/dist/closedxml-parser-${VERSION}-linux-x86_64"
    rm -rf "$PKG"
    mkdir -p "$PKG/docs"
    cp /tmp/target-linux/release/closedxml-formula "$PKG/"
    cp README.md LICENSE NOTICE "$PKG/"
    cp docs/ast-json-contract.md docs/ast-json-schema.json docs/build.md "$PKG/docs/"
    cd "$PKG"
    ./closedxml-formula --version
    ./closedxml-formula parse "SUM(A1:B2)"
    tar --sort=name \
        --mtime="2026-12-22 00:00:00Z" \
        --owner=0 --group=0 --numeric-owner \
        -cf "/dist/closedxml-parser-${VERSION}-linux-x86_64.tar.gz" .
  '

( cd "$DIST" && shasum -a 256 *.tar.gz | tee SHA256SUMS )
echo "packages written to $DIST"
