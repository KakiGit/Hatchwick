# README GIF recorder

Builds two deterministic 1000 × 420, 25 fps README GIFs from the real `App` + `ui::render` at 100 × 21 cells:

- `assets/hatchwick.gif` — ~33-second lifecycle tour with chapter ribbons and an outro card
- `assets/hatchwick-delve.gif` — ~14-second Delve battle + loot-reveal showcase, focused on the Epic + Legendary drop ceremony

## Requirements

- A recent stable Rust toolchain
- Python 3 with the packages in [`requirements.txt`](requirements.txt)
- `ffmpeg` on `PATH`

```sh
python3 -m pip install -r tools/record-gif/requirements.txt

# Lifecycle demo
cargo run --release --features demo-recorder --bin record-demo -- target/demo-frames
python3 tools/record-gif/build_gif.py

# Delve battle + loot reveal
cargo run --release --features demo-recorder --bin record-demo -- --battle target/battle-frames
python3 tools/record-gif/build_battle_gif.py
```

Useful options:

```sh
# Only render check frames + contact-sheet.png into target/demo-preview, skip encoding
python3 tools/record-gif/build_gif.py --preview
python3 tools/record-gif/build_battle_gif.py --preview

# Try a different palette size or output path
python3 tools/record-gif/build_gif.py --max-colors 128 --out /tmp/hatchwick.gif
```

## How it works

1. **`src/recorder.rs`** (compiled only with `--features demo-recorder`) drives the real app with synthetic key presses and ticks.
   - Default mode: cracked egg → hatch → Baby meal/pet → Child evolve/clean → Teen evolve → a finished 4.5-second Catch the Stars round → Adult Spark/Dewdrop/Pebble → Elder → night sleep and sunrise → outro.
   - `--battle` mode: a geared adult with Epic/Legendary gear kites a late-game Delve swarm on the endless biome map, finishes the run with an Epic weapon and Legendary decor drop, then lingers ~7.5 seconds on the animated loot-reveal ceremony.
   - Both write `frames.bin` (13 bytes per cell, 100 × 21 cells, 25 fps) and `manifest.json` (frame count + named beat markers) into their output directory (`target/demo-frames` or `target/battle-frames`).
2. **`build_gif.py` / `build_battle_gif.py`** rasterize each cell grid at 10 × 20 px per cell:
   - half-block scene cells (`▀`) become exact 10 × 10 color rectangles, so pixel art is lossless
   - text uses JetBrains Mono with Noto symbol fallbacks; HUD pips, hearts, and sparkles are drawn directly for crispness
   - chapter pills and the outro card use Pixelify Sans + JetBrains Mono and are composed at 2× before downsampling
   - frames are piped to `ffmpeg` (`palettegen` + `paletteuse`, `dither=none`, `diff_mode=rectangle`) for a clean, compact, infinitely looping GIF

The 21-row terminal height is deliberate: it leaves enough sky for speech bubbles to fit above the adult and elder sprites at 100 columns wide.

## Fonts

The bundled fonts are distributed under the SIL Open Font License 1.1; license texts sit next to each file:

- `PixelifySans.ttf` — The Pixelify Sans Project Authors
- `JetBrainsMono.ttf` — The JetBrains Mono Project Authors
- `NotoSansSymbols.ttf`, `NotoSansSymbols2.ttf` — The Noto Project Authors
