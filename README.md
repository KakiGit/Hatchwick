<h1 align="center">✦ Hatchwick</h1>

<p align="center"><em>A cozy pixel-art companion that lives in your terminal — and a tiny shell game engine that draws real 3D in it.</em></p>

<p align="center">
  <a href="https://github.com/KakiGit/Hatchwick/actions/workflows/ci.yml"><img src="https://github.com/KakiGit/Hatchwick/actions/workflows/ci.yml/badge.svg" alt="CI status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-ff9ec4.svg" alt="MIT license"></a>
  <img src="https://img.shields.io/badge/rust-2024-orange.svg" alt="Rust 2024">
  <img src="https://img.shields.io/badge/dependencies-1-8fe3d1.svg" alt="One direct dependency">
  <a href="https://github.com/sponsors/KakiGit"><img src="https://img.shields.io/badge/%E2%99%A5-Sponsor-ff69b4?logo=github&logoColor=white" alt="Sponsor KakiGit"></a>
</p>

<p align="center">
  <img src="assets/hatchwick.gif" alt="Hatchwick demo: Mochi hatches and grows from Egg to Elder, plays Catch the Stars, and sleeps under the stars in the terminal." width="1000">
</p>
<p align="center">
  <img src="assets/hatchwick-delve.gif" alt="Hatchwick Delve battle and loot reveal: Mochi kites swarms on an endless biome map with orbiting weapons, then a victory ceremony drops an Epic bow and a Legendary chime through rarity-coloured light beams, shockwaves, rays, sparkles, and confetti." width="1000">
</p>

> **Hatch** a new companion. Raise it through six life stages. Gear up in the Depot. **Delve** into an endless biome world for survivor-style battles and Epic loot. Then hit `V` and spin your companion in a real-time 3D Studio — right inside your terminal.

<p align="center">
  <a href="#quick-start"><strong>▶ Play now</strong></a>
  &nbsp;·&nbsp;
  <a href="#studio"><strong>✦ See the 3D Studio</strong></a>
  &nbsp;·&nbsp;
  <a href="https://github.com/sponsors/KakiGit"><strong>♥ Sponsor Hatchwick</strong></a>
</p>

---

<a id="studio"></a>

## ✦ 3D Studio & the Shell Game Engine

<p align="center">
  <img src="assets/studio-3d.png" alt="Hatchwick's 3D Studio: an egg, a child companion, and a crowned adult Spark rendered as low-poly 3D models on gold-rimmed pedestals using 2x2 quadrant blocks in the terminal." width="800">
</p>

Hatchwick runs entirely on its own **shell game engine** (`hatchwick::engine`): engine start → game start. One engine-owned renderer picks the resolution mode and GPU/CPU backend **once**, and every scene in the game uses it. Press **`V`** in Hearth mode to open the interactive 3D Studio:

- **One renderer for the whole game** — the 2D Hearth scenes, Catch the Stars, Delve terrain, loot ceremony, Depot item icons, and the 3D Studio all render through the same engine context. There is no per-scene graphics switch: the whole game is GPU-accelerated or CPU-rendered, and the whole game uses the same resolution mode.
- **GPU accelerated, with automatic fallback** — the engine loads headless EGL + OpenGL ES at runtime (`dlopen`) and creates the off-screen GPU context before the game starts. 3D companions are rasterized by the GPU; 2D scenes are uploaded and composited through the same GPU framebuffer. No GPU libraries or link-time dependency required; if EGL/GLES or any GPU step fails, the entire game falls back to the pure-Rust software renderer. Force CPU everywhere with `HATCHWICK_GPU=0`.
- **HD 2×2 terminal pixels everywhere** — by default every scene packs **4 pixels per terminal cell** (2× the horizontal detail of classic half-blocks) using a best-two-color partition for each 2×2 square. `HATCHWICK_RESOLUTION=half` switches the entire game — 2D and 3D — to classic half-block cells.
- **Real 3D geometry** — procedural low-poly companion meshes for every life stage (with unique crowns for Spark, Dewdrop, and Pebble), built on the public engine API.
- **Mouse controls** — in the Delve, click or drag to set a world-space destination and your companion walks there (keyboard always overrides). In the Studio, drag to orbit and rotate, scroll to zoom, `R` resets. Main-screen care bars are clickable too.
- **Engine-grade input & diagnostics** — a dedicated input thread timestamps every key/mouse event, and the loop integrates simulation time between event timestamps so taps are never dropped and new directions never slide retroactively. Press **`F3`** for a live overlay (FPS, frame/update/draw/present ms, input latency, backend, resolution), and set `HATCHWICK_LOG=1` (or a path) for timestamped engine logs.
- **Works over SSH and tmux** — block-cell rendering needs no image passthrough. Smaller terminal font = larger grid = more pixels; Hatchwick adapts automatically.

