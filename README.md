# Hatchwick

> *Every hold starts with a hatch.*

<p align="center">
  <img src="assets/hatchwick.gif" alt="Hatchwick demo: Mochi hatches and grows from Egg through Baby, Child, Teen, the three adult forms Spark, Dewdrop, and Pebble, and Elder, plays Catch the Stars, and sleeps under the stars in the terminal." width="1000">
</p>
<p align="center">
  <img src="assets/hatchwick-delve.gif" alt="Hatchwick Delve battle and loot reveal: Mochi kites swarms on an endless biome map with orbiting weapons, then a victory ceremony drops an Epic bow and a Legendary chime through rarity-coloured light beams, shockwaves, rays, sparkles, and confetti." width="1000">
</p>

A cozy pixel-art companion that lives in your terminal — with a survivor-style Delve battle mode, procedurally generated gear and decor, a Backpack Battles-style Depot, random hatch characters, smooth multi-biome maps, six animated life stages, three adult forms, a catching mini-game, generations, offline progression, and crash-safe saves.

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
- **Hearth:** the care/raising game (Egg to Elder, needs, care actions, mini-game).
- **Delve:** a 45-second survivor-style battle mode — move with WASD/arrows while depot weapons auto-fire at waves of enemies, collect hearts, survive the Golem elite, and win generated loot.
- **Wick / Depot:** arrange procedurally generated weapons and decor in a 4x3 cubby grid; adjacent items share aura bonuses that improve each other's stats. Rearrange before a Delve to change your combat power.
- **Random hatch characters:** each new egg rolls a character palette, a trait (Brave, Sturdy, Swift, Clever), and base combat stats. Traits and the starter kit are shown in the Depot and new-egg message.
- **Infinite biome world:** the Delve map is endless, with no borders. Jittered Voronoi biome sites are hashed directly from cell coordinates for 8 biomes (Meadow, Forest, Beach, Desert, Snowfield, Autumn, Swamp, Crystal); every pixel blends the 3×3 surrounding sites with inverse-distance weights, so crossing into an adjacent biome always fades through a smooth gradient. The camera is centred on your companion — the map pans underneath while the character stays fixed on screen, eliminating pan jitter.
- **Epic loot reveal:** clearing or surviving a Delve opens an animated reward ceremony with rarity-coloured light beams, falling/bouncing item icons, shockwave rings on landing, rotating ray bursts and sparkles for Epic/Legendary drops, plus confetti and a rarity-framed result panel.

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
| `B` | Delve: ask to enter the survivor-style battle mode, then confirm with `Y` / `Enter` |
| `4` | Clean: restores hygiene |
| `5` | Sleep / wake: energy recovers while asleep and the scene turns to night |
| `6` | Medicine: treats illness; serious illness needs two doses |
| `7` | Train: raises discipline (Child or older) |
| `8` | Pet: raises bond and a little happiness |
| `D` / `I` | Depot: open the 4x3 gear grid and inspect/arrange items |
| `E` | Depot: wear or remove the selected item (Weapon / Head / Charm) |
| `W` / `A` / `S` / `D` or arrows | Delve: move your companion; Depot: move the cubby cursor |
| `Enter` / `Space` | Delve: start from confirm / return from results; Depot: pick up, place, or swap an item |
| `H` / `?` | Help |
| `S` | Save now |
| `Q` | Quit confirmation (`Y` saves and quits, `N` goes back) |
| `Ctrl-C` | Same as quit confirmation |
| `A` / `D` or arrows | Move the basket in the mini-game (tap, or hold for continuous steering) |
| `X` / `Delete` | Depot: discard the selected item |
| `Esc` | Abort the mini-game, flee a Delve, leave the Depot, close help, or cancel a prompt |

All actions explain themselves in the bottom hint line if your pet cannot do it. In a quit or Delve confirmation prompt, `Y` / `Enter` confirms and `N` / `Q` / `Esc` goes back; `Ctrl-C` opens the quit confirmation. Set `HATCHWICK_REDUCED_MOTION=1` to calm ambient animations.

