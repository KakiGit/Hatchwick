# Hatchwick

> *Every hold starts with a hatch.*

<p align="center">
  <img src="assets/hatchwick.gif" alt="Hatchwick demo: Mochi hatches and grows from Egg through Baby, Child, Teen, the three adult forms Spark, Dewdrop, and Pebble, and Elder, plays Catch the Stars, and sleeps under the stars in the terminal." width="1000">
</p>

A cozy pixel-art companion that lives in your terminal. A pastel meadow, six animated life stages, three adult forms, a catching mini-game, generations, offline progression, and crash-safe saves — with a name built to grow into roguelike delves, gear, decor, and a hold of your own.

Written in Rust with original pixel art and **one direct dependency** (`crossterm`).

The layout is a top/middle/bottom shell:

- **Top row:** four care actions — `1 ▲ Meal`, `2 ★ Treat`, `3 ♪ Play`, `4 ✿ Clean`
- **Middle:** the animated pixel-art scene, with a compact symbol status overlay (`✦ name · stage`, stage pips, bond hearts, day/night, generation) drawn over the sky
- **Bottom row:** four more actions — `5 ☾ Sleep`, `6 + Med`, `7 ↑ Train`, `8 ♥ Pet`
- **Hint strip** (when there is room): help/save/quit keys and the latest message

The whole main screen is a pixel-art scene rendered with RGB half-block cells: one terminal cell packs two vertical pixels, so sprites are real pixel art rather than ASCII drawings. Needs are expressed through the pet's expression, thought bubble, attention badge, particles, and ambient scene rather than a wall of bars and numbers. On small terminals the layout switches to a compact mode: the middle scene fills all available rows, and fresh error/action messages briefly replace the status overlay line.

## Identity and future direction

**Hatchwick** combines *hatch* (emerge, evolve, a small doorway, “hatch a plan”) with *wick* (Old English *wīc*, “dwelling/hamlet”, and a candle wick/flame).

- **Hatch:** life stages, egg hatching, generations, the start of a run.
- **Wick:** the cozy home/base — the **Wick** — with nooks, decor, and depots.
- **Kit:** gear, loadouts, and collected trinkets.
- Planned modes: **Hearth** (the current care/raising game), **Delve** (roguelike battles and expeditions), and **Wick** (home, decor, storage, collections).

Only the Hearth care game and the Catch the Stars mini-game are implemented so far; Delve, generated gear/decor, and depot systems are the planned direction for the Hatchwick identity.

## Run

Requires a recent stable Rust toolchain (edition 2024) and a terminal of at least **50 x 13** cells. A truecolor terminal is recommended for the pastel pixel scenes; `NO_COLOR=1` falls back to a readable monochrome ramp.

```sh
cargo run --release
# or install it on your PATH
cargo install --path .
hatchwick
```

```text
hatchwick [--save <PATH>]
    --save <PATH>    Use a specific save file
    -h, --help       Show help
    -V, --version    Show the version
```

Tested on Linux in tmux at 50x13, 80x24, and 120x40 (sprites double in scale on large terminals). The terminal layer uses `crossterm`, so macOS and modern Windows terminals should work too.

## Controls

| Key | Action |
| --- | --- |
| `1` | Meal: restores satiety, adds a little weight |
| `2` | Treat: boosts happiness, costs a little health and weight |
| `3` | Play: start the catching mini-game (Child or older) |
| `4` | Clean: restores hygiene |
| `5` | Sleep / wake: energy recovers while asleep and the scene turns to night |
| `6` | Medicine: treats illness; serious illness needs two doses |
| `7` | Train: raises discipline (Child or older) |
| `8` | Pet: raises bond and a little happiness |
| `H` / `?` | Help |
| `S` | Save now |
| `Q` | Quit confirmation (`Y` saves and quits, `N` goes back) |
| `Ctrl-C` | Same as quit confirmation |
| `A` / `D` or arrows | Move the basket in the mini-game |
| `Esc` | Abort the mini-game, close help, or cancel a prompt |

All actions explain themselves in the bottom hint line if your pet cannot do it. In a confirmation prompt, `Y` / `Enter` save and quit, `N` / `Q` / `Esc` go back, and `Ctrl-C` confirms. Set `HATCHWICK_REDUCED_MOTION=1` to calm the ambient animations.

## How the pet works

- **Lifecycle:** Egg (1m) > Baby (10m) > Child (1h) > Teen (4h) > Adult (24h) > Elder (48h), with an original pixel sprite for every stage. A life lasts about 48 real hours. The egg wobbles, cracks as it nears hatching, and bursts into confetti when it hatches.
- **Animation:** idle breathing, blinking, hopeful hops, a small fairy companion, drifting clouds, swaying flowers, falling petals, birds by day, stars and fireflies by night, and action-specific particles (crumbs, hearts, bubbles, sparkles, confetti).
- **Needs:** satiety, happiness, energy, hygiene, health, bond, discipline, weight, and illness. Needs decay in real time, at different rates per life stage. Sleeping slows decay, restores energy, and fades the scene into a moonlit night. Exhaustion puts the pet to sleep automatically.
- **Illness:** poor hygiene or hunger builds illness. A sick pet loses health each second. Medicine relieves illness, but it can take more than one dose, and it costs a little happiness. A clean, well-fed, rested pet recovers health on its own unless it is over the healthy weight.
- **Care mistakes:** every 45 seconds with a critical need (very low satiety, happiness, or hygiene, or untreated illness) adds one care mistake.
- **Adult forms:** at adulthood the pet becomes a **Spark** (discipline 55+), a **Dewdrop** (two or fewer care mistakes), or a **Pebble** (everything else). Each form has its own palette and adult/elder artwork.
- **Death and legacy:** a pet can die from health reaching zero while you are playing, or peacefully of old age at 48 hours. The death screen shows a moonlit halo scene and life summary, and `N` starts the next generation with a new egg.
- **Mini-game:** an 18-second pixel-art game, `Catch the Stars`. Gliding basket, falling fruit (+2), stars (+4), and rocks (-3), with a catch flash and smooth movement. Finishing pays out happiness, bond, discipline, weight loss, and an energy/satiety cost. Aborting costs less energy and gives a small reward for the score. Normal needs are frozen while the game runs.
- **Time away:** needs decay at half speed for up to eight hours, then pause. Age always advances, so the clock cannot be exploited by waiting. Neglect cannot kill while you are away; old age still can. A large gap such as laptop suspend uses the same policy and shows a "Welcome back" summary.

