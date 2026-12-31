#!/usr/bin/env bash
# EVAL-ID reproduction: schema check, seed scoring on proven Atom outputs,
# and package hash verification. Rust standard library only, no network
# beyond the one-time toolchain install. No Python anywhere.
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"

echo "== 1. Tests =="
cargo test --release --quiet

echo
echo "== 2. Schema check: 30 seed tasks, 10 per register =="
cargo run --release --quiet -- check data/seed_tasks.jsonl

echo
echo "== 3. Score the two proven SMAR Atom outputs (30 Dec 2026 bench) =="
echo "Expected: id-formal-ringkas-01 PASS, id-formal-surat-02 FAIL, 28 MISSING, TOTAL 1/30"
cargo run --release --quiet -- score data/seed_tasks.jsonl results/sample_predictions_atom_proven.jsonl

echo
echo "== 4. Verify package hashes =="
if command -v sha256sum >/dev/null 2>&1; then
  sha256sum -c MANIFEST.sha256
else
  shasum -a 256 -c MANIFEST.sha256
fi

echo
echo "OK. MISSING means not run, never zero quality. See BASELINES.md."
