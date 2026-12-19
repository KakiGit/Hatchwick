<h1 align="center">✦ Termagotchi</h1>

<p align="center"><em>A cozy pixel-art companion that lives in your terminal — hatch an egg, raise it through six life stages, keep it happy, and play Catch the Stars.</em></p>

<p align="center">
  <a href="https://github.com/KakiGit/Termagotchi/actions/workflows/ci.yml"><img src="https://github.com/KakiGit/Termagotchi/actions/workflows/ci.yml/badge.svg" alt="CI status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-ff9ec4.svg" alt="MIT license"></a>
  <img src="https://img.shields.io/badge/rust-2024-orange.svg" alt="Rust 2024">
  <img src="https://img.shields.io/badge/dependencies-2-8fe3d1.svg" alt="Termforge + crossterm">
  <a href="https://github.com/sponsors/KakiGit"><img src="https://img.shields.io/badge/%E2%99%A5-Sponsor-ff69b4?logo=github&logoColor=white" alt="Sponsor KakiGit"></a>
</p>

<p align="center">
  <img src="assets/termagotchi.gif" alt="Termagotchi demo: Mochi hatches and grows from Egg to Elder, plays Catch the Stars, and sleeps under the stars in the terminal." width="1000">
</p>

> **Hatch** a new companion. Raise it through six life stages over about 48 hours. Feed it, play with it, keep it clean and well-rested — right inside your terminal, powered by [Termforge](https://github.com/KakiGit/termforge).

<p align="center">
  <a href="#quick-start"><strong>▶ Play now</strong></a>
  &nbsp;·&nbsp;
  <a href="https://github.com/sponsors/KakiGit"><strong>♥ Sponsor Termagotchi</strong></a>
</p>

---

## ✨ Why you'll love Termagotchi

| | |
| --- | --- |
| 🥚 **A pet that grows with you** | Egg → Baby → Child → Teen → Adult → Elder over ~48 real hours. Every hatch rolls its own name, palette, and personality. |
| 🍓 **Care that feels alive** | Feed, treat, play, clean, sleep, heal, train, and pet. Needs show through expressions, thought bubbles, particles, weather-like ambience, and a living pixel meadow — not a spreadsheet. |
| 🎮 **Catch the Stars** | An 18-second pixel mini-game with a gliding basket, fruit, stars, and rocks. |
| 🕰️ **Forgiving offline time** | Needs decay at half speed while you are away (capped at 8h); age keeps moving. Large gaps and laptop suspends get the same gentle policy with a “Welcome back” summary. |
| 🐣 **Three adult forms** | Training and care mistakes decide whether your pet becomes a **Spark**, **Dewdrop**, or **Pebble** — each with its own palette and adult/elder art. |
| 💾 **Crash-safe saves** | Versioned checksummed text saves, atomic writes, backup recovery, and automatic migration from legacy pre-rename saves. |
| 🪶 **Tiny and fast** | Written in Rust 2024 with original pixel art, powered by [Termforge](https://github.com/KakiGit/termforge) and `crossterm` — just two direct crates. |

---

<a id="quick-start"></a>

## ▶ Quick start

**Requirements:** a recent stable Rust toolchain (edition 2024) and a terminal at least **50 × 13** cells. Truecolor is recommended; `NO_COLOR=1` gives a readable monochrome pixel ramp. Linux, macOS, and Windows terminals are supported by the crossterm layer. GPU acceleration uses headless EGL/GLES when available (Unix) for the entire game; otherwise the whole game runs on the CPU renderer.

```sh
# Run straight from source
cargo run --release

# Or install onto your PATH
cargo install --path .
termagotchi
```

```text
termagotchi [--save <PATH>]

    --save <PATH>    Use a specific save file
    -h, --help       Show help
    -V, --version    Show the version
```

### Make it look sharper

- **Zoom out / use a smaller terminal font** to give Termagotchi more cells — the layout and pixel scenes scale with the grid.
- **HD 2×2 quadrant pixels are the default for the whole game.** Set `TERMFORGE_RESOLUTION=half` to switch the entire game to classic half-block cells (`1×2`) in one step.
- **GPU acceleration is automatic for the whole game.** Set `TERMFORGE_GPU=0` to force the CPU renderer everywhere (useful for remote sessions or debugging).
- `TERMFORGE_GRAPHICS=cell` disables Kitty graphics when you want plain cell output.
- `TERMAGOTCHI_REDUCED_MOTION=1` calms ambient animations.
- `TERMFORGE_DEBUG=1` starts with the `F3` diagnostics overlay visible.

> Legacy pre-rename engine variables and saves are still detected automatically where applicable.

> **A note on tmux and font size:** tmux/nested tmux cannot change your terminal font — panes inherit the outer emulator's font. For higher resolution, zoom or shrink the terminal font in your emulator profile, or use a larger grid. See [the Termforge engine notes](https://github.com/KakiGit/termforge/blob/main/docs/ENGINE.md) for the technical details.

---

## 🎮 Controls

| Input | Action |
| --- | --- |
| `1` | **Meal** — restores satiety, adds a little weight |
| `2` | **Treat** — boosts happiness, costs a little health and weight |
| `3` | **Play** — start *Catch the Stars* (Child or older) |
| `4` | **Clean** — restores hygiene |
| `5` | **Sleep / wake** — recovers energy; the scene turns to night |
| `6` | **Medicine** — treats illness; serious illness needs two doses |
| `7` | **Train** — raises discipline (Child or older) |
| `8` | **Pet** — raises bond and a little happiness |
| `W` `A` `S` `D` / arrows | Catch the Stars: move basket |
| `H` / `?` | Help |
| `S` | Save now |
| `Q` | Quit confirmation (`Y` saves and quits, `N` goes back) |
| `Ctrl-C` | Open quit confirmation |
| `Esc` | Abort mini-game, close help, cancel a prompt |
| **Mouse click** | Main screen: click care actions |
| `F3` | Toggle engine debug overlay (FPS, frame stages, input latency, backend, resolution) |

All blocked actions explain themselves in the hint line.

---

## 🐣 How the pet works

- **Lifecycle:** Egg (1m) → Baby (10m) → Child (1h) → Teen (4h) → Adult (24h) → Elder (48h), about 48 real hours per life. Every stage has its own animated pixel sprite. The egg wobbles, cracks, and bursts into confetti when it hatches.
- **A look of its own:** every egg rolls one of six cosmetic palette tints from its hatch seed, so two Spark siblings can still look different.
- **Animation:** idle breathing, blinking, hopeful hops, a fairy companion, drifting clouds, swaying flowers, petals, birds by day, stars and fireflies by night, and action particles (crumbs, hearts, bubbles, sparkles, confetti).
- **Needs:** satiety, happiness, energy, hygiene, health, bond, discipline, weight, and illness decay at different rates per stage. Sleep slows decay and restores energy; exhaustion puts the pet to sleep automatically.
- **Illness:** poor hygiene or hunger builds illness; a sick pet loses health each second. Medicine can take more than one dose and costs a little happiness. Clean, well-fed, rested pets recover unless overweight.
- **Care mistakes:** every 45 seconds with a critical need (very low satiety, happiness, hygiene, or untreated illness) adds a mistake.
- **Adult forms:** **Spark** (discipline 55+), **Dewdrop** (two or fewer care mistakes), or **Pebble** (everything else), each with its own palette and adult/elder art.
- **Death & legacy:** a pet can die from neglect or peacefully of old age at 48 hours. The moonlit death screen summarizes its life; `N` starts the next generation with a fresh egg.
- **Mini-game:** *Catch the Stars* lasts 18 seconds. Gliding basket, fruit (+2), stars (+4), rocks (−3), catch flashes, and smooth steering. Finishing pays happiness, bond, discipline, weight loss, and energy/satiety costs; aborting gives a smaller reward.
- **Time away:** needs decay at half speed for up to 8h, then pause; age always advances. Neglect cannot kill you while away, but old age still can. Large gaps like laptop suspend use the same policy and show a “Welcome back” summary.

Core balance constants live in [`src/game/balance.rs`](src/game/balance.rs); mini-game constants live in [`src/game/minigame.rs`](src/game/minigame.rs).

---

## 💾 Saves

The save path is chosen in this order:

1. `--save <PATH>`
2. `TERMAGOTCHI_SAVE`
3. `$XDG_DATA_HOME/termagotchi/save.txt`
4. `~/.local/share/termagotchi/save.txt`
5. `./termagotchi/save.txt` when no home directory is available

If no Termagotchi save exists yet, a save from the previous app name is loaded and migrated automatically. A legacy save-path environment override is still honoured when present.

Saves happen after every care action, mini-game, on quit, and every 30 seconds while a living pet is active.

- **Format:** versioned text (`TERMAGOTCHI 2 <checksum>`), explicit `key=value` fields, hex-encoded name, 64-bit FNV-1a checksum — no serializer dependency.
- **Atomic writes:** write + sync `save.txt.tmp`, copy the previous valid save to `save.txt.bak`, rename the temp file over the main save.
- **Recovery:** if the main file is unreadable, a recovery screen offers the backup, a new pet, or quitting without writing. A corrupt main file is never copied over a good backup.
- **Legacy saves:** version-1 saves from before the rename load cleanly; retired fields are ignored.
- Unknown fields are ignored for forward compatibility; newer format versions are refused and left untouched.

---

## 🛠 Development

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
```

### Project layout

```text
src/main.rs              argument parsing; starts Termforge and runs App on it
src/lib.rs               library surface used by the binary
src/clock.rs             compatibility re-exports of Termforge timing helpers
src/rng.rs               small seeded xorshift PRNG
src/app.rs               game ShellGame implementation: screens, input, saves
src/game/                pure pet rules: needs, life stages, Catch the Stars
src/store.rs             save codec, checksums, atomic writes, recovery, migration
src/ui/                  symbol bars, pixel scenes, sprites, pixel helpers
src/recorder.rs          opt-in deterministic demo capture for the README GIF
assets/                  README GIF and social preview
tools/record-gif/        Termagotchi lifecycle storyboard; rendering/encoding via termrec
.github/FUNDING.yml      GitHub Sponsors button configuration
.github/workflows/       CI and cross-platform release workflows
```

The reusable engine lives in its own repository: **[KakiGit/termforge](https://github.com/KakiGit/termforge)** and is published on **[crates.io](https://crates.io/crates/termforge)**.

The game rules have no terminal, filesystem, or clock dependency. `Game::advance(seconds)` and `Game::apply(action)` are pure state transitions; `App` implements Termforge's `ShellGame` trait and turns events into animation effects and messages. `Engine::start()` enters the terminal and creates the single `EngineGraphics` context (resolution mode + GPU/CPU backend), then `Engine::run_game(&mut app)` drives the loop. Every pixel scene goes through that shared context; Termforge's terminal layer diffs cells and emits only changes in one buffered write per frame. A dedicated input thread timestamps terminal events, the engine integrates elapsed simulation time between event timestamps, and `EngineMetrics` tracks FPS, update/draw/present timings, input latency, and backend choice for the F3 overlay and `TERMFORGE_LOG` diagnostics.

### Rebuilding the README GIF

The demo banner is a deterministic capture of the real renderer, not a mock-up: the opt-in `demo-recorder` feature drives `App` at 100 × 21 cells and 25 fps, then the shared **[termrec](https://github.com/KakiGit/termrec)** toolkit rasterizes cells, adds chapter ribbons and the outro card, and encodes the GIF. The feature adds no dependencies to the game.

```sh
python3 -m pip install -r tools/record-gif/requirements.txt
# or for local development beside the repos:
python3 -m pip install -e ../termrec

# Lifecycle tour -> assets/termagotchi.gif
cargo run --release --features demo-recorder --bin record-demo -- target/demo-frames
python3 tools/record-gif/build_gif.py            # writes assets/termagotchi.gif (1000 × 420)
python3 tools/record-gif/build_gif.py --preview  # QA frames only, no encode
```

`ffmpeg` is needed for encoding. See [`tools/record-gif/README.md`](tools/record-gif/README.md) for details.

---

<a id="sponsor"></a>

## ♥ Sponsors

Termagotchi is free, open source, and built in public with Termforge, `crossterm`, and a lot of love for terminals. If it made you smile, helped you raise a companion, or you want more life stages, mini-games, and engine features:

<p align="center">
  <a href="https://github.com/sponsors/KakiGit"><strong>♥ Sponsor @KakiGit on GitHub →</strong></a>
  <br><br>
  <a href="https://github.com/KakiGit/Termagotchi"><strong>★ Star Termagotchi on GitHub →</strong></a>
</p>

Every star and sponsorship helps keep the updates — and the hatchlings — coming. ✦
