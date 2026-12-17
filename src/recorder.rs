//! Deterministic demo capture for the README GIF.
//!
//! This module is compiled only with the `demo-recorder` feature. It drives the
//! real [`App`] with scripted keys and a fixed 25 fps clock, renders the real
//! [`ui::render`] frame at 100x21 cells, and writes the cell stream plus a small
//! timeline manifest. `tools/record-gif/build_gif.py` turns that into the GIF.
//! The normal game binary never includes any of this.

use std::fs::{self, File};
use std::io::{self, BufWriter, Write as _};
use std::path::{Path, PathBuf};

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use crossterm::style::Color;

use crate::app::{App, Mode};
use crate::game::balance::{ADULT_END, BABY_END, CHILD_END, HATCH_AGE, TEEN_END};
use crate::game::items::{
    Appearance, Depot, Item, ItemKind as GearKind, Rarity, StatKind, Stats, Synergy, SynergyTarget,
};
use crate::game::{ItemKind, MINI_ROWS, Species, Stage};
use crate::rng::Rng;
use crate::store::Store;
use crate::ui;

pub const FPS: u32 = 25;
pub const COLS: u16 = 100;
/// At 21 rows the scene is tall enough for a speech bubble to fit above every
/// sprite, including the adult and elder forms.
pub const ROWS: u16 = 21;
pub const CELL_W: u32 = 10;
pub const CELL_H: u32 = 20;

const START_NOW: u64 = 1_750_000_000;
const MINI_SEED: u64 = 1;
const MINI_REMAINING: f64 = 4.55;
const MINI_FALL_SPEED: f64 = 3.2;
const MINI_BASKET_SPEED: f64 = 24.0;

struct Mark {
    name: &'static str,
    frame: usize,
}

struct Recorder {
    app: App,
    frame: usize,
    out: BufWriter<File>,
    marks: Vec<Mark>,
}