Held movement now supports continuous steering: modern terminals using the Kitty keyboard protocol receive real key-up events, while legacy terminals keep fresh presses alive long enough to bridge auto-repeat timing. In the Delve, the newest direction always wins immediately so changing from left to right (or any direction change) never waits for an old key timeout. In the Delve results screen, `Enter` or `Esc` returns to Hatchwick with any loot already stored in your Depot.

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

## Delve battle

Press `B` in Hearth mode and confirm to enter the Delve. The battle is a top-down survivor-style run:

- Your character moves with `WASD` or arrow keys; weapons placed in the Depot auto-attack nearby enemies.
- Waves spawn faster over 45 seconds: Slimes, Bats, Beetles, Wisps, and an elite Golem around 32 seconds.
- Defeating enemies drops healing hearts and counts kills; crits and melee swings show pixel particles.
- Survive 45 seconds for **Victory** and two generated loot items; a heroic defeat can still drop one item after 5+ kills.
- The arena is a larger procedural world with a camera that follows you across smoothly blended biomes. The HUD shows the current biome.
- Battle rewards are added to the Depot in the first empty cubbies (12 slots total). Use `D` to arrange or `X` to discard items when full.

<p align="center">
  <img src="assets/loot-reveal.png" alt="Hatchwick Delve victory ceremony showing a Legendary weapon and Epic decor dropping through rarity-coloured light beams with rays, rings, sparkles, and confetti." width="800">
</p>

## Depot, gear, and characters

<p align="center">
  <img src="assets/depot-items.png" alt="The Hatchwick Depot showing ten procedurally generated weapons and decor, each with a distinct pixel-art shape and palette, rarity markers, and a large preview of the selected item." width="800">
</p>

- **Generated gear:** every weapon and decor has a seed-derived name, rarity (`Normal`, `Rare`, `Epic`, `Legendary`), 9x9 pixel appearance (one of 8 archetypes per kind, 8 color patterns, and a 3-color palette drawn from 16 colors, downsampled to 5x5 on compact 50x13 screens), stats (`ATK`, `DEF`, `HP`, `SPD`, `CRIT`, `HASTE`), and an adjacency aura.
- **Visible everywhere:** item icons appear in Depot cubbies with rarity markers, a larger preview fills the top of the selected-item detail panel, worn items appear directly on your companion in Hearth mode (weapon at the side, Head decor above the head, Charm decor floating beside), and equipped weapons orbit your companion in the Delve.
- **Rarity markers:** Rare shows `◆`, Epic `★`, and Legendary `✦` on the item icon; names and stats also reflect the roll.

<p align="center">
  <img src="assets/hearth-worn.png" alt="Hatchwick Hearth mode showing the companion wearing a generated weapon at its side, a Head decor above its head, and a Charm floating beside it." width="800">
</p>

