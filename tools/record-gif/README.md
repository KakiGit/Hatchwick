# Termagotchi README GIFs

Builds the deterministic 1000 × 420, 25 fps lifecycle tour (`assets/termagotchi.gif`) from the real app + UI at 100 × 21 cells, plus the 1000 × 626, 20 fps shell + Journal showcase (`assets/shells-journal.gif`) at 100 × 28 cells.

Shared cell rasterization, chapter pills, fonts, and GIF encoding live in **[termrec](https://github.com/KakiGit/termrec)**. This folder keeps only the Termagotchi lifecycle storyboard and outro card.

## Requirements

- A recent stable Rust toolchain
- Python 3.10+, `ffmpeg` on `PATH`, and the `termrec` toolkit:

```sh
python3 -m pip install -r tools/record-gif/requirements.txt
# or, for local development beside the repos:
python3 -m pip install -e ../termrec
```

## Build

```sh
cargo run --release --features demo-recorder --bin record-demo -- target/demo-frames
python3 tools/record-gif/build_gif.py
```

Useful options:

```sh
# Only render check frames + contact-sheet.png into target/demo-preview, skip encoding
python3 tools/record-gif/build_gif.py --preview

# Try a different palette size or output path
python3 tools/record-gif/build_gif.py --max-colors 128 --out /tmp/termagotchi.gif
```

## Shell + Journal showcase

```sh
cargo run --release --features demo-recorder --bin record-styles -- target/style-frames
python3 tools/record-gif/build_styles_gif.py
```

This second capture switches skins directly inside the recording harness, so the `T` style picker menu is never shown. It cycles from the default Meadow Mint through Berry Pop, Sky Scout, Honey Sun, Twilight Plum and Frameless, returns to Meadow Mint, then opens the Pocket Journal with `J` and visits Badges, Guide, and Wishes. A caption strip below the terminal labels each shell and explains the Journal tour.

Useful options mirror the lifecycle script: `--preview` writes QA frames plus a contact sheet to `target/style-preview`, while `--out` and `--max-colors` control the GIF.

## How it works

1. **`src/recorder.rs`** (compiled only with `--features demo-recorder`) drives the real app at 25 fps with synthetic key presses: cracked egg → hatch → Baby meal/pet → Child evolve/clean → Teen evolve → a finished 4.5-second Catch the Stars round → Adult Spark/Dewdrop/Pebble → Elder → night sleep and sunrise → outro. It writes `frames.bin` (13 bytes per cell, 100 × 21 cells) and `manifest.json` into `target/demo-frames/`.
2. **`build_gif.py`** loads the capture through `termrec`, adds the chapter ribbons, adult-form flash, and outro card, then encodes with `ffmpeg` (`palettegen` + `paletteuse`, `dither=none`, `diff_mode=rectangle`).

The 21-row terminal height is deliberate: it leaves enough sky for speech bubbles to fit above the adult and elder sprites at 100 columns wide.