impl Recorder {
    fn new(output_dir: &Path) -> io::Result<Self> {
        fs::create_dir_all(output_dir)?;
        let save = output_dir.join("recording-save.txt");
        for path in [
            save.clone(),
            with_suffix(&save, ".bak"),
            with_suffix(&save, ".tmp"),
        ] {
            let _ = fs::remove_file(path);
        }

        let mut app = App::new(Store::new(save), START_NOW, 1);
        // Get to the real Active screen through the real name-entry flow.
        for ch in "Mochi".chars() {
            app.handle_key(
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE),
                START_NOW,
            );
        }
        app.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE), START_NOW);

        let g = &mut app.game;
        // Hold the cracked egg long enough for the intro ribbon to hand over
        // to the EGG stage ribbon before it hatches.
        g.age = HATCH_AGE - 2.55;
        g.satiety = 62.0;
        g.happiness = 72.0;
        g.energy = 88.0;
        g.hygiene = 52.0;
        g.health = 100.0;
        g.bond = 28.0;
        g.discipline = 0.0;
        g.weight = 6.0;
        g.illness = 0.0;
        g.sick = false;
        g.asleep = false;
        g.alive = true;
        g.death = None;
        g.care_mistakes = 0;
        g.neglect_secs = 0.0;
        g.cooldowns = [0.0; 4];
        g.rng = Rng::from_seed(MINI_SEED);

        let out = BufWriter::new(File::create(output_dir.join("frames.bin"))?);
        Ok(Self {
            app,
            frame: 0,
            out,
            marks: Vec::new(),
        })
    }

    fn now(&self) -> u64 {
        START_NOW + (self.frame as f64 / f64::from(FPS)) as u64
    }

    fn mark(&mut self, name: &'static str) {
        self.marks.push(Mark {
            name,
            frame: self.frame,
        });
    }

    fn press(&mut self, code: KeyCode) {
        self.app
            .handle_key(KeyEvent::new(code, KeyModifiers::NONE), self.now());
    }

    fn press_char(&mut self, ch: char) {
        self.press(KeyCode::Char(ch));
    }

    fn key_event(&mut self, code: KeyCode, kind: KeyEventKind) {
        self.app.handle_key(
            KeyEvent {
                code,
                modifiers: KeyModifiers::NONE,
                kind,
                state: KeyEventState::NONE,
            },
            self.now(),
        );
    }

    fn set_direction(&mut self, code: KeyCode, held: bool) {
        self.key_event(
            code,
            if held {
                KeyEventKind::Press
            } else {
                KeyEventKind::Release
            },
        );
    }

    /// Step simulation without emitting a frame (used to warm up the battle).
    fn warm(&mut self, dt: f64) {
        self.app.tick(dt, self.now());
    }

    fn reset_cooldowns(&mut self) {
        self.app.game.cooldowns = [0.0; 4];
    }

    fn frame_count(seconds: f64) -> usize {
        (seconds * f64::from(FPS)).round() as usize
    }

    /// Step one rendered frame. `key` is handled before the simulation tick,
    /// mirroring the terminal loop (input, tick, draw).
    fn step(&mut self, key: Option<KeyCode>) -> io::Result<()> {
        if let Some(code) = key {
            self.press(code);
        }
        let dt = 1.0 / f64::from(FPS);
        let now = self.now();
        self.app.tick(dt, now);
        self.write_frame()?;
        self.frame += 1;
        Ok(())
    }

    fn run(&mut self, frames: usize) -> io::Result<()> {
        for _ in 0..frames {
            self.step(None)?;
        }
        Ok(())
    }

    fn run_seconds(&mut self, seconds: f64) -> io::Result<()> {
        self.run(Self::frame_count(seconds))
    }

    fn run_until_stage(&mut self, target: Stage, limit: usize) -> io::Result<()> {
        for _ in 0..limit {
            self.step(None)?;
            if self.app.game.stage == target {
                return Ok(());
            }
        }
        Err(io::Error::other(format!(
            "demo never reached stage {} (stuck at {})",
            target.label(),
            self.app.game.stage.label()
        )))
    }

    fn write_frame(&mut self) -> io::Result<()> {
        let canvas =
            ui::render_with_mode(&self.app, COLS, ROWS, crate::engine::PixelMode::HalfBlock);
        for cell in canvas.cells() {
            self.out.write_all(&(cell.ch as u32).to_le_bytes())?;
            self.out.write_all(&rgb(cell.fg).to_le_bytes())?;
            self.out.write_all(&rgb(cell.bg).to_le_bytes())?;
            self.out.write_all(&[u8::from(cell.bold)])?;
        }
        Ok(())
    }

    fn write_manifest(&self, output_dir: &Path) -> io::Result<()> {
        let mut text = String::new();
        text.push_str("{\n");
        text.push_str(&format!("  \"fps\": {FPS},\n"));
        text.push_str(&format!("  \"cols\": {COLS},\n"));
        text.push_str(&format!("  \"rows\": {ROWS},\n"));
        text.push_str(&format!("  \"cell_w\": {CELL_W},\n"));
        text.push_str(&format!("  \"cell_h\": {CELL_H},\n"));
        text.push_str(&format!("  \"frames\": {},\n", self.frame));
        text.push_str(&format!("  \"width\": {},\n", u32::from(COLS) * CELL_W));
        text.push_str(&format!("  \"height\": {},\n", u32::from(ROWS) * CELL_H));
        text.push_str("  \"marks\": [\n");
        for (index, mark) in self.marks.iter().enumerate() {
            let comma = if index + 1 == self.marks.len() {
                ""
            } else {
                ","
            };
            text.push_str(&format!(
                "    {{\"name\": \"{}\", \"frame\": {}, \"time\": {:.3}}}{comma}\n",
                mark.name,
                mark.frame,
                mark.frame as f64 / f64::from(FPS)
            ));
        }
        text.push_str("  ]\n}\n");
        fs::write(output_dir.join("manifest.json"), text)
    }
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

/// Map every cell color the UI emits to 0xRRGGBB. The UI only paints RGB or
/// Reset; the basic ANSI arms keep this total if that ever changes.
fn rgb(color: Color) -> u32 {
    match color {
        Color::Rgb { r, g, b } => (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b),
        Color::Reset => 0,
        Color::Black => 0x000000,
        Color::DarkGrey => 0x555555,
        Color::Red => 0xAA0000,
        Color::DarkRed => 0x550000,
        Color::Green => 0x00AA00,
        Color::DarkGreen => 0x005500,
        Color::Yellow => 0xFFFF55,
        Color::DarkYellow => 0xAA5500,
        Color::Blue => 0x0000AA,
        Color::DarkBlue => 0x000055,
        Color::Magenta => 0xAA00AA,
        Color::DarkMagenta => 0x550055,
        Color::Cyan => 0x00AAAA,
        Color::DarkCyan => 0x005555,
        Color::White => 0xFFFFFF,
        Color::Grey => 0xAAAAAA,
        _ => 0,
    }
}

