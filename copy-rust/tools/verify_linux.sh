#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
IMAGE="${RUST_IMAGE:-rust:1.98-slim}"
PLATFORM="${PLATFORM:-linux/amd64}"

docker run --rm \
  --platform "$PLATFORM" \
  -v "$ROOT":/work \
  -w /work \
  -e CARGO_TARGET_DIR=/tmp/target-linux \
  "$IMAGE" \
  sh -euc '
    rustc --version
    cargo build --release --offline
    cargo test --offline
    /tmp/target-linux/release/closedxml-formula --version
    /tmp/target-linux/release/closedxml-formula parse "SUM(A1:B2)"
    /tmp/target-linux/release/closedxml-formula references "Sheet1!A1 + INDIRECT(B2)" --json
  '
