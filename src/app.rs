use std::collections::VecDeque;
use std::path::Path;
use std::time::Duration;

use crossterm::event::{
    KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use crate::clock::Delta;
use crate::engine::{EngineGraphics, ShellGame};
use crate::game::battle::{Battle, BattleState};
use crate::game::items::{DEPOT_COLS, DEPOT_ROWS, Item};
use crate::game::{Action, Event, Game, MiniGame, MiniSummary, format_span};
use crate::store::{LoadOutcome, Saved, Store};
use crate::studio::StudioState;
use crate::ui::{self, Canvas};

pub(crate) const LOG_LIMIT: usize = 3;
const AUTOSAVE_SECS: f64 = 30.0;
const MESSAGE_FRESH_SECS: f64 = 3.5;
const MAX_NAME_LEN: usize = 12;
const DEFAULT_NAME: &str = "Mochi";
const MINI_HOLD_STEP: f64 = 0.075;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    NameEntry,
    Active,
    Help,
    ConfirmQuit,
    MiniGame,
    ConfirmBattle,
    Depot,
    Battle,
    Recover,
    Dead,
    Studio,
}

#[derive(Debug, Clone, Copy, Default)]
struct Hold {
    held: bool,
    repeating: bool,
    age: f64,
}

impl Hold {
    fn press(&mut self, repeated: bool) {
        if self.held || repeated {
            self.repeating = true;
        }
        self.held = true;
        self.age = 0.0;
    }

    fn release(&mut self) {
        *self = Self::default();
    }