/// A little autopilot: chase the nearest catchable fruit or star, one column
/// per frame (the basket's top glide speed).
fn autopilot(app: &App) -> Option<KeyCode> {
    let mini = app.mini()?;
    let mut target: Option<(usize, f64)> = None;
    for item in &mini.items {
        if item.kind == ItemKind::Rock {
            continue;
        }
        let time_to_catch = ((MINI_ROWS - item.y).max(0.0) / MINI_FALL_SPEED).max(0.0);
        let distance = (item.col as f64 - mini.player as f64).abs();
        // Leave a tiny margin for the discrete key presses and glide.
        if distance > time_to_catch * MINI_BASKET_SPEED + 0.55 {
            continue;
        }
        if target.is_none_or(|(_, best_y)| item.y > best_y) {
            target = Some((item.col, item.y));
        }
    }
    let (col, _) = target?;
    match col.cmp(&mini.player) {
        std::cmp::Ordering::Less => Some(KeyCode::Char('a')),
        std::cmp::Ordering::Greater => Some(KeyCode::Char('d')),
        std::cmp::Ordering::Equal => None,
    }
}

/// Capture the complete README demo into `output_dir`.
///
/// Writes `frames.bin` (13 bytes per cell, row-major, 100x21 cells per frame)
/// and `manifest.json` (frame count, cell metrics, and named beat markers).
pub fn capture(output_dir: &Path) -> io::Result<()> {
    let mut r = Recorder::new(output_dir)?;

    // ── Egg: cracked, wobbling hard, then hatching ──────────────────────────
    r.mark("start");
    r.run_until_stage(Stage::Baby, 120)?;
    r.mark("hatch");
    r.run_seconds(1.55)?;

    // ── Baby: meal crumbs, then hearts ──────────────────────────────────────
    r.press_char('1');
    r.run_seconds(1.35)?;
    r.reset_cooldowns();
    r.press_char('8');
    r.run_seconds(1.40)?;

    // ── Child: evolve, confetti, bubble bath ────────────────────────────────
    {
        let g = &mut r.app.game;
        g.age = BABY_END - 0.30;
        g.bond = 48.0;
    }
    r.run_until_stage(Stage::Child, 40)?;
    r.mark("child");
    r.run_seconds(1.35)?;
    r.press_char('4');
    r.run_seconds(1.75)?;

    // ── Teen: evolve, then a short, winning round of Catch the Stars ────────
    {
        let g = &mut r.app.game;
        g.age = CHILD_END - 0.30;
        g.bond = 68.0;
    }
    r.run_until_stage(Stage::Teen, 40)?;
    r.mark("teen");
    r.run_seconds(1.30)?;

    {
        let g = &mut r.app.game;
        g.rng = Rng::from_seed(MINI_SEED);
        g.energy = 85.0;
        g.satiety = 60.0;
        g.happiness = 78.0;
    }
    r.press_char('3');
    if let Some(mini) = r.app.mini.as_mut() {
        mini.seek_to_remaining(MINI_REMAINING);
    }
    r.mark("play");
    let mut mini_frames = 0;
    while r.app.mode == Mode::MiniGame && mini_frames < 200 {
        let key = autopilot(&r.app);
        r.step(key)?;
        mini_frames += 1;
    }
    if r.app.mode == Mode::MiniGame {
        return Err(io::Error::other("mini-game did not finish"));
    }
    let final_message = r.app.messages().back().cloned().unwrap_or_default();
    println!("mini-game: {mini_frames} frames, final message: {final_message}");
    r.mark("play_done");
    r.run_seconds(1.65)?;

    // ── Adult: Spark, then flash through Dewdrop and Pebble ─────────────────
    {
        let g = &mut r.app.game;
        g.age = TEEN_END - 0.30;
        g.discipline = 62.0;
        g.bond = 88.0;
        g.species = Species::None;
    }
    r.run_until_stage(Stage::Adult, 40)?;
    r.mark("adult");
    r.run_seconds(1.15)?;

    r.reset_cooldowns();
    r.app.game.satiety = 50.0;
    r.app.game.happiness = 78.0;
    r.press_char('2');
    r.mark("form_spark");
    r.run_seconds(1.2)?;

    r.app.game.species = Species::Dewdrop;
    r.reset_cooldowns();
    r.app.game.satiety = 45.0;
    r.app.game.happiness = 80.0;
    r.press_char('2');
    r.mark("form_dewdrop");
    r.run_seconds(1.2)?;

    r.app.game.species = Species::Pebble;
    r.reset_cooldowns();
    r.app.game.happiness = 80.0;
    r.press_char('8');
    r.mark("form_pebble");
    r.run_seconds(1.2)?;

    // ── Elder: evolve, crown, one gentle pat ────────────────────────────────
    {
        let g = &mut r.app.game;
        g.species = Species::Dewdrop;
        g.bond = 100.0;
        g.happiness = 82.0;
        g.age = ADULT_END - 0.30;
    }
    r.run_until_stage(Stage::Elder, 40)?;
    r.mark("elder");
    r.run_seconds(1.25)?;
    r.reset_cooldowns();
    r.app.game.happiness = 90.0;
    r.press_char('8');
    r.run_seconds(1.45)?;
    r.run(6)?; // let the last hearts fade

    // ── Night: tuck in under the stars, then wake for morning ───────────────
    r.app.game.energy = 55.0;
    r.press_char('5');
    r.mark("night");
    r.run(76)?;
    r.press_char('5');
    r.mark("sunrise");
    r.run(24)?;

    // ── Outro: idle meadow behind the end card ──────────────────────────────
    r.mark("outro");
    r.run(62)?;
    r.mark("end");

    r.out.flush()?;
    r.write_manifest(output_dir)?;
    println!(
        "captured {} frames ({:.2}s) at {FPS} fps -> {}",
        r.frame,
        r.frame as f64 / f64::from(FPS),
        output_dir.display()
    );
    Ok(())
}

