#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DIST="$ROOT/dist"
IMAGE="${RUST_IMAGE:-rust:1.98-slim}"
PLATFORM="${PLATFORM:-linux/amd64}"
VERSION="${VERSION:-$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)}"
mkdir -p "$DIST"

# Deterministic source package; no compilation or target-platform build.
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

( cd "$DIST" && shasum -a 256 "closedxml-parser-${VERSION}-src.tar.gz" > SHA256SUMS )
echo "source package written to $DIST/closedxml-parser-${VERSION}-src.tar.gz"