    fn advance(&mut self, dt: f64, reliable_release: bool, allow_grace: bool) -> bool {
        if !self.held {
            return false;
        }
        self.age += dt;
        if reliable_release {
            if self.age > 5.0 {
                self.release();
                return false;
            }
            return true;
        }
        if self.repeating {
            if self.age > 0.14 {
                self.release();
                return false;
            }
            true
        } else if allow_grace {
            // Legacy terminals send auto-repeat presses but no key-up event.
            // Keep continuous movement alive long enough to bridge the OS
            // repeat delay, then auto-repeat events keep refreshing it.
            if self.age > 0.85 {
                self.release();
                false
            } else {
                true
            }
        } else {
            false
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct Holds {
    left: Hold,
    right: Hold,
    up: Hold,
    down: Hold,
}

impl Holds {
    fn clear(&mut self) {
        *self = Self::default();
    }

    fn direction(code: &KeyCode) -> Option<u8> {
        match code {
            KeyCode::Left | KeyCode::Char('a' | 'A') => Some(0),
            KeyCode::Right | KeyCode::Char('d' | 'D') => Some(1),
            KeyCode::Up | KeyCode::Char('w' | 'W') => Some(2),
            KeyCode::Down | KeyCode::Char('s' | 'S') => Some(3),
            _ => None,
        }
    }

    /// Returns true when this is a fresh press (not an auto-repeat).
    ///
    /// On terminals that report key releases, orthogonal holds can coexist for
    /// diagonal movement. On legacy terminals without key-up events, a new
    /// direction takes exclusive control immediately: otherwise a stale old
    /// direction ghosts alongside the new one for the grace window, halving
    /// speed and making turns feel delayed.
    fn press(&mut self, code: &KeyCode, repeated: bool, exclusive: bool) -> bool {
        let Some(direction) = Self::direction(code) else {
            return false;
        };
        if exclusive {
            self.clear();
        } else {
            match direction {
                0 => self.right.release(),
                1 => self.left.release(),
                2 => self.down.release(),
                _ => self.up.release(),
            }
        }
        let hold = match direction {
            0 => &mut self.left,
            1 => &mut self.right,
            2 => &mut self.up,
            _ => &mut self.down,
        };
        let fresh = !hold.held && !repeated;
        hold.press(repeated);
        fresh
    }

    fn release(&mut self, code: &KeyCode) {
        match Self::direction(code) {
            Some(0) => self.left.release(),
            Some(1) => self.right.release(),
            Some(2) => self.up.release(),
            Some(3) => self.down.release(),
            _ => {}
        }
    }

    fn axes(&mut self, dt: f64, reliable_release: bool, allow_grace: bool) -> (f64, f64) {
        let left = self.left.advance(dt, reliable_release, allow_grace);
        let right = self.right.advance(dt, reliable_release, allow_grace);
        let up = self.up.advance(dt, reliable_release, allow_grace);
        let down = self.down.advance(dt, reliable_release, allow_grace);
        (
            f64::from(right) - f64::from(left),
            f64::from(down) - f64::from(up),
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EffectKind {
    Meal,
    Treat,
    Clean,
    Medicine,
    Train,
    Pet,
    Play,
    Hatch,
    Evolve,
}

impl EffectKind {
    fn from_action(action: Action) -> Option<Self> {
        match action {
            Action::Meal => Some(Self::Meal),
            Action::Treat => Some(Self::Treat),
            Action::Clean => Some(Self::Clean),
            Action::Medicine => Some(Self::Medicine),
            Action::Train => Some(Self::Train),
            Action::Pet => Some(Self::Pet),
            Action::Sleep => None,
        }
    }

    fn duration(self) -> f64 {
        match self {
            Self::Meal => 1.3,
            Self::Treat => 1.5,
            Self::Clean => 1.8,
            Self::Medicine => 1.4,
            Self::Train => 1.4,
            Self::Pet => 1.6,
            Self::Play => 1.8,
            Self::Hatch => 2.4,
            Self::Evolve => 2.6,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Effect {
    pub kind: EffectKind,
    pub age: f64,
    pub duration: f64,
}

impl Effect {
    fn new(kind: EffectKind) -> Self {
        Self {
            kind,
            age: 0.0,
            duration: kind.duration(),
        }
    }
}

pub struct App {
    pub(crate) game: Game,
    pub(crate) mode: Mode,
    pub(crate) confirm_return: Mode,
    pub(crate) mini: Option<MiniGame>,
    pub(crate) name_input: String,
    pub(crate) name_generation: u32,
    pub(crate) recovery_backup: Option<Saved>,
    pub(crate) recovery_message: String,
    pub(crate) messages: VecDeque<String>,
    pub(crate) has_game: bool,
    pub(crate) should_quit: bool,
    pub(crate) exit_warning: Option<String>,
    pub(crate) anim_time: f64,
    pub(crate) night: f64,
    pub(crate) effect: Option<Effect>,
    pub(crate) battle: Option<Battle>,
    pub(crate) battle_loot: Vec<Item>,
    pub(crate) battle_result_age: f64,
    pub(crate) depot_cursor: usize,
    pub(crate) depot_held: Option<usize>,
    pub(crate) depot_message: String,
    pub(crate) studio: StudioState,
    battle_rewarded: bool,
    reliable_release: bool,
    holds: Holds,
    mini_step_timer: f64,
    message_age: f64,
    autosave: f64,
    store: Store,
}

impl App {
    pub fn new(store: Store, now: u64, seed: u64) -> Self {
        let mut app = Self {
            game: Game::new(DEFAULT_NAME, 1, seed),
            mode: Mode::NameEntry,
            confirm_return: Mode::Active,
            mini: None,
            name_input: String::new(),
            name_generation: 1,
            recovery_backup: None,
            recovery_message: String::new(),
            messages: VecDeque::new(),
            has_game: false,
            should_quit: false,
            exit_warning: None,
            anim_time: 0.0,
            night: 0.0,
            effect: None,
            battle: None,
            battle_loot: Vec::new(),
            battle_result_age: 0.0,
            depot_cursor: 0,
            depot_held: None,
            depot_message: String::new(),
            studio: StudioState::new(),
            battle_rewarded: false,
            reliable_release: true,
            holds: Holds::default(),
            mini_step_timer: 0.0,
            message_age: 0.0,
            autosave: 0.0,
            store,
        };

        match app.store.load() {
            LoadOutcome::Missing => app.begin_name_entry(1),
            LoadOutcome::Loaded(saved) => app.resume(saved, now, None),
            LoadOutcome::Corrupt { message, backup } => {
                app.mode = Mode::Recover;
                app.confirm_return = Mode::Recover;
                app.recovery_message = message;
                app.recovery_backup = backup;
            }
        }
        app
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn should_quit(&self) -> bool {
        self.should_quit
    }

    pub fn game(&self) -> &Game {
        &self.game
    }

    pub fn mini(&self) -> Option<&MiniGame> {
        self.mini.as_ref()
    }

    pub fn battle(&self) -> Option<&Battle> {
        self.battle.as_ref()
    }

    /// Tell the app whether the terminal reports key-release events.
    pub fn set_reliable_release(&mut self, reliable: bool) {
        self.reliable_release = reliable;
    }

    pub fn messages(&self) -> &VecDeque<String> {
        &self.messages
    }

    /// The newest message while it is fresh enough to show as a toast.
    pub(crate) fn recent_message(&self) -> Option<&str> {
        if self.message_age < MESSAGE_FRESH_SECS {
            self.messages.back().map(String::as_str)
        } else {
            None
        }
    }

    pub fn store_path(&self) -> &Path {
        self.store.path()
    }

    pub fn exit_warning(&self) -> Option<&str> {
        self.exit_warning.as_deref()
    }

    /// Normal frame tick. Simulation advances only while a living pet is being
    /// watched (or while a reference screen is open); mini-game time is separate.
    pub fn tick(&mut self, dt: f64, now: u64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        self.anim_time += dt;
        self.message_age += dt;
        self.advance_effect(dt);
        self.update_night(dt);
        if self.mode == Mode::MiniGame {
            self.tick_mini(dt, now);
            return;
        }
        if self.mode == Mode::Battle {
            self.tick_battle(dt, now);
            return;
        }
        if self.mode == Mode::Depot {
            self.holds.clear();
            return;
        }
        if !self.simulating() {
            return;
        }

        let events = self.game.advance(dt);
        self.record_events(events);
        if self.mode == Mode::Dead || !self.game.alive {
            self.autosave = 0.0;
            self.save_now(now);
            return;
        }

        self.autosave += dt;
        if self.autosave >= AUTOSAVE_SECS {
            self.autosave = 0.0;
            self.save_now(now);
        }
    }

    /// A gap large enough to be a suspend or clock jump goes through the same
    /// capped offline policy as loading a save between sessions.
    pub fn tick_away(&mut self, seconds: f64, now: u64) {
        if !seconds.is_finite() || seconds <= 0.0 || !self.has_game {
            return;
        }
        if self.mode == Mode::MiniGame {
            self.abort_mini(now);
        }
        if self.mode == Mode::Battle {
            self.battle = None;
            self.battle_loot.clear();
            self.holds.clear();
            self.mode = Mode::Active;
        }
        if matches!(self.mode, Mode::ConfirmBattle | Mode::Depot | Mode::Studio) {
            self.holds.clear();
            self.mode = Mode::Active;
        }
        if !matches!(self.mode, Mode::Active | Mode::Help | Mode::ConfirmQuit) {
            return;
        }
        if !self.game.alive {
            self.mode = Mode::Dead;
            return;
        }

        self.mode = Mode::Active;
        let events = self.game.advance_offline(seconds);
        self.record_events(events);
        self.log(format!(
            "Welcome back! You were away for {}.",
            format_span(seconds as u64)
        ));
        self.night = self.night_target();
        self.autosave = 0.0;
        self.save_now(now);
    }

    fn advance_effect(&mut self, dt: f64) {
        if let Some(effect) = self.effect.as_mut() {
            effect.age += dt;
            if effect.age >= effect.duration {
                self.effect = None;
            }
        }
    }

    fn night_target(&self) -> f64 {
        f64::from(self.has_game && self.game.alive && self.game.asleep)
    }

    fn update_night(&mut self, dt: f64) {
        let target = self.night_target();
        let step = dt / 0.7;
        if self.night < target {
            self.night = (self.night + step).min(target);
        } else {
            self.night = (self.night - step).max(target);
        }
    }

    fn simulating(&self) -> bool {
        self.has_game
            && self.game.alive
            && matches!(self.mode, Mode::Active | Mode::Help | Mode::ConfirmQuit)
    }

    fn tick_mini(&mut self, dt: f64, now: u64) {
        let (dx, _) = self.holds.axes(dt, self.reliable_release, false);
        if dx != 0.0 {
            self.mini_step_timer -= dt;
            if self.mini_step_timer <= 0.0 {
                if let Some(mini) = self.mini.as_mut() {
                    if dx < 0.0 {
                        mini.move_left();
                    } else {
                        mini.move_right();
                    }
                }
                self.mini_step_timer = MINI_HOLD_STEP;
            }
        } else {
            self.mini_step_timer = 0.0;
        }
        let Some(mini) = self.mini.as_mut() else {
            self.mode = Mode::Active;
            return;
        };
        let outcome = mini.tick(dt, &mut self.game.rng);
        if let Some(summary) = outcome {
            self.finish_mini(summary, now);
        }
    }

    fn tick_battle(&mut self, dt: f64, now: u64) {
        let (dx, dy) = self.holds.axes(dt, self.reliable_release, true);
        let finished = if let Some(battle) = self.battle.as_mut() {
            battle.tick(dt, dx, dy);
            battle.finished()
        } else {
            self.mode = Mode::Active;
            return;
        };
        if finished {
            self.battle_result_age += dt;
        }
        if finished && !self.battle_rewarded {
            self.battle_rewarded = true;
            let (victory, kills, time) = self
                .battle
                .as_ref()
                .map(|battle| {
                    (
                        battle.state == BattleState::Victory,
                        battle.kills,
                        battle.time,
                    )
                })
                .unwrap_or((false, 0, 0.0));
            let (loot, events) = self.game.finish_battle(victory, kills, time);
            self.battle_loot = loot;
            self.record_events(events);
            self.autosave = 0.0;
            self.save_now(now);
        }
    }

    fn finish_mini(&mut self, summary: MiniSummary, now: u64) {
        self.mini = None;
        self.holds.clear();
        self.mode = if self.game.alive {
            Mode::Active
        } else {
            Mode::Dead
        };
        if !self.game.alive {
            return;
        }
        let events = self.game.finish_play(summary.score, summary.completed);
        self.record_events(events);
        if summary.completed {
            self.effect = Some(Effect::new(EffectKind::Play));
        }
        self.autosave = 0.0;
        self.save_now(now);
    }

    fn abort_mini(&mut self, now: u64) {
        if let Some(mini) = self.mini.as_ref() {
            let summary = mini.abort();
            self.finish_mini(summary, now);
        } else {
            self.mode = Mode::Active;
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent, now: u64) {
        if key.kind == KeyEventKind::Release {
            self.holds.release(&key.code);
            return;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            if matches!(key.code, KeyCode::Char('c' | 'C')) {
                self.interrupt(now);
            }
            return;
        }
        if key.modifiers.contains(KeyModifiers::ALT) {
            return;
        }
        let repeated = key.kind == KeyEventKind::Repeat;
        let fresh_press = self
            .holds
            .press(&key.code, repeated, !self.reliable_release);

        match self.mode {
            Mode::NameEntry => self.key_name(key, now),
            Mode::Active => {
                if !repeated {
                    self.key_active(key, now);
                }
            }
            Mode::Help => self.key_help(key),
            Mode::ConfirmQuit => self.key_confirm(key, now),
            Mode::MiniGame => self.key_mini(key, fresh_press, now),
            Mode::ConfirmBattle => self.key_battle_confirm(key, now),
            Mode::Depot => self.key_depot(key, now),
            Mode::Battle => self.key_battle(key, now),
            Mode::Recover => self.key_recover(key, now),
            Mode::Dead => self.key_dead(key),
            Mode::Studio => self.key_studio(key),
        }
    }

    /// Handle mouse clicks, drags and wheel events.
    ///
    /// In the main screen the action rows are clickable; in the 3D Studio a
    /// left-button drag orbits the camera and the wheel zooms.
    pub fn handle_mouse(&mut self, mouse: MouseEvent, width: u16, height: u16, now: u64) {
        match self.mode {
            Mode::Studio => {
                self.studio.handle_mouse(mouse);
            }
            Mode::Active => {
                if matches!(mouse.kind, MouseEventKind::Down(MouseButton::Left)) {
                    self.click_action(mouse.column, mouse.row, width, height, now);
                }
            }
            Mode::Battle => {
                if matches!(
                    mouse.kind,
                    MouseEventKind::Down(MouseButton::Left)
                        | MouseEventKind::Drag(MouseButton::Left)
                ) {
                    self.click_battle_target(mouse.column, mouse.row, width, height);
                }
            }
            _ => {}
        }
    }

    fn click_battle_target(&mut self, column: u16, row: u16, width: u16, height: u16) {
        if width == 0 || height == 0 {
            return;
        }
        let row = i32::from(row);
        let height_i = i32::from(height);
        if row == 0 || row >= height_i - 1 {
            return;
        }
        let Some(battle) = self.battle.as_mut() else {
            return;
        };
        if battle.finished() {
            return;
        }
        let scene_rows = (height_i - 2).max(1);
        let col = f64::from(column.min(width - 1));
        let rel_row = row - 1;
        let cam_x = battle.player_x - f64::from(width) / 2.0;
        let cam_y = battle.player_y - f64::from(scene_rows);
        let world_x = cam_x + col + 0.5;
        let world_y = cam_y + f64::from(rel_row) * 2.0 + 1.0;
        battle.set_move_target(world_x, world_y);
        self.holds.clear();
    }

    fn click_action(&mut self, column: u16, row: u16, width: u16, height: u16, now: u64) {
        if width == 0 || height == 0 {
            return;
        }
        let compact = width < 64 || height < 15;
        let bottom_row = if compact { height - 1 } else { height - 2 };
        let offset = if row == 0 {
            0
        } else if row == bottom_row {
            4
        } else {
            return;
        };
        let column = u32::from(column.min(width - 1));
        let width = u32::from(width);
        let slot = (column * 4 / width).min(3) as usize;
        match offset + slot {
            0 => self.care(Action::Meal, now),
            1 => self.care(Action::Treat, now),
            2 => self.start_mini(),
            3 => self.care(Action::Clean, now),
            4 => self.care(Action::Sleep, now),
            5 => self.care(Action::Medicine, now),
            6 => self.care(Action::Train, now),
            _ => self.care(Action::Pet, now),
        }
    }

    fn key_studio(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc | KeyCode::Char('v' | 'V') | KeyCode::Enter => {
                self.studio.reset_camera();
                self.mode = Mode::Active;
            }
            KeyCode::Char('r' | 'R') => self.studio.reset_camera(),
            KeyCode::Char('q' | 'Q') => self.open_confirm(),
            KeyCode::Left | KeyCode::Char('a' | 'A') => self.studio.orbit_step(-0.18, 0.0),
            KeyCode::Right | KeyCode::Char('d' | 'D') => self.studio.orbit_step(0.18, 0.0),
            KeyCode::Up | KeyCode::Char('w' | 'W') => self.studio.orbit_step(0.0, -0.1),
            KeyCode::Down | KeyCode::Char('s' | 'S') => self.studio.orbit_step(0.0, 0.1),
            KeyCode::Char('+' | '=') => self.studio.zoom(1.0),
            KeyCode::Char('-' | '_') => self.studio.zoom(-1.0),
            _ => {}
        }
    }

    fn interrupt(&mut self, now: u64) {
        match self.mode {
            Mode::ConfirmQuit => self.confirm_quit(now),
            Mode::Recover => self.should_quit = true,
            Mode::MiniGame => {
                self.abort_mini(now);
                self.open_confirm();
            }
            Mode::Battle | Mode::ConfirmBattle | Mode::Depot => {
                self.battle = None;
                self.battle_loot.clear();
                self.holds.clear();
                self.mode = Mode::Active;
                self.open_confirm();
            }
            _ => self.open_confirm(),
        }
    }

    fn key_name(&mut self, key: KeyEvent, now: u64) {
        match key.code {
            KeyCode::Char(ch) if name_char(ch) => {
                if self.name_input.chars().count() < MAX_NAME_LEN {
                    self.name_input.push(ch);
                }
            }
            KeyCode::Backspace => {
                self.name_input.pop();
            }
            KeyCode::Enter => self.submit_name(now),
            KeyCode::Esc if self.has_game => self.mode = Mode::Dead,
            _ => {}
        }
    }

    fn key_active(&mut self, key: KeyEvent, now: u64) {
        if let KeyCode::Char(ch) = key.code {
            self.active_char(ch.to_ascii_lowercase(), now);
        }
    }

    fn active_char(&mut self, ch: char, now: u64) {
        match ch {
            '1' => self.care(Action::Meal, now),
            '2' => self.care(Action::Treat, now),
            '3' => self.start_mini(),
            '4' => self.care(Action::Clean, now),
            '5' => self.care(Action::Sleep, now),
            '6' => self.care(Action::Medicine, now),
            '7' => self.care(Action::Train, now),
            '8' => self.care(Action::Pet, now),
            'b' => self.open_battle_confirm(),
            'd' | 'i' => self.open_depot(),
            'v' => self.open_studio(),
            'h' | '?' => self.mode = Mode::Help,
            's' => self.manual_save(now),
            'q' => self.open_confirm(),
            _ => {}
        }
    }

    fn open_battle_confirm(&mut self) {
        if let Err(reason) = self.game.can_battle() {
            self.log(reason);
        } else {
            self.holds.clear();
            self.mode = Mode::ConfirmBattle;
        }
    }

    fn start_battle(&mut self, now: u64) {
        if let Err(reason) = self.game.can_battle() {
            self.log(reason);
            self.mode = Mode::Active;
            return;
        }
        let seed = now.rotate_left(17)
            ^ self.game.hatch_seed.rotate_left(7)
            ^ self.game.age.to_bits()
            ^ u64::from(self.game.generation);
        self.battle = Some(Battle::new(&self.game, seed));
        self.battle_loot.clear();
        self.battle_result_age = 0.0;
        self.battle_rewarded = false;
        self.holds.clear();
        self.mode = Mode::Battle;
    }

    fn key_battle_confirm(&mut self, key: KeyEvent, now: u64) {
        match key.code {
            KeyCode::Char('y' | 'Y') | KeyCode::Enter => self.start_battle(now),
            KeyCode::Char('n' | 'N' | 'q' | 'Q') | KeyCode::Esc => {
                self.holds.clear();
                self.mode = Mode::Active;
            }
            _ => {}
        }
    }

    fn key_battle(&mut self, key: KeyEvent, now: u64) {
        let finished = self.battle.as_ref().is_some_and(Battle::finished);
        if finished {
            if matches!(
                key.code,
                KeyCode::Enter
                    | KeyCode::Esc
                    | KeyCode::Char(' ')
                    | KeyCode::Char('b' | 'B' | 'd' | 'D')
            ) {
                self.leave_battle();
            }
        } else if key.code == KeyCode::Esc {
            self.flee_battle(now);
        }
    }

    fn leave_battle(&mut self) {
        self.battle = None;
        self.battle_loot.clear();
        self.battle_result_age = 0.0;
        self.battle_rewarded = false;
        self.holds.clear();
        self.mode = Mode::Active;
    }

    fn flee_battle(&mut self, now: u64) {
        self.battle = None;
        self.battle_loot.clear();
        self.battle_result_age = 0.0;
        self.battle_rewarded = false;
        self.holds.clear();
        self.mode = Mode::Active;
        self.log(format!("{} fled the Delve.", self.game.name));
        self.autosave = 0.0;
        self.save_now(now);
    }

    fn open_studio(&mut self) {
        self.holds.clear();
        self.studio.reset_camera();
        self.mode = Mode::Studio;
    }

    fn open_depot(&mut self) {
        self.holds.clear();
        self.depot_held = None;
        self.depot_message.clear();
        self.depot_cursor = self
            .game
            .depot()
            .items()
            .next()
            .map(|(slot, _)| slot)
            .unwrap_or(0);
        self.mode = Mode::Depot;
    }

    fn key_depot(&mut self, key: KeyEvent, now: u64) {
        let col = (self.depot_cursor % DEPOT_COLS) as i32;
        let row = (self.depot_cursor / DEPOT_COLS) as i32;
        match key.code {
            KeyCode::Left | KeyCode::Char('a' | 'A') => {
                let next = (col - 1).max(0) as usize;
                self.depot_cursor = row as usize * DEPOT_COLS + next;
            }
            KeyCode::Right | KeyCode::Char('d' | 'D') => {
                let next = (col + 1).min(DEPOT_COLS as i32 - 1) as usize;
                self.depot_cursor = row as usize * DEPOT_COLS + next;
            }
            KeyCode::Up | KeyCode::Char('w' | 'W') => {
                let next = (row - 1).max(0) as usize;
                self.depot_cursor = next * DEPOT_COLS + col as usize;
            }
            KeyCode::Down | KeyCode::Char('s' | 'S') => {
                let next = (row + 1).min(DEPOT_ROWS as i32 - 1) as usize;
                self.depot_cursor = next * DEPOT_COLS + col as usize;
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                if let Some(source) = self.depot_held.take() {
                    if source != self.depot_cursor {
                        self.game.depot_mut().swap(source, self.depot_cursor);
                        self.depot_message =
                            format!("Moved item to cubby {}.", self.depot_cursor + 1);
                        self.autosave = 0.0;
                        self.save_now(now);
                    } else {
                        self.depot_message = "Put the item back.".to_string();
                    }
                } else if self.game.depot().get(self.depot_cursor).is_some() {
                    self.depot_held = Some(self.depot_cursor);
                    self.depot_message =
                        "Picked up. Move and press Enter to place or swap.".to_string();
                } else {
                    self.depot_message = "Empty cubby.".to_string();
                }
            }
            KeyCode::Char('e' | 'E') => match self.game.depot_mut().equip(self.depot_cursor) {
                Ok(message) => {
                    self.depot_message = message;
                    self.autosave = 0.0;
                    self.save_now(now);
                }
                Err(message) => self.depot_message = message,
            },
            KeyCode::Char('x' | 'X') | KeyCode::Delete | KeyCode::Backspace => {
                if self.game.depot_mut().remove(self.depot_cursor).is_some() {
                    if self.depot_held == Some(self.depot_cursor) {
                        self.depot_held = None;
                    }
                    self.depot_message = "Discarded item.".to_string();
                    self.autosave = 0.0;
                    self.save_now(now);
                } else {
                    self.depot_message = "Nothing to discard.".to_string();
                }
            }
            KeyCode::Esc | KeyCode::Char('b' | 'B') => {
                if self.depot_held.take().is_some() {
                    self.depot_message = "Put the item back.".to_string();
                } else {
                    self.holds.clear();
                    self.mode = Mode::Active;
                }
            }
            _ => {}
        }
    }

    fn care(&mut self, action: Action, now: u64) {
        let snapshot = |game: &Game| {
            (
                game.satiety,
                game.happiness,
                game.energy,
                game.hygiene,
                game.health,
                game.bond,
                game.discipline,
                game.weight,
                game.illness,
            )
        };
        let before = snapshot(&self.game);
        let events = self.game.apply(action);
        let changed = snapshot(&self.game) != before;
        if changed && let Some(kind) = EffectKind::from_action(action) {
            self.effect = Some(Effect::new(kind));
        }
        self.record_events(events);
        self.autosave = 0.0;
        self.save_now(now);
    }

    fn start_mini(&mut self) {
        match self.game.can_play() {
            Ok(()) => {
                self.mini = Some(MiniGame::new());
                self.holds.clear();
                self.mini_step_timer = 0.0;
                self.mode = Mode::MiniGame;
            }
            Err(reason) => self.log(reason),
        }
    }

    fn manual_save(&mut self, now: u64) {
        if self.save_now(now) {
            self.log("Game saved.");
        }
    }

    fn key_help(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('h' | 'H' | '?') | KeyCode::Esc | KeyCode::Enter => {
                self.mode = Mode::Active;
            }
            KeyCode::Char('q' | 'Q') => self.open_confirm(),
            _ => {}
        }
    }

    fn key_confirm(&mut self, key: KeyEvent, now: u64) {
        match key.code {
            KeyCode::Char('y' | 'Y') | KeyCode::Enter => self.confirm_quit(now),
            KeyCode::Char('n' | 'N' | 'q' | 'Q') | KeyCode::Esc => self.cancel_confirm(),
            _ => {}
        }
    }

    fn key_mini(&mut self, key: KeyEvent, fresh_press: bool, now: u64) {
        match key.code {
            KeyCode::Left | KeyCode::Char('a' | 'A') if fresh_press => {
                if let Some(mini) = self.mini.as_mut() {
                    mini.move_left();
                }
                self.mini_step_timer = MINI_HOLD_STEP;
            }
            KeyCode::Right | KeyCode::Char('d' | 'D') if fresh_press => {
                if let Some(mini) = self.mini.as_mut() {
                    mini.move_right();
                }
                self.mini_step_timer = MINI_HOLD_STEP;
            }
            KeyCode::Esc => self.abort_mini(now),
            _ => {}
        }
    }

    fn key_recover(&mut self, key: KeyEvent, now: u64) {
        match key.code {
            KeyCode::Char('b' | 'B') => {
                if let Some(saved) = self.recovery_backup.take() {
                    self.recovery_message.clear();
                    self.resume(saved, now, Some("Backup restored."));
                }
            }
            KeyCode::Char('n' | 'N') => {
                let generation = self
                    .recovery_backup
                    .take()
                    .map_or(1, |saved| saved.game.generation.saturating_add(1));
                self.has_game = false;
                self.begin_name_entry(generation);
            }
            KeyCode::Char('q' | 'Q') | KeyCode::Esc => self.should_quit = true,
            _ => {}
        }
    }

    fn key_dead(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('n' | 'N') | KeyCode::Enter => {
                let generation = self.game.generation.saturating_add(1);
                self.begin_name_entry(generation);
            }
            KeyCode::Char('q' | 'Q') => self.open_confirm(),
            _ => {}
        }
    }

    fn open_confirm(&mut self) {
        self.confirm_return = self.mode;
        self.mode = Mode::ConfirmQuit;
    }

    fn cancel_confirm(&mut self) {
        let target = self.confirm_return;
        let died_in_background =
            self.has_game && !self.game.alive && matches!(target, Mode::Active | Mode::Help);
        self.mode = if died_in_background {
            Mode::Dead
        } else {
            target
        };
    }

    fn confirm_quit(&mut self, now: u64) {
        if self.has_game
            && let Err(error) = self.store.save(&self.game, now)
        {
            self.exit_warning = Some(format!("Could not save before quitting: {error}"));
        }
        self.should_quit = true;
    }

    fn begin_name_entry(&mut self, generation: u32) {
        self.mode = Mode::NameEntry;
        self.name_generation = generation.max(1);
        self.name_input.clear();
        self.mini = None;
        self.battle = None;
        self.battle_loot.clear();
        self.battle_result_age = 0.0;
        self.battle_rewarded = false;
        self.depot_held = None;
        self.depot_message.clear();
        self.holds.clear();
        self.effect = None;
        self.night = 0.0;
    }

    fn submit_name(&mut self, now: u64) {
        let trimmed = self.name_input.trim();
        let name = if trimmed.is_empty() {
            DEFAULT_NAME
        } else {
            trimmed
        };
        let generation = self.name_generation.max(1);
        let seed = now.rotate_left(21) ^ u64::from(generation).wrapping_mul(0x9E37_79B9_7F4A_7C15);

        self.game = Game::new(name, generation, seed);
        self.has_game = true;
        self.mini = None;
        self.battle = None;
        self.battle_loot.clear();
        self.battle_result_age = 0.0;
        self.battle_rewarded = false;
        self.depot_held = None;
        self.depot_message.clear();
        self.holds.clear();
        self.mode = Mode::Active;
        self.autosave = 0.0;
        self.effect = None;
        self.night = 0.0;
        self.anim_time = 0.0;
        self.recovery_backup = None;
        self.recovery_message.clear();
        self.messages.clear();
        let trait_name = self.game.character().trait_kind.description();
        self.log(format!(
            "A new egg appeared! {trait_name}. Keep {name} warm for a minute."
        ));
        self.save_now(now);
    }

    fn resume(&mut self, saved: Saved, now: u64, prefix: Option<&str>) {
        let Saved { mut game, saved_at } = saved;
        let away = now.saturating_sub(saved_at);
        let events = if away > 0 {
            game.advance_offline(away as f64)
        } else {
            Vec::new()
        };

        self.game = game;
        self.has_game = true;
        self.mini = None;
        self.battle = None;
        self.battle_loot.clear();
        self.battle_result_age = 0.0;
        self.battle_rewarded = false;
        self.depot_held = None;
        self.depot_message.clear();
        self.holds.clear();
        self.autosave = 0.0;
        self.effect = None;
        self.night = self.night_target();
        self.messages.clear();
        self.mode = if self.game.alive {
            Mode::Active
        } else {
            Mode::Dead
        };
        self.confirm_return = self.mode;

        if let Some(prefix) = prefix {
            self.log(prefix);
        }
        self.record_events(events);
        if away > 0 {
            self.log(format!(
                "Welcome back! You were away for {}.",
                format_span(away)
            ));
        }

        if away > 0 || prefix.is_some() {
            self.save_now(now);
        }
    }

    fn record_events(&mut self, events: Vec<Event>) {
        let name = self.game.name.clone();
        for event in events {
            let died = matches!(event, Event::Died(_));
            let celebration = match event {
                Event::Hatched => Some(EffectKind::Hatch),
                Event::Evolved(_) => Some(EffectKind::Evolve),
                _ => None,
            };
            self.log(event.describe(&name));
            if let Some(kind) = celebration {
                self.effect = Some(Effect::new(kind));
            }
            if died {
                self.mini = None;
                self.effect = None;
                self.mode = Mode::Dead;
            }
        }
    }

    fn log(&mut self, text: impl Into<String>) {
        while self.messages.len() >= LOG_LIMIT {
            self.messages.pop_front();
        }
        self.messages.push_back(text.into());
        self.message_age = 0.0;
    }

    fn save_now(&mut self, now: u64) -> bool {
        if !self.has_game {
            return true;
        }
        match self.store.save(&self.game, now) {
            Ok(()) => true,
            Err(error) => {
                self.log(format!("Save failed: {error}"));
                false
            }
        }
    }
}

impl ShellGame for App {
    fn on_ready(&mut self, keyboard_enhanced: bool) {
        self.set_reliable_release(keyboard_enhanced);
    }

    fn update(&mut self, delta: Delta, now: u64) {
        match delta {
            Delta::Active(elapsed) => self.tick(elapsed.as_secs_f64(), now),
            Delta::Away(elapsed) => self.tick_away(elapsed.as_secs_f64(), now),
        }
    }

    fn handle_key(&mut self, key: KeyEvent, now: u64) {
        App::handle_key(self, key, now);
    }

    fn handle_mouse(&mut self, mouse: MouseEvent, width: u16, height: u16, now: u64) {
        App::handle_mouse(self, mouse, width, height, now);
    }

    fn draw(&mut self, canvas: &mut Canvas, graphics: &mut EngineGraphics) {
        ui::render_into(self, canvas, graphics);
    }

    fn should_quit(&self) -> bool {
        self.should_quit
    }

    fn poll_interval(&self) -> Duration {
        if matches!(self.mode, Mode::MiniGame | Mode::Battle | Mode::Studio) {
            Duration::from_millis(16)
        } else {
            Duration::from_millis(50)
        }
    }
}

fn name_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == ' ' || ch == '-' || ch == '_'
}

#[cfg(test)]
mod tests;