/// Drive the battle auto-pilot: move in a wavering circle and steer away from
/// the nearest enemy. Returns the desired key states for A/D/W/S.
fn battle_desired_keys(app: &App, time: f64) -> [bool; 4] {
    let Some(battle) = app.battle() else {
        return [false; 4];
    };
    let angle = time * 1.55;
    let mut dx = angle.cos();
    let mut dy = angle.sin();
    if let Some(enemy) = battle.enemies.iter().min_by(|a, b| {
        let da = (a.x - battle.player_x).powi(2) + (a.y - battle.player_y).powi(2);
        let db = (b.x - battle.player_x).powi(2) + (b.y - battle.player_y).powi(2);
        da.total_cmp(&db)
    }) {
        let ex = battle.player_x - enemy.x;
        let ey = battle.player_y - enemy.y;
        let distance = (ex * ex + ey * ey).sqrt().max(0.001);
        if distance < 17.0 {
            dx = ex / distance + angle.cos() * 0.35;
            dy = ey / distance + angle.sin() * 0.35;
        }
    }
    [dx < -0.25, dx > 0.25, dy < -0.25, dy > 0.25]
}

fn update_battle_keys(r: &mut Recorder, held: &mut [bool; 4], time: f64) {
    let keys = [
        KeyCode::Char('a'),
        KeyCode::Char('d'),
        KeyCode::Char('w'),
        KeyCode::Char('s'),
    ];
    let desired = battle_desired_keys(&r.app, time);
    for index in 0..4 {
        if held[index] != desired[index] {
            r.set_direction(keys[index], desired[index]);
            held[index] = desired[index];
        }
    }
}

fn build_demo_depot() -> Depot {
    let mut depot = Depot::empty();
    let mut axe = Item::from_parts(31, GearKind::Weapon, Rarity::Legendary);
    axe.name = "Mythic Axe".to_string();
    axe.appearance = Appearance {
        shape: 3,
        pattern: 1,
        primary: 1,
        secondary: 5,
        accent: 8,
    };
    axe.stats = Stats {
        attack: 5,
        speed: 2,
        crit: 25,
        haste: 20,
        ..Stats::default()
    };
    axe.rate = 0.5;
    axe.synergy = Synergy {
        stat: StatKind::Attack,
        amount: 3,
        target: SynergyTarget::Weapons,
    };

    let mut bow = Item::from_parts(47, GearKind::Weapon, Rarity::Epic);
    bow.name = "Gilded Bow".to_string();
    bow.appearance = Appearance {
        shape: 1,
        pattern: 7,
        primary: 4,
        secondary: 9,
        accent: 1,
    };
    bow.stats = Stats {
        attack: 3,
        speed: 3,
        crit: 18,
        haste: 16,
        ..Stats::default()
    };
    bow.rate = 0.7;
    bow.synergy = Synergy {
        stat: StatKind::Crit,
        amount: 2,
        target: SynergyTarget::Weapons,
    };

    let mut lamp = Item::from_parts(59, GearKind::Decor, Rarity::Legendary);
    lamp.name = "Starlight Lamp".to_string();
    lamp.appearance = Appearance {
        shape: 0,
        pattern: 6,
        primary: 1,
        secondary: 8,
        accent: 2,
    };
    lamp.stats = Stats {
        defense: 4,
        health: 25,
        speed: 5,
        crit: 5,
        haste: 6,
        ..Stats::default()
    };
    lamp.synergy = Synergy {
        stat: StatKind::Haste,
        amount: 3,
        target: SynergyTarget::All,
    };

    let mut cushion = Item::from_parts(67, GearKind::Decor, Rarity::Epic);
    cushion.name = "Velvet Cushion".to_string();
    cushion.appearance = Appearance {
        shape: 6,
        pattern: 2,
        primary: 15,
        secondary: 3,
        accent: 0,
    };
    cushion.stats = Stats {
        defense: 2,
        health: 15,
        speed: 8,
        crit: 5,
        haste: 5,
        ..Stats::default()
    };
    cushion.synergy = Synergy {
        stat: StatKind::Speed,
        amount: 2,
        target: SynergyTarget::All,
    };

    depot.slots[0] = Some(axe);
    depot.slots[1] = Some(lamp);
    depot.slots[2] = Some(bow);
    depot.slots[3] = Some(cushion);
    depot.worn = [Some(0), Some(1), Some(3)];
    depot
}

