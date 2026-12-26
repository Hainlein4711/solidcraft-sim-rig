#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
CLI="${SOLIDCRAFT_CLI:-solidcraft-cli}"
(cd crate && cargo test --quiet && cargo build --release --target wasm32-unknown-unknown)
wasm-tools component new crate/target/wasm32-unknown-unknown/release/sim_rig.wasm -o sim-rig/sim-rig.wasm
"$CLI" plugin check sim-rig
"$CLI" plugin test sim-rig --require-cases
SOLIDCRAFT_CLI="$CLI" node scripts/check-reuse.mjs sim-rig
rm -f sim-rig.zip
(cd sim-rig && zip -rq ../sim-rig.zip plugin.json sim-rig.wasm icons)
echo "done: sim-rig.zip"
