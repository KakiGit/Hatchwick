use std::collections::VecDeque;
use std::path::Path;

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::game::{Action, Event, Game, MiniGame, MiniSummary, format_span};
use crate::store::{LoadOutcome, Saved, Store};

pub(crate) const LOG_LIMIT: usize = 3;
const AUTOSAVE_SECS: f64 = 30.0;
const MESSAGE_FRESH_SECS: f64 = 3.5;
const MAX_NAME_LEN: usize = 12;
const DEFAULT_NAME: &str = "Mochi";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    NameEntry,
    Active,
    Help,
    ConfirmQuit,
    MiniGame,
    Recover,
    Dead,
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
        let Some(mini) = self.mini.as_mut() else {
            self.mode = Mode::Active;
            return;
        };
        let outcome = mini.tick(dt, &mut self.game.rng);
        if let Some(summary) = outcome {
            self.finish_mini(summary, now);
        }
    }

    fn finish_mini(&mut self, summary: MiniSummary, now: u64) {
        self.mini = None;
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

        match self.mode {
            Mode::NameEntry => self.key_name(key, now),
            Mode::Active => self.key_active(key, now),
            Mode::Help => self.key_help(key),
            Mode::ConfirmQuit => self.key_confirm(key, now),
            Mode::MiniGame => self.key_mini(key, now),
            Mode::Recover => self.key_recover(key, now),
            Mode::Dead => self.key_dead(key),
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
            'h' | '?' => self.mode = Mode::Help,
            's' => self.manual_save(now),
            'q' => self.open_confirm(),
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

    fn key_mini(&mut self, key: KeyEvent, now: u64) {
        match key.code {
            KeyCode::Left | KeyCode::Char('a' | 'A') => {
                if let Some(mini) = self.mini.as_mut() {
                    mini.move_left();
                }
            }
            KeyCode::Right | KeyCode::Char('d' | 'D') => {
                if let Some(mini) = self.mini.as_mut() {
                    mini.move_right();
                }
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
        self.mode = Mode::Active;
        self.autosave = 0.0;
        self.effect = None;
        self.night = 0.0;
        self.anim_time = 0.0;
        self.recovery_backup = None;
        self.recovery_message.clear();
        self.messages.clear();
        self.log(format!(
            "A new egg appeared! Keep {name} warm for a minute."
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

fn name_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == ' ' || ch == '-' || ch == '_'
}

#[cfg(test)]
mod tests;