fn prepare_battle_game(app: &mut App) {
    let g = &mut app.game;
    g.stage = Stage::Adult;
    g.species = Species::Spark;
    g.age = 20.0 * 3600.0;
    g.satiety = 80.0;
    g.happiness = 82.0;
    g.energy = 96.0;
    g.hygiene = 88.0;
    g.health = 100.0;
    g.asleep = false;
    g.alive = true;
    g.sick = false;
    g.death = None;
    g.depot = build_demo_depot();
    g.character.stats = Stats {
        attack: 3,
        defense: 6,
        health: 46,
        speed: 18,
        crit: 10,
        haste: 12,
    };
}

/// Capture the Delve battle + loot-reveal showcase into `output_dir`.
pub fn capture_battle(output_dir: &Path) -> io::Result<()> {
    let mut r = Recorder::new(output_dir)?;
    prepare_battle_game(&mut r.app);
    r.press_char('b');
    if r.app.mode != Mode::ConfirmBattle {
        return Err(io::Error::other("battle confirmation did not open"));
    }
    r.press_char('y');
    if r.app.mode != Mode::Battle {
        return Err(io::Error::other("battle did not start"));
    }

    // Start near the late-game swarm and warm up without recording.
    if let Some(battle) = r.app.battle.as_mut() {
        battle.time = 37.0;
    }
    let mut held = [false; 4];
    for step in 0..40 {
        update_battle_keys(&mut r, &mut held, step as f64 * 0.04);
        r.warm(1.0 / f64::from(FPS));
    }

    r.mark("battle");
    let mut battle_frames = 0usize;
    let mut prepared_loot = false;
    while r.app.mode == Mode::Battle && battle_frames < 220 {
        let finished = r
            .app
            .battle
            .as_ref()
            .is_some_and(|battle| battle.finished());
        if finished {
            break;
        }
        let mut battle_time = 0.0;
        if let Some(battle) = r.app.battle.as_mut() {
            if !prepared_loot && battle.time_left() <= 0.16 {
                // Demo script: guarantee the showcase loot roll (Epic + Legendary).
                battle.kills = 40;
                battle.hp = battle.max_hp;
                r.app.game.rng = Rng::from_seed(27);
                prepared_loot = true;
            }
            battle_time = battle.time;
        }
        update_battle_keys(&mut r, &mut held, battle_time);
        r.step(None)?;
        battle_frames += 1;
    }
    for index in 0..4 {
        if held[index] {
            let keys = [
                KeyCode::Char('a'),
                KeyCode::Char('d'),
                KeyCode::Char('w'),
                KeyCode::Char('s'),
            ];
            r.set_direction(keys[index], false);
            held[index] = false;
        }
    }
    if r.app.mode != Mode::Battle
        || !r
            .app
            .battle
            .as_ref()
            .is_some_and(|battle| battle.finished())
    {
        return Err(io::Error::other(format!(
            "battle did not finish cleanly after {battle_frames} frames"
        )));
    }
    r.mark("victory");
    r.run_seconds(0.9)?;
    r.mark("loot_landed");
    r.run_seconds(6.6)?;
    r.mark("end");
    r.out.flush()?;
    r.write_manifest(output_dir)?;
    println!(
        "captured battle: {} frames ({:.2}s), loot: {}",
        r.frame,
        r.frame as f64 / f64::from(FPS),
        r.app
            .battle_loot
            .iter()
            .map(|item| format!("{} ({})", item.name, item.rarity.label()))
            .collect::<Vec<_>>()
            .join(", ")
    );
    Ok(())
}
