#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo bench --bench parse
cargo bench --bench memory