- **Worn gear changes your companion:** press `E` on an item in the Depot to wear or remove it. The Hearth scene draws the worn weapon, Head decor, and Charm decor directly on/around the pet, so collecting and wearing better-looking gear is immediately visible.
- **Weapons** auto-fire in the Delve: blades/axes/spears swing in melee; bows/wands/staves fire projectiles. Weapon rate, damage, and crit scale with stats.
- **Decor** provides support stats and auras. Auras boost adjacent items only when the target type matches (all adjacent, adjacent weapons, or adjacent decor), Backpack Battles-style.
- **Arrange:** open `D`, move the cursor, `Enter` to pick up, move again, `Enter` to place or swap. The detail panel shows base, bonus, and effective stats for the selected cubby. Swaps save immediately.
- **Wear gear:** press `E` on a selected item to toggle it worn. Weapons use the **Weapon** visual slot; decor fills **Head** then **Charm**. Starter gear is worn automatically, older saves auto-wear their first weapon and decor, and worn gear is marked with a warm slot tint, `♥` badge, and Hearth character preview. Worn state follows items when they are swapped and saves immediately.
- **Hatch characters:** each new generation rolls a palette, trait, and base stats from its seed; adult forms keep their distinct art while inheriting the character tint.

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
src/game/mod.rs          pure pet rules, needs, stages, actions, events, battle rewards
src/game/balance.rs      core balance constants in one place
src/game/minigame.rs     pure mini-game state, basket glide, and scoring
src/game/items.rs        generated items, appearance/stats, depot adjacency, characters
src/game/biome.rs        deterministic multi-biome map with smooth transitions
src/game/battle.rs       pure survivor-style Delve simulation
src/store.rs             save codec, checksums, atomic writes, backup, legacy-save support
src/terminal.rs          raw mode, alternate screen, RGB diff renderer, panic safety
src/ui/mod.rs            symbol top/bottom bars and screen composition
src/ui/depot.rs          cubby grid, item detail panel, procedural item icons
src/ui/battle.rs         Delve camera, pixel entities, HUD, particles, results
src/ui/item_art.rs       shared procedural item icon masks and palette
src/ui/pixel.rs          RGB pixel canvas and half-block blitter
src/ui/sprites.rs        original pixel palettes and sprite maps
src/ui/scene.rs          animated day/night meadow, pet rendering, particles, mini-game scene
src/ui/canvas.rs         character-cell canvas
src/recorder.rs          opt-in demo capture for the README GIFs (demo-recorder feature)
tools/record-gif/        GIF compositors, bundled fonts, and build requirements
assets/hatchwick.gif     generated README lifecycle demo banner
assets/hatchwick-delve.gif generated README Delve battle + loot reveal GIF
assets/depot-items.png   procedural item appearance preview
assets/hearth-worn.png   worn gear preview in Hearth
assets/loot-reveal.png   Epic + Legendary loot reveal preview
.github/FUNDING.yml      GitHub Sponsors button configuration
```

The game rules have no terminal, filesystem, or clock dependency. `Game::advance(seconds)` and `Game::apply(action)` are pure state transitions, and `App` turns their events into animation effects and messages. Rendering composes RGB pixels into a cell canvas, then the terminal layer diffs cells and emits only changes in one buffered write per frame.

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

### Rebuilding the README GIFs

The demo banners are deterministic captures of the real renderer, not mock-ups: the opt-in `demo-recorder` feature drives `App` at 100 × 21 cells and 25 fps, then small Python compositors add chapter ribbons, the outro card, and GIF encoding. The feature adds no dependencies to the game.

```sh
python3 -m pip install -r tools/record-gif/requirements.txt

# Lifecycle tour -> assets/hatchwick.gif
cargo run --release --features demo-recorder --bin record-demo -- target/demo-frames
python3 tools/record-gif/build_gif.py            # writes assets/hatchwick.gif (1000 × 420)
python3 tools/record-gif/build_gif.py --preview  # QA frames only, no encode

# Delve battle + loot reveal -> assets/hatchwick-delve.gif
cargo run --release --features demo-recorder --bin record-demo -- --battle target/battle-frames
python3 tools/record-gif/build_battle_gif.py     # writes assets/hatchwick-delve.gif
python3 tools/record-gif/build_battle_gif.py --preview
```

`ffmpeg` is needed for encoding. See [`tools/record-gif/README.md`](tools/record-gif/README.md) for details.

There are 123 tests (119 library and 4 binary argument tests) with no test-only dependencies. They use a deterministic RNG and cover decay, sleeping, illness, medicine, care mistakes, evolution branches, death, old-age, offline limits (including a multi-year clock jump), mini-game scoring and held steering, battle direction changes on legacy terminals, generated item appearance/stats/synergies, pixel-icon uniqueness and palette/pattern differentiation (70+/80 unique icons across random rolls), depot arrangement/wearing/persistence and worn-gear Hearth preview, character generation, biome blending and smooth adjacent transitions, survivor battle simulation and loot, infinite biome determinism/far-coordinate rendering and smooth transitions, diagonal movement and instant battle direction changes, save round trips, checksum tampering, legacy save compatibility, backup recovery, screen state transitions, pixel-scene and night rendering, compact 50x13 screens, Depot and Delve rendering at multiple sizes, and rendering at the minimum terminal size.

## Support

If you enjoy Hatchwick, you can support development through [GitHub Sponsors](https://github.com/sponsors/KakiGit). The repository includes a `.github/FUNDING.yml` so the Sponsor button appears in GitHub's repository UI.

## License

MIT. See [`LICENSE`](LICENSE).

`crossterm` is MIT-licensed; include its license notice if you redistribute binaries. Hatchwick is an original virtual pet game: the code, sprites, names, and text are its own and it is not affiliated with or endorsed by any toy or media company.