Build your own shell game with the engine:

```sh
cargo run --example engine_spin   # orbiting crystal with mouse orbit, zoom, and live GPU/CPU badge
```

```rust
use hatchwick::engine::prelude::*;

let mesh = Mesh::sphere(Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0), Rgb::hex(0xFF9EC4), 24, 16);
let mut view = Viewport::new(80, 20, PixelMode::Quadrant); // GPU if available, else CPU
view.render(&mesh, &Camera::default(), Rgb::hex(0x1B1430));
// view.blit(&mut canvas, 0, 0);
```

📖 **[Engine guide, research notes, and references →](docs/ENGINE.md)**

---

## ✨ Why you'll love Hatchwick

| | |
| --- | --- |
| 🥚 **A pet that grows with you** | Egg → Baby → Child → Teen → Adult → Elder over ~48 real hours. Every hatch rolls a name palette, trait, gear, and base stats. |
| 🍓 **Care that feels alive** | Feed, treat, play, clean, sleep, heal, train, and pet. Needs show through expressions, thought bubbles, particles, weather-like ambience, and a living pixel meadow — not a spreadsheet. |
| 🌍 **An endless biome world** | The Delve map is infinite, blending eight biomes (Meadow, Forest, Beach, Desert, Snowfield, Autumn, Swamp, Crystal) with smooth jittered-Voronoi gradients. |
| ⚔️ **Survivor-style Delve** | Move with WASD, let depot weapons auto-fire, dodge waves of Slimes, Bats, Beetles, Wisps, and the Golem elite, then survive for victory and generated loot. |
| 🎒 **Backpack Battles-style Depot** | A 4×3 cubby grid of procedural weapons and decor. Adjacent items share aura bonuses; wear gear to see it on your companion and orbiting you in battle. |
| 🎁 **Dramatic loot reveals** | Epic and Legendary drops arrive with rarity beams, bouncing icons, shockwave rings, ray bursts, sparkles, confetti, and a framed result card. |
| 🎮 **Catch the Stars** | An 18-second pixel mini-game with a gliding basket, fruit, stars, and rocks. |
| 🕰️ **Forgiving offline time** | Needs decay at half speed while you are away (capped at 8h); age keeps moving; crash-safe atomic saves with backup recovery. |
| 🪶 **Tiny and fast** | Written in Rust 2024 with original pixel art and **one direct dependency** (`crossterm`). |
| 🧊 **3D Studio + engine** | Mouse-draggable 3D companion, one GPU/CPU renderer and one resolution switch for the whole game, and a reusable shell game engine. |

---

<a id="quick-start"></a>

## ▶ Quick start

**Requirements:** a recent stable Rust toolchain (edition 2024) and a terminal at least **50 × 13** cells. Truecolor is recommended; `NO_COLOR=1` gives a readable monochrome pixel ramp. Linux, macOS, and Windows terminals are supported by the crossterm layer. GPU acceleration uses headless EGL/GLES when available (Unix) for the entire game; otherwise the whole game runs on the CPU renderer.

```sh
# Run straight from source
cargo run --release

# Or install onto your PATH
cargo install --path .
hatchwick

# Open the 3D Studio right away
cargo run --release --example engine_spin
```

```text
hatchwick [--save <PATH>]

    --save <PATH>    Use a specific save file
    -h, --help       Show help
    -V, --version    Show the version
```

### Make it look sharper

- **Zoom out / use a smaller terminal font** to give Hatchwick more cells — the layout, 2D scenes, and 3D Studio all scale with the grid.
- **HD 2×2 quadrant pixels are the default for the whole game** — 2D scenes and the 3D Studio alike. Set `HATCHWICK_RESOLUTION=half` to switch the entire game to classic half-block cells (`1×2`) in one step.
- **GPU acceleration is automatic for the whole game.** Set `HATCHWICK_GPU=0` to force the CPU renderer everywhere (useful for remote sessions or debugging).
- `HATCHWICK_REDUCED_MOTION=1` calms ambient animations.

