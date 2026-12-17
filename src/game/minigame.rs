use crate::rng::Rng;

pub const DURATION: f64 = 18.0;
pub const COLUMNS: usize = 9;
pub const ROWS: f64 = 4.0;

const FALL_SPEED: f64 = 3.2;
const SPAWN_INTERVAL: f64 = 0.55;
const MAX_TICK: f64 = 0.25;
const BASKET_SPEED: f64 = 24.0;
const CATCH_RADIUS: f64 = 0.6;
const CATCH_FLASH_SECS: f64 = 0.45;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    Fruit,
    Star,
    Rock,
}

impl ItemKind {
    pub fn glyph(self) -> char {
        match self {
            Self::Fruit => 'o',
            Self::Star => '*',
            Self::Rock => '#',
        }
    }

    pub fn value(self) -> i32 {
        match self {
            Self::Fruit => 2,
            Self::Star => 4,
            Self::Rock => -3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Item {
    pub col: usize,
    pub y: f64,
    pub kind: ItemKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MiniSummary {
    pub score: i32,
    pub completed: bool,
}

#[derive(Debug, Clone)]
pub struct MiniGame {
    pub player: usize,
    pub visual_x: f64,
    pub items: Vec<Item>,
    pub score: i32,
    pub last_catch: Option<ItemKind>,
    pub catch_age: f64,
    elapsed: f64,
    spawn_timer: f64,
}

impl MiniGame {
    pub fn new() -> Self {
        let player = COLUMNS / 2;
        Self {
            player,
            visual_x: player as f64,
            items: Vec::new(),
            score: 0,
            last_catch: None,
            catch_age: 0.0,
            elapsed: 0.0,
            spawn_timer: 0.1,
        }
    }

    pub fn time_left(&self) -> f64 {
        (DURATION - self.elapsed).max(0.0)
    }

    /// Recording aid: start a capture with only `remaining` seconds left so a
    /// short GIF can show the finishing stretch of a full 18-second round.
    #[cfg(feature = "demo-recorder")]
    pub(crate) fn seek_to_remaining(&mut self, remaining: f64) {
        self.elapsed = (DURATION - remaining).clamp(0.0, DURATION);
        self.spawn_timer = 0.02;
    }

    pub fn move_left(&mut self) {
        self.player = self.player.saturating_sub(1);
    }

    pub fn move_right(&mut self) {
        self.player = (self.player + 1).min(COLUMNS - 1);
    }

    pub fn abort(&self) -> MiniSummary {
        MiniSummary {
            score: self.score,
            completed: false,
        }
    }

    pub fn tick(&mut self, dt: f64, rng: &mut Rng) -> Option<MiniSummary> {
        let dt = dt.clamp(0.0, MAX_TICK);
        self.elapsed += dt;
        self.slide_basket(dt);
        if self.last_catch.is_some() {
            self.catch_age += dt;
            if self.catch_age >= CATCH_FLASH_SECS {
                self.last_catch = None;
                self.catch_age = 0.0;
            }
        }
        self.spawn_timer -= dt;
        self.spawn_due_items(rng);
        self.fall(dt);

        if self.elapsed >= DURATION {
            self.elapsed = DURATION;
            return Some(MiniSummary {
                score: self.score,
                completed: true,
            });
        }
        None
    }

    fn spawn_due_items(&mut self, rng: &mut Rng) {
        while self.spawn_timer <= 0.0 {
            let item = Self::random_item(rng);
            self.items.push(item);
            self.spawn_timer += SPAWN_INTERVAL;
        }
    }

    fn random_item(rng: &mut Rng) -> Item {
        let roll = rng.range(100);
        let kind = if roll < 50 {
            ItemKind::Fruit
        } else if roll < 70 {
            ItemKind::Star
        } else {
            ItemKind::Rock
        };
        Item {
            col: rng.range(COLUMNS as u64) as usize,
            y: 0.0,
            kind,
        }
    }

    fn slide_basket(&mut self, dt: f64) {
        let target = self.player as f64;
        let max_step = BASKET_SPEED * dt;
        let delta = (target - self.visual_x).clamp(-max_step, max_step);
        self.visual_x += delta;
        if (target - self.visual_x).abs() < 0.001 {
            self.visual_x = target;
        }
    }

    fn fall(&mut self, dt: f64) {
        let mut still_falling = Vec::with_capacity(self.items.len());
        for mut item in self.items.drain(..) {
            item.y += FALL_SPEED * dt;
            if item.y < ROWS {
                still_falling.push(item);
            } else if (item.col as f64 - self.visual_x).abs() <= CATCH_RADIUS {
                self.score = (self.score + item.kind.value()).max(0);
                self.last_catch = Some(item.kind);
                self.catch_age = 0.0;
            }
        }
        self.items = still_falling;
    }
}

impl Default for MiniGame {
    fn default() -> Self {
        Self::new()
    }
}