Core balance constants live in [`src/game/balance.rs`](src/game/balance.rs); mini-game constants live next to the game in [`src/game/minigame.rs`](src/game/minigame.rs).

## Saves

The save path is chosen in this order:

1. `--save <PATH>`
2. `HATCHWICK_SAVE`
3. `$XDG_DATA_HOME/hatchwick/save.txt`
4. `~/.local/share/hatchwick/save.txt`
5. `./hatchwick/save.txt` when no home directory is available

For continuity, legacy `POCKET_PET_SAVE` and `pocket-pet/save.txt` locations are still recognized when the new save path does not exist yet, and old `POCKETPET 1` saves load and are rewritten as `HATCHWICK 1`.

Saves happen after every care action, after a mini-game, on quit, and every 30 seconds while a living pet is active. The game also saves after applying offline time.

- **Format:** a small versioned text format (`HATCHWICK 1 <checksum>`), explicit `key=value` fields, a hex-encoded name, and a 64-bit FNV-1a checksum. No serializer dependency.
- **Atomic writes:** the new save is written and synced to `save.txt.tmp`, the previous valid save is copied to `save.txt.bak`, and the temp file is renamed over the main save.
- **Recovery:** if the main file is unreadable, a recovery screen offers the backup, a new pet, or quitting without writing. A corrupt main file is never copied over a good backup. Starting a new pet or restoring the backup is the only thing that rewrites the main file.
- Unknown fields are ignored for forward compatibility; newer format versions are refused and left untouched.
- `NO_COLOR=1` disables color while keeping the layout and a monochrome pixel ramp.

## Project layout

```text
src/main.rs              argument parsing and the terminal event loop
src/lib.rs               library surface used by the binary
src/clock.rs             monotonic/wall clock handling and suspend detection
src/rng.rs               small seeded xorshift PRNG
src/app.rs               screens, input handling, autosave, recovery flow, animation state
src/game/mod.rs          pure pet rules, needs, stages, actions, events
src/game/balance.rs      core balance constants in one place
src/game/minigame.rs     pure mini-game state, basket glide, and scoring
src/store.rs             save codec, checksums, atomic writes, backup, legacy-save support
src/terminal.rs          raw mode, alternate screen, RGB diff renderer, panic safety
src/ui/mod.rs            symbol top/bottom bars and screen composition
src/ui/pixel.rs          RGB pixel canvas and half-block blitter
src/ui/sprites.rs        original pixel palettes and sprite maps
src/ui/scene.rs          animated day/night meadow, pet rendering, particles, mini-game scene
src/ui/canvas.rs         character-cell canvas
src/recorder.rs          opt-in demo capture for the README GIF (demo-recorder feature)
tools/record-gif/        GIF compositor, bundled fonts, and build requirements
assets/hatchwick.gif     generated README demo banner
.github/FUNDING.yml      GitHub Sponsors button configuration
```

The game rules have no terminal, filesystem, or clock dependency. `Game::advance(seconds)` and `Game::apply(action)` are pure state transitions, and `App` turns their events into animation effects and messages. Rendering composes RGB pixels into a cell canvas, then the terminal layer diffs cells and emits only changes in one buffered write per frame.

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

### Rebuilding the README GIF

The demo banner is a deterministic capture of the real renderer, not a mock-up: the opt-in `demo-recorder` feature drives `App` through the scripted lifecycle at 100 × 21 cells and 25 fps, then a small Python compositor adds the chapter ribbons, outro card, and GIF encoding. The feature adds no dependencies to the game.

```sh
python3 -m pip install -r tools/record-gif/requirements.txt
cargo run --release --features demo-recorder --bin record-demo -- target/demo-frames
python3 tools/record-gif/build_gif.py            # writes assets/hatchwick.gif (1000 × 420)
python3 tools/record-gif/build_gif.py --preview  # QA frames only, no encode
```

`ffmpeg` is needed for encoding. See [`tools/record-gif/README.md`](tools/record-gif/README.md) for details.

There are 93 tests (89 library and 4 binary argument tests) with no test-only dependencies. They use a deterministic RNG and cover decay, sleeping, illness, medicine, care mistakes, evolution branches, death, old-age, offline limits (including a multi-year clock jump), mini-game scoring and basket sliding, save round trips, checksum tampering, legacy save compatibility, backup recovery, screen state transitions, pixel-scene and night rendering, compact 50x13 screens, and rendering at the minimum terminal size.

## Support

If you enjoy Hatchwick, you can support development through [GitHub Sponsors](https://github.com/sponsors/KakiGit). The repository includes a `.github/FUNDING.yml` so the Sponsor button appears in GitHub's repository UI.

## License

MIT. See [`LICENSE`](LICENSE).

`crossterm` is MIT-licensed; include its license notice if you redistribute binaries. Hatchwick is an original virtual pet game: the code, sprites, names, and text are its own and it is not affiliated with or endorsed by any toy or media company.