> **A note on tmux and font size:** tmux/nested tmux cannot change your terminal font — panes inherit the outer emulator's font. For higher resolution, zoom or shrink the terminal font in your emulator profile, or use a larger grid; Hatchwick's HD quadrant renderer makes the most of every cell. See [the engine notes](docs/ENGINE.md#research-notes-what-terminals-can-actually-do) for the technical details.

---

## 🎮 Controls

| Input | Action |
| --- | --- |
| `1` | **Meal** — restores satiety, adds a little weight |
| `2` | **Treat** — boosts happiness, costs a little health and weight |
| `3` | **Play** — start *Catch the Stars* (Child or older) |
| `4` | **Clean** — restores hygiene |
| `5` | **Sleep / wake** — recovers energy; scene turns to night |
| `6` | **Medicine** — treats illness; serious illness needs two doses |
| `7` | **Train** — raises discipline (Child or older) |
| `8` | **Pet** — raises bond and a little happiness |
| `B` | **Delve** — enter the survivor-style battle (confirm with `Y` / `Enter`) |
| `D` / `I` | **Depot** — open the 4×3 gear grid |
| `E` | Depot: wear / remove selected gear |
| `V` | **3D Studio** — inspect your companion in 3D |
| `W` `A` `S` `D` / arrows | Delve: move · Depot: move cursor · Studio: orbit camera |
| `Enter` / `Space` | Delve: start / return from results · Depot: pick up / place / swap · Studio: back |
| `X` / `Delete` | Depot: discard selected item |
| `H` / `?` | Help |
| `S` | Save now |
| `Q` | Quit confirmation (`Y` saves and quits, `N` goes back) |
| `Ctrl-C` | Open quit confirmation |
| `Esc` | Abort mini-game, flee Delve, leave Depot/Studio, close help, cancel prompt |
| **Mouse click / drag** | Delve: walk to the clicked world position · Main screen: click care actions |
| **Mouse drag** | 3D Studio: orbit and rotate the character |
| **Mouse wheel** | 3D Studio: zoom · `R` resets camera · `+` / `-` zoom with keyboard |
| `F3` | Toggle engine debug overlay (FPS, frame stages, input latency, backend, resolution) |

Held movement supports continuous steering: modern terminals using the Kitty keyboard protocol get real key-release events, while legacy terminals keep fresh presses alive long enough to bridge auto-repeat. In the Delve, the newest direction wins immediately, so changing direction never waits for an old key timeout. All blocked actions explain themselves in the hint line.

---

## 🐣 How the pet works

- **Lifecycle:** Egg (1m) → Baby (10m) → Child (1h) → Teen (4h) → Adult (24h) → Elder (48h), about 48 real hours per life. Every stage has its own animated pixel sprite. The egg wobbles, cracks, and bursts into confetti when it hatches.
- **Animation:** idle breathing, blinking, hopeful hops, a fairy companion, drifting clouds, swaying flowers, petals, birds by day, stars and fireflies by night, and action particles (crumbs, hearts, bubbles, sparkles, confetti).
- **Needs:** satiety, happiness, energy, hygiene, health, bond, discipline, weight, and illness decay at different rates per stage. Sleep slows decay and restores energy; exhaustion puts the pet to sleep automatically.
- **Illness:** poor hygiene or hunger builds illness; a sick pet loses health each second. Medicine can take more than one dose and costs a little happiness. Clean, well-fed, rested pets recover unless overweight.
- **Care mistakes:** every 45 seconds with a critical need (very low satiety, happiness, hygiene, or untreated illness) adds a mistake.
- **Adult forms:** **Spark** (discipline 55+), **Dewdrop** (two or fewer care mistakes), or **Pebble** (everything else), each with its own palette and adult/elder art — plus a matching 3D crown in the Studio.
- **Death & legacy:** a pet can die from neglect or peacefully of old age at 48 hours. The moonlit death screen summarizes its life; `N` starts the next generation with a fresh egg.
- **Mini-game:** *Catch the Stars* lasts 18 seconds. Gliding basket, fruit (+2), stars (+4), rocks (−3), catch flashes, and smooth steering. Finishing pays happiness, bond, discipline, weight loss, and energy/satiety costs; aborting gives a smaller reward.
- **Time away:** needs decay at half speed for up to 8h, then pause; age always advances. Neglect cannot kill you while away, but old age still can. Large gaps like laptop suspend use the same policy and show a "Welcome back" summary.

Core balance constants live in [`src/game/balance.rs`](src/game/balance.rs); mini-game constants live in [`src/game/minigame.rs`](src/game/minigame.rs).

---

## ⚔️ Delve battle, Depot & gear

Press `B` in Hearth mode and confirm to enter the **Delve**, a top-down survivor-style run:

- Move with `WASD` / arrows, or **click / drag** anywhere on the map to walk there — keyboard input immediately overrides click-to-move. Weapons placed in the Depot auto-attack nearby enemies.
- Waves escalate over 45 seconds: Slimes, Bats, Beetles, Wisps, and an elite Golem around 32s.
- Defeated enemies drop healing hearts and count kills; crits and melee swings spawn pixel particles.
- Survive for **Victory** and two generated loot items; a heroic defeat with 5+ kills still drops one.
- The arena is endless with a camera centred on your companion over smoothly blended biomes, and the HUD names the current biome.
- Loot enters the Depot's first empty cubbies (12 slots); press `D` to arrange or `X` to discard.

<p align="center">
  <img src="assets/loot-reveal.png" alt="Hatchwick Delve victory ceremony showing a Legendary weapon and Epic decor dropping through rarity-coloured light beams with rays, rings, sparkles, and confetti." width="800">
</p>

### The Depot

<p align="center">
  <img src="assets/depot-items.png" alt="The Hatchwick Depot showing ten procedurally generated weapons and decor, each with a distinct pixel-art shape and palette, rarity markers, and a large preview of the selected item." width="800">
</p>

- **Generated gear:** every weapon and decor has a seed-derived name, rarity (`Normal`, `Rare`, `Epic`, `Legendary`), a 9×9 procedural pixel-art icon (8 archetypes per kind, 8 color patterns, 3 colors from 16), stats (`ATK`, `DEF`, `HP`, `SPD`, `CRIT`, `HASTE`), and an adjacency aura.
- **Visible everywhere:** item icons appear in Depot cubbies, a large preview fills the selected-item panel, worn gear appears on your companion in Hearth, and equipped weapons orbit you in the Delve.
- **Rarity markers:** Rare `◆`, Epic `★`, Legendary `✦`.
- **Wear gear:** press `E` on a selected item to toggle it. Weapons use the **Weapon** slot; decor fills **Head** then **Charm**. Worn gear is tinted and marked with a `♥` badge; starter gear is worn automatically and older saves auto-equip their first weapon and decor.
- **Auras & arrangement:** decor boosts adjacent items only when the target type matches (all adjacent, adjacent weapons, or adjacent decor), Backpack Battles-style. Move the cursor, `Enter` to pick up, move again, `Enter` to place or swap; the detail panel shows base, bonus, and effective stats. Swaps save immediately.
- **Hatch characters:** each new generation rolls a palette, trait (Brave, Sturdy, Swift, Clever), and base stats from its seed; adult forms keep their art while inheriting the tint.

<p align="center">
  <img src="assets/hearth-worn.png" alt="Hatchwick Hearth mode showing the companion wearing a generated weapon at its side, a Head decor above its head, and a Charm floating beside it." width="800">
</p>

---

## 🧊 3D Studio in detail

Press `V` from Hearth mode. The Studio renders your actual companion — current stage, species, and rolled character palette — as a chunky low-poly figurine on a gold-rimmed pedestal.

- **GPU:** headless EGL + OpenGL ES 3 with an off-screen RGBA/depth framebuffer, loaded dynamically at runtime before the game loop starts. 3D meshes use the GPU shader pipeline; 2D scenes are uploaded as RGBA surfaces and composited in the same GPU framebuffer. The top bar shows the live backend (`GPU · NVIDIA …` or `CPU · software raster`).
- **CPU fallback:** pure-Rust z-buffered rasterizer and direct 2D surface path with matching visuals; used for the whole game if GPU libraries/context/FBO/shader fail, and forceable with `HATCHWICK_GPU=0`.
- **One resolution switch:** the engine selects **HD 2×2 quadrant cells** (default) or **half-block cells** (`HATCHWICK_RESOLUTION=half`) once at startup and applies it to every 2D scene and the 3D Studio. Quadrant cells use a two-color error-minimizing partition, then the terminal layer diff-renders only changed cells.
- **Input:** drag with the left mouse button to rotate, scroll to zoom, `R` to reset, arrow keys/WASD to orbit, `+`/`-` to zoom, `V`/`Esc` to return.
- **For engine developers:** everything is public under [`hatchwick::engine`](src/engine) — `Engine` runtime and `ShellGame` loop, shared `EngineGraphics` context, mode/backend selection, math, meshes, framebuffer, software rasterizer, EGL/GLES renderer, quadrant/half-block display, capability probing, and the `Viewport` wrapper. Read the [engine guide](docs/ENGINE.md) and run `cargo run --example engine_spin`.

---

## 💾 Saves

The save path is chosen in this order:

1. `--save <PATH>`
2. `HATCHWICK_SAVE`
3. `$XDG_DATA_HOME/hatchwick/save.txt`
4. `~/.local/share/hatchwick/save.txt`
5. `./hatchwick/save.txt` when no home directory is available

Legacy `POCKET_PET_SAVE` and `pocket-pet/save.txt` locations are still recognized when the new path does not exist; old `POCKETPET 1` saves load and rewrite as `HATCHWICK 1`.

Saves happen after every care action, mini-game, Delve, gear change, on quit, and every 30 seconds while a living pet is active.

- **Format:** versioned text (`HATCHWICK 1 <checksum>`), explicit `key=value` fields, hex-encoded name, 64-bit FNV-1a checksum — no serializer dependency.
- **Atomic writes:** write + sync `save.txt.tmp`, copy the previous valid save to `save.txt.bak`, rename the temp file over the main save.
- **Recovery:** if the main file is unreadable, a recovery screen offers the backup, a new pet, or quitting without writing. A corrupt main file is never copied over a good backup.
- Unknown fields are ignored for forward compatibility; newer format versions are refused and left untouched.

---

## 🛠 Development

```sh
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo fmt --check
cargo run --example engine_spin   # engine demo with GPU/CPU fallback and mouse orbit
```

### Project layout

```text
src/main.rs              argument parsing; starts Engine and runs App on it
src/lib.rs               library surface used by the binary and engine users
src/clock.rs             monotonic/wall clock handling and suspend detection
src/rng.rs               small seeded xorshift PRNG
src/studio.rs            3D Studio state: orbit camera, drag/zoom
src/app.rs               game ShellGame implementation: screens, input, saves
src/engine/              reusable shell game engine
  runtime.rs             Engine::start -> game loop, input, timing, ShellGame trait
  graphics.rs            EngineGraphics: one resolution mode + GPU/CPU backend
  terminal.rs            raw mode, alternate screen, mouse capture, diff presenter
  math.rs                vectors, matrices, orbit camera
  mesh.rs                indexed mesh + procedural primitives
  framebuffer.rs         CPU RGBA framebuffer
  raster.rs              software z-buffer rasterizer
  gpu.rs                 runtime EGL/GLES renderer (3D meshes + 2D texture surfaces)
  caps.rs                terminal capability, color, and cell-pixel probes
  display.rs             half-block + HD 2×2 quadrant blitters + resolution switch
  viewport.rs            GPU-with-CPU-fallback viewport for 2D and 3D
src/game/                pure game rules: needs, battles, biomes, loot, depot
src/store.rs             save codec, checksums, atomic writes, recovery
src/ui/                  symbol bars, scenes, Depot, Delve, 3D Studio UI
src/recorder.rs          opt-in demo capture for README GIFs (demo-recorder feature)
examples/engine_spin.rs  standalone engine demo (mouse orbit + GPU/CPU badge)
docs/ENGINE.md           engine guide, graphics research notes, references
assets/                  README GIFs and preview images
tools/record-gif/        GIF compositors, bundled fonts, build requirements
.github/FUNDING.yml      GitHub Sponsors button configuration
.github/workflows/       CI and cross-platform release workflows
```

The game rules have no terminal, filesystem, or clock dependency. `Game::advance(seconds)` and `Game::apply(action)` are pure state transitions; `App` implements the engine's `ShellGame` trait and turns events into animation effects and messages. `Engine::start()` enters the terminal and creates the single `EngineGraphics` context (resolution mode + GPU/CPU backend), then `Engine::run_game(&mut app)` drives the loop. Every 2D scene and 3D Studio frame goes through that shared context; the terminal layer diffs cells and emits only changes in one buffered write per frame. A dedicated input thread timestamps terminal events, the engine integrates elapsed simulation time between event timestamps, and `EngineMetrics` tracks FPS, update/draw/present timings, input latency, and backend choice for the F3 overlay and `HATCHWICK_LOG` diagnostics.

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

---

<a id="sponsor"></a>

## ♥ Sponsors

Hatchwick is free, open source, and built in public with one dependency and a lot of love for terminals. If it made you smile, helped you ship a shell game, or you want more biomes, gear, and engine features:

<p align="center">
  <a href="https://github.com/sponsors/KakiGit"><strong>♥ Sponsor @KakiGit on GitHub →</strong></a>
  <br><br>
  <a href="https://github.com/KakiGit/Hatchwick"><strong>★ Star Hatchwick on GitHub →</strong></a>
</p>

Every star and sponsorship helps keep the updates — and the hatchlings — coming. ✦
