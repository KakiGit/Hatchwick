# Pocket Pet

A complete virtual pet that lives in your terminal. A pastel pixel-art meadow, six animated life stages, three adult forms, a catching mini-game, generations, offline progression, and crash-safe saves. Written in Rust with original pixel art and **one direct dependency** (`crossterm`).

```text
┌──────────────────────────────────────────────────────────────────────────────┐
│ ✦ Mochi · Child       ● ● ● ○ ○ ○   ♥♥♡♡♡       ☀ Gen 1                    │
│                                                                              │
│   [ truecolor pixel-art scene: pastel sky, drifting clouds, hills, flowers, │
│     sleeping or hopping sprite, fairy companion, speech bubble, particles ] │
│                                                                              │
│  1 ▲ Meal  2 ★ Treat  3 ♪ Play  4 ✿ Clean  5 ☾ Sleep  6 + Med  7 ↑ Train  8 ♥ Pet
│ [H] Help  [S] Save  [Q] Quit   Mochi munches a meal.                       │
└──────────────────────────────────────────────────────────────────────────────┘
```

The whole main screen is a pixel-art scene rendered with RGB half-block cells: one terminal cell packs two vertical pixels, so sprites are real pixel art rather than ASCII drawings. The top bar shows symbols only (name, stage pips, bond hearts, day/night, generation), and the bottom bar is a row of colored action symbols with keys. Needs are expressed through the pet's expression, thought bubble, attention badge, particles, and ambient scene rather than a wall of bars and numbers.

## Run

Requires a recent stable Rust toolchain (edition 2024) and a terminal of at least **76 x 23** cells. A truecolor terminal is recommended for the pastel pixel scenes; `NO_COLOR=1` falls back to a readable monochrome ramp.

```sh
cargo run --release
# or install it on your PATH
cargo install --path .
pocket-pet
```

```text
pocket-pet [--save <PATH>]
    --save <PATH>    Use a specific save file
    -h, --help       Show help
    -V, --version    Show the version
```

Tested on Linux in tmux at 76x23, 80x24, and 120x40 (sprites double in scale on large terminals). The terminal layer uses `crossterm`, so macOS and modern Windows terminals should work too.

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

All actions explain themselves in the bottom hint line if your pet cannot do it. In a confirmation prompt, `Y` / `Enter` save and quit, `N` / `Q` / `Esc` go back, and `Ctrl-C` confirms. Set `POCKET_PET_REDUCED_MOTION=1` to calm the ambient animations.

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
2. `POCKET_PET_SAVE`
3. `$XDG_DATA_HOME/pocket-pet/save.txt`
4. `~/.local/share/pocket-pet/save.txt`
5. `./pocket-pet/save.txt` when no home directory is available

Saves happen after every care action, after a mini-game, on quit, and every 30 seconds while a living pet is active. The game also saves after applying offline time.

- **Format:** a small versioned text format (`POCKETPET 1 <checksum>`), explicit `key=value` fields, a hex-encoded name, and a 64-bit FNV-1a checksum. No serializer dependency.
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
src/store.rs             save codec, checksums, atomic writes, backup
src/terminal.rs          raw mode, alternate screen, RGB diff renderer, panic safety
src/ui/mod.rs            symbol top/bottom bars and screen composition
src/ui/pixel.rs          RGB pixel canvas and half-block blitter
src/ui/sprites.rs        original pixel palettes and sprite maps
src/ui/scene.rs          animated day/night meadow, pet rendering, particles, mini-game scene
src/ui/canvas.rs         character-cell canvas
```

The game rules have no terminal, filesystem, or clock dependency. `Game::advance(seconds)` and `Game::apply(action)` are pure state transitions, and `App` turns their events into animation effects and messages. Rendering composes RGB pixels into a cell canvas, then the terminal layer diffs cells and emits only changes in one buffered write per frame.

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

There are 89 tests (85 library and 4 binary argument tests) with no test-only dependencies. They use a deterministic RNG and cover decay, sleeping, illness, medicine, care mistakes, evolution branches, death, old-age, offline limits (including a multi-year clock jump), mini-game scoring and basket sliding, save round trips, checksum tampering, backup recovery, screen state transitions, pixel-scene and night rendering, and rendering at the minimum terminal size.

## License

MIT. See [`LICENSE`](LICENSE).

`crossterm` is MIT-licensed; include its license notice if you redistribute binaries. Pocket Pet is an original virtual pet: the code, sprites, names, and text are its own and it is not affiliated with or endorsed by any toy or media company.
