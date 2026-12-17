# README GIF recorder

Builds `assets/hatchwick.gif`: a 1000 × 420, 25 fps, ~33-second looping tour of Hatchwick. It is a deterministic capture of the real `App` + `ui::render` at 100 × 21 cells, with chapter ribbons and an outro card drawn by the compositor.

## Requirements

- A recent stable Rust toolchain
- Python 3 with the packages in [`requirements.txt`](requirements.txt)
- `ffmpeg` on `PATH`

```sh
python3 -m pip install -r tools/record-gif/requirements.txt
cargo run --release --features demo-recorder --bin record-demo -- target/demo-frames
python3 tools/record-gif/build_gif.py
```

Useful options:

```sh
# Only render check frames + contact-sheet.png into target/demo-preview, skip encoding
python3 tools/record-gif/build_gif.py --preview

# Try a different palette size or output path
python3 tools/record-gif/build_gif.py --max-colors 128 --out /tmp/hatchwick.gif
```

## How it works

1. **`src/recorder.rs`** (compiled only with `--features demo-recorder`) drives the real app with synthetic key presses and ticks: cracked egg → hatch → Baby meal/pet → Child evolve/clean → Teen evolve → a finished 4.5-second Catch the Stars round → Adult Spark/Dewdrop/Pebble → Elder → night sleep and sunrise → outro. It writes:
   - `target/demo-frames/frames.bin`: 13 bytes per cell (`char`, `fg`, `bg`, `bold`), 100 × 21 cells per frame, 25 frames per second
   - `target/demo-frames/manifest.json`: frame count and named beat markers
2. **`build_gif.py`** rasterizes each cell grid at 10 × 20 px per cell:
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
