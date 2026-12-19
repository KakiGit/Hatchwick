#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
TERMFORGE="${TERMFORGE_PATH:-$ROOT/../termforge}"

blender --background --python "$ROOT/tools/blender/build_termagotchi.py"
cargo run --manifest-path "$TERMFORGE/Cargo.toml" --release --example sprite_pipeline -- \
  "$ROOT/assets/models/termagotchi.tmesh" "$ROOT/assets/sprites"
