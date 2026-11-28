#!/usr/bin/env bash
# The gate: format, lint as errors, tests. Red = not done. Run after every change.
set -euo pipefail
cd "$(dirname "$0")/.."
echo "== fmt";    cargo fmt --all -- --check
echo "== clippy"; cargo clippy --all-targets --quiet -- -D warnings
echo "== test";   cargo test --quiet 2>&1 | grep -E "^test result|panicked|FAILED|error(\[|:)" || true
# cargo test's own exit code decides; the grep above is only for a readable summary.
cargo test --quiet >/dev/null 2>&1
echo "== gate green"
