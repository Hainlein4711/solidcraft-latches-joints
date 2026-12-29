#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
CLI="${SOLIDCRAFT_CLI:-solidcraft-cli}"
(cd crate && cargo test --quiet && cargo build --release --target wasm32-unknown-unknown)
wasm-tools component new crate/target/wasm32-unknown-unknown/release/latches_joints.wasm -o latches-joints/latches-joints.wasm
"$CLI" plugin check latches-joints
"$CLI" plugin test latches-joints --require-cases
rm -f latches-joints.zip
(cd latches-joints && zip -rq ../latches-joints.zip plugin.json latches-joints.wasm icons)
echo "done: latches-joints.zip"
