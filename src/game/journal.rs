//! Persistent progression that lives across pets and generations.
//!
//! The Journal is pure game state: no terminal, clock, or filesystem access.
//! `App` feeds it successful actions, game summaries, and pet events, then
//! calls [`Journal::refresh`] to collect newly earned badges, wishes, and
//! Hearth levels.

use super::minigame::{MiniSummary, rating_for};
use super::{Action, DeathCause, Event, Game, Species, Stage};

pub const WISH_SLOTS: usize = 3;
pub const KEEPSAKE_LIMIT: usize = 12;
pub const GUIDE_LOOKS: usize = 18;
pub const MAX_XP: u64 = 1_000_000_000;

pub const GUIDE_SPECIES: [Species; 3] = [Species::Dewdrop, Species::Spark, Species::Pebble];
pub const PALETTE_NAMES: [&str; 6] = ["Classic", "Peach", "Mint", "Lilac", "Sky", "Rose"];

const LEVEL_XP_STEP: u64 = 40;
const CARE_XP: u64 = 2;
const PLAY_XP: u64 = 10;
const RATING_XP: u64 = 2;
const NEW_BEST_XP: u64 = 5;
const ABORT_XP: u64 = 2;
const HATCH_XP: u64 = 5;
const EVOLVE_XP: u64 = 10;
const RECOVERY_XP: u64 = 3;
const KEEPSAKE_XP: u64 = 3;
const NEW_LOOK_XP: u64 = 25;
const NEW_SPECIES_XP: u64 = 10;
const BADGE_XP_BASE: u64 = 15;
const BADGE_XP_PER_TIER: u64 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeCategory {
    Care,
    Play,
    Growth,
    Legacy,
}

impl BadgeCategory {
    pub fn label(self) -> &'static str {
        match self {
            Self::Care => "CARE",
            Self::Play => "PLAY",
            Self::Growth => "GROWTH",
            Self::Legacy => "LEGACY",
        }
    }

    pub fn color(self) -> u32 {
        match self {
            Self::Care => 0xFFB7D5,
            Self::Play => 0xFFD86B,
            Self::Growth => 0x9BE8B8,
            Self::Legacy => 0xB8A7FF,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metric {
    Meals,
    Treats,
    Cleans,
    Training,
    Pats,
    Recoveries,
    GamesFinished,
    FruitCaught,
    StarsCaught,
    GoldenCaught,
    BestCombo,
    BestScore,
    CleanGames,
    Hatches,
    PerfectAdults,
    SpeciesFound,
    LooksFound,
    Generations,
    EldersRaised,
    Keepsakes,
}

#[derive(Debug, Clone, Copy)]
pub struct BadgeDef {
    pub id: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub category: BadgeCategory,
    pub description: &'static str,
    pub flavor: &'static str,
    pub metric: Metric,
    pub targets: &'static [u32],
}

pub const BADGES: &[BadgeDef] = &[
    BadgeDef {
        id: "meals",
        name: "Good Appetite",
        icon: "▲",
        category: BadgeCategory::Care,
        description: "Share a meal with your companion.",
        flavor: "A full tummy makes a happy meadow.",
        metric: Metric::Meals,
        targets: &[1, 25, 100],
    },
    BadgeDef {
        id: "treats",
        name: "Sweet Tooth",
        icon: "★",
        category: BadgeCategory::Care,
        description: "Hand out well-earned treats.",
        flavor: "A tiny sweetness for a good day.",
        metric: Metric::Treats,
        targets: &[1, 15, 50],
    },
    BadgeDef {
        id: "cleans",
        name: "Bubble Buddy",
        icon: "✿",
        category: BadgeCategory::Care,
        description: "Keep your companion fresh and clean.",
        flavor: "Suds, sparkles, and a soft towel.",
        metric: Metric::Cleans,
        targets: &[1, 25, 100],
    },
    BadgeDef {
        id: "training",
        name: "Bright Spark",
        icon: "↑",
        category: BadgeCategory::Care,
        description: "Practice focus together.",
        flavor: "Small steps become steady stars.",
        metric: Metric::Training,
        targets: &[1, 20, 60],
    },
    BadgeDef {
        id: "pats",
        name: "Gentle Hands",
        icon: "♥",
        category: BadgeCategory::Care,
        description: "Offer a little pat and kindness.",
        flavor: "No rush. Just a quiet moment.",
        metric: Metric::Pats,
        targets: &[1, 30, 150],
    },
    BadgeDef {
        id: "recoveries",
        name: "Back on Your Feet",
        icon: "+",
        category: BadgeCategory::Care,
        description: "Nurse your companion back to health.",
        flavor: "Every recovery is a fresh start.",
        metric: Metric::Recoveries,
        targets: &[1, 5, 15],
    },
    BadgeDef {
        id: "stars",
        name: "Star Collector",
        icon: "✦",
        category: BadgeCategory::Play,
        description: "Catch stars in Catch the Stars.",
        flavor: "A pocketful of starlight.",
        metric: Metric::StarsCaught,
        targets: &[1, 25, 100],
    },
    BadgeDef {
        id: "fruit",
        name: "Fruit Friend",
        icon: "●",
        category: BadgeCategory::Play,
        description: "Catch falling fruit.",
        flavor: "Sweet, bright, and worth the reach.",
        metric: Metric::FruitCaught,
        targets: &[1, 40, 150],
    },
    BadgeDef {
        id: "combo",
        name: "Combo Crescendo",
        icon: "♪",
        category: BadgeCategory::Play,
        description: "Build a catch combo without touching a rock.",
        flavor: "Keep the rhythm and let it sing.",
        metric: Metric::BestCombo,
        targets: &[3, 10, 20],
    },
    BadgeDef {
        id: "score",
        name: "High Scorer",
        icon: "◆",
        category: BadgeCategory::Play,
        description: "Set a personal best in a game.",
        flavor: "The meadow remembers your best round.",
        metric: Metric::BestScore,
        targets: &[18, 45, 80],
    },
    BadgeDef {
        id: "clean_games",
        name: "Clean Sweep",
        icon: "◇",
        category: BadgeCategory::Play,
        description: "Finish a game without catching a rock.",
        flavor: "Not a single pebble in the basket.",
        metric: Metric::CleanGames,
        targets: &[1, 5, 15],
    },
    BadgeDef {
        id: "games",
        name: "Game Day",
        icon: "☀",
        category: BadgeCategory::Play,
        description: "Finish games of Catch the Stars.",
        flavor: "A round of play is good for the soul.",
        metric: Metric::GamesFinished,
        targets: &[1, 10, 40],
    },
    BadgeDef {
        id: "golden",
        name: "Lucky Star",
        icon: "✧",
        category: BadgeCategory::Play,
        description: "Catch a rare Golden Star.",
        flavor: "Some stars only appear when you look up.",
        metric: Metric::GoldenCaught,
        targets: &[1, 5, 20],
    },
    BadgeDef {
        id: "hatches",
        name: "First Hatch",
        icon: "○",
        category: BadgeCategory::Growth,
        description: "Welcome new companions into the world.",
        flavor: "Every story begins with a little crack.",
        metric: Metric::Hatches,
        targets: &[1, 3, 10],
    },
    BadgeDef {
        id: "perfect_adults",
        name: "Perfect Childhood",
        icon: "❀",
        category: BadgeCategory::Growth,
        description: "Reach Adult without a single care mistake.",
        flavor: "Steady care, grown into something lovely.",
        metric: Metric::PerfectAdults,
        targets: &[1, 3, 8],
    },
    BadgeDef {
        id: "species",
        name: "Three of a Kind",
        icon: "◈",
        category: BadgeCategory::Growth,
        description: "Meet all three adult forms.",
        flavor: "Spark, Dewdrop, and Pebble — all family.",
        metric: Metric::SpeciesFound,
        targets: &[1, 2, 3],
    },
    BadgeDef {
        id: "looks",
        name: "Look Collector",
        icon: "❖",
        category: BadgeCategory::Growth,
        description: "Discover species and tint combinations in the Field Guide.",
        flavor: "Every companion wears the meadow a little differently.",
        metric: Metric::LooksFound,
        targets: &[1, 6, 12],
    },
    BadgeDef {
        id: "generations",
        name: "Family Tree",
        icon: "∞",
        category: BadgeCategory::Growth,
        description: "Begin a new generation.",
        flavor: "The hearth keeps growing.",
        metric: Metric::Generations,
        targets: &[2, 5, 10],
    },
    BadgeDef {
        id: "elders",
        name: "Golden Years",
        icon: "☾",
        category: BadgeCategory::Legacy,
        description: "Raise companions all the way to Elder.",
        flavor: "Slow days, soft light, a life well lived.",
        metric: Metric::EldersRaised,
        targets: &[1, 3, 8],
    },
    BadgeDef {
        id: "keepsakes",
        name: "Keeper of Days",
        icon: "♡",
        category: BadgeCategory::Legacy,
        description: "Remember companions in the Keepsake Album.",
        flavor: "A little light stays in your pocket.",
        metric: Metric::Keepsakes,
        targets: &[1, 5, 12],
    },
];

pub fn find_badge(id: &str) -> Option<&'static BadgeDef> {
    BADGES.iter().find(|def| def.id == id)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    pub badge: &'static str,
    pub tier: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BadgeProgress {
    pub earned: u8,
    pub total: u8,
    pub value: u32,
    pub target: u32,
    pub complete: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WishKind {
    CatchStars,
    ShareMeals,
    FinishGame,
    CleanGame,
    CatchFruit,
    Practice,
    GentlePats,
    FreshStart,
    TreatTime,
    LuckyStar,
    WelcomeHome,
}

impl WishKind {
    pub const ALL: [Self; 11] = [
        Self::CatchStars,
        Self::ShareMeals,
        Self::FinishGame,
        Self::CleanGame,
        Self::CatchFruit,
        Self::Practice,
        Self::GentlePats,
        Self::FreshStart,
        Self::TreatTime,
        Self::LuckyStar,
        Self::WelcomeHome,
    ];

    pub fn token(self) -> &'static str {
        match self {
            Self::CatchStars => "catch_stars",
            Self::ShareMeals => "share_meals",
            Self::FinishGame => "finish_game",
            Self::CleanGame => "clean_game",
            Self::CatchFruit => "catch_fruit",
            Self::Practice => "practice",
            Self::GentlePats => "gentle_pats",
            Self::FreshStart => "fresh_start",
            Self::TreatTime => "treat_time",
            Self::LuckyStar => "lucky_star",
            Self::WelcomeHome => "welcome_home",
        }
    }

    pub fn from_token(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.token() == text)
    }

    pub fn def(self) -> &'static WishDef {
        WISHES
            .iter()
            .find(|wish| wish.kind == self)
            .expect("every wish kind has a definition")
    }
}

#[derive(Debug, Clone, Copy)]
pub struct WishDef {
    pub kind: WishKind,
    pub title: &'static str,
    pub hint: &'static str,
    pub metric: Metric,
    pub amount: u32,
    pub xp: u64,
}

pub const WISHES: [WishDef; 11] = [
    WishDef {
        kind: WishKind::CatchStars,
        title: "Catch 5 stars",
        hint: "Play Catch the Stars and catch 5 stars.",
        metric: Metric::StarsCaught,
        amount: 5,
        xp: 20,
    },
    WishDef {
        kind: WishKind::ShareMeals,
        title: "Share 3 meals",
        hint: "Share 3 meals with your companion.",
        metric: Metric::Meals,
        amount: 3,
        xp: 15,
    },
    WishDef {
        kind: WishKind::FinishGame,
        title: "Finish a game",
        hint: "Complete one round of Catch the Stars.",
        metric: Metric::GamesFinished,
        amount: 1,
        xp: 15,
    },
    WishDef {
        kind: WishKind::CleanGame,
        title: "Finish without a rock",
        hint: "Finish a round without catching a single rock.",
        metric: Metric::CleanGames,
        amount: 1,
        xp: 25,
    },
    WishDef {
        kind: WishKind::CatchFruit,
        title: "Catch 8 fruit",
        hint: "Catch 8 pieces of fruit in Catch the Stars.",
        metric: Metric::FruitCaught,
        amount: 8,
        xp: 15,
    },
    WishDef {
        kind: WishKind::Practice,
        title: "Practice 2 times",
        hint: "Train with your companion twice.",
        metric: Metric::Training,
        amount: 2,
        xp: 20,
    },
    WishDef {
        kind: WishKind::GentlePats,
        title: "Share 4 gentle pats",
        hint: "Give your companion 4 gentle pats.",
        metric: Metric::Pats,
        amount: 4,
        xp: 15,
    },
    WishDef {
        kind: WishKind::FreshStart,
        title: "Clean up 2 times",
        hint: "Clean up after your companion twice.",
        metric: Metric::Cleans,
        amount: 2,
        xp: 15,
    },
    WishDef {
        kind: WishKind::TreatTime,
        title: "Give 2 treats",
        hint: "Hand out 2 treats.",
        metric: Metric::Treats,
        amount: 2,
        xp: 15,
    },
    WishDef {
        kind: WishKind::LuckyStar,
        title: "Catch a Golden Star",
        hint: "Catch a rare Golden Star in Catch the Stars.",
        metric: Metric::GoldenCaught,
        amount: 1,
        xp: 35,
    },
    WishDef {
        kind: WishKind::WelcomeHome,
        title: "Hatch a companion",
        hint: "Welcome a newly hatched companion.",
        metric: Metric::Hatches,
        amount: 1,
        xp: 20,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wish {
    pub kind: WishKind,
    pub baseline: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WishView {
    pub kind: WishKind,
    pub title: &'static str,
    pub progress: u32,
    pub amount: u32,
    pub xp: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keepsake {
    pub name: String,
    pub generation: u32,
    pub species: Species,
    pub stage: Stage,
    pub palette: u8,
    pub age_secs: u64,
    pub death: DeathCause,
}

impl Keepsake {
    pub fn palette_name(&self) -> &'static str {
        palette_name(self.palette)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hearth {
    pub level: u32,
    pub title: &'static str,
    pub xp_into: u64,
    pub xp_span: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JournalEvent {
    BadgeUnlocked { badge: &'static str, tier: u8 },
    WishCompleted { kind: WishKind, xp: u64 },
    LevelUp { level: u32 },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JournalStats {
    pub meals: u32,
    pub treats: u32,
    pub cleans: u32,
    pub training: u32,
    pub pats: u32,
    pub recoveries: u32,
    pub games_finished: u32,
    pub fruit_caught: u32,
    pub stars_caught: u32,
    pub golden_caught: u32,
    pub best_combo: u32,
    pub best_score: u32,
    pub clean_games: u32,
    pub hatches: u32,
    pub perfect_adults: u32,
    pub generations: u32,
    pub elders_raised: u32,
    pub species_seen: u8,
    pub looks_seen: u32,
    pub wishes_done: u32,
}

#[derive(Debug, Clone)]
pub struct Journal {
    pub stats: JournalStats,
    pub unlocked: Vec<Stamp>,
    pub keepsakes: Vec<Keepsake>,
    pub xp: u64,
    pub wishes: [Wish; WISH_SLOTS],
    pub wish_cursor: usize,
    pub(crate) last_level: u32,
}

impl Default for Journal {
    fn default() -> Self {
        Self::new()
    }
}

impl PartialEq for Journal {
    fn eq(&self, other: &Self) -> bool {
        self.stats == other.stats
            && self.unlocked == other.unlocked
            && self.keepsakes == other.keepsakes
            && self.xp == other.xp
            && self.wishes == other.wishes
            && self.wish_cursor == other.wish_cursor
    }
}

impl Eq for Journal {}

impl Journal {
    pub fn new() -> Self {
        Self {
            stats: JournalStats::default(),
            unlocked: Vec::new(),
            keepsakes: Vec::new(),
            xp: 0,
            wishes: [
                Wish {
                    kind: WishKind::CatchStars,
                    baseline: 0,
                },
                Wish {
                    kind: WishKind::ShareMeals,
                    baseline: 0,
                },
                Wish {
                    kind: WishKind::FinishGame,
                    baseline: 0,
                },
            ],
            wish_cursor: WISH_SLOTS,
            last_level: 1,
        }
    }

    /// Seed a journal for a pre-journal save without inventing a toast storm.
    pub fn adopted(game: &Game) -> Self {
        let mut journal = Self::new();
        journal.stats.generations = game.generation.max(1);
        if game.stage != Stage::Egg {
            journal.stats.hatches = 1;
        }
        if game.stage >= Stage::Adult {
            journal.discover(game.species, game.palette(), false);
            if game.stage == Stage::Elder {
                journal.stats.elders_raised = 1;
            }
            if game.care_mistakes == 0 {
                journal.stats.perfect_adults = 1;
            }
        }
        if !game.alive {
            journal.push_keepsake(game);
        }
        for index in 0..WISH_SLOTS {
            let metric = journal.wishes[index].kind.def().metric;
            journal.wishes[index].baseline = journal.metric(metric);
        }
        let _ = journal.refresh();
        journal
    }

    /// Prepare a loaded journal for use, dropping anything the catalog no longer knows.
    pub fn sanitize(&mut self) {
        self.xp = self.xp.min(MAX_XP);
        self.stats.species_seen &= 0b111;
        self.stats.looks_seen &= (1 << GUIDE_LOOKS) - 1;
        self.unlocked = self
            .unlocked
            .iter()
            .copied()
            .filter(|stamp| {
                find_badge(stamp.badge)
                    .is_some_and(|def| usize::from(stamp.tier) < def.targets.len())
            })
            .fold(Vec::new(), |mut kept, stamp| {
                if !kept.contains(&stamp) {
                    kept.push(stamp);
                }
                kept
            });
        self.keepsakes.truncate(KEEPSAKE_LIMIT);
        for keepsake in &mut self.keepsakes {
            keepsake.palette = keepsake.palette.min(5);
        }
        self.last_level = self.hearth().level;
    }

    pub fn record_care(&mut self, action: Action) {
        match action {
            Action::Meal => self.stats.meals = self.stats.meals.saturating_add(1),
            Action::Treat => self.stats.treats = self.stats.treats.saturating_add(1),
            Action::Clean => self.stats.cleans = self.stats.cleans.saturating_add(1),
            Action::Train => self.stats.training = self.stats.training.saturating_add(1),
            Action::Pet => self.stats.pats = self.stats.pats.saturating_add(1),
            Action::Medicine => {}
            Action::Sleep => return,
        }
        self.grant_xp(CARE_XP);
    }

    pub fn record_play(&mut self, summary: &MiniSummary) {
        self.stats.fruit_caught = self.stats.fruit_caught.saturating_add(summary.fruit);
        self.stats.stars_caught = self.stats.stars_caught.saturating_add(summary.stars);
        self.stats.golden_caught = self.stats.golden_caught.saturating_add(summary.golden);
        self.stats.best_combo = self.stats.best_combo.max(summary.best_combo);
        if !summary.completed {
            self.grant_xp(ABORT_XP);
            return;
        }
        self.stats.games_finished = self.stats.games_finished.saturating_add(1);
        if summary.rocks == 0 {
            self.stats.clean_games = self.stats.clean_games.saturating_add(1);
        }
        let score = u32::try_from(summary.score.max(0)).unwrap_or(u32::MAX);
        let new_best = score > self.stats.best_score;
        self.stats.best_score = self.stats.best_score.max(score);
        let mut xp = PLAY_XP + RATING_XP * u64::from(rating_for(summary.score));
        if new_best {
            xp += NEW_BEST_XP;
        }
        self.grant_xp(xp);
    }

    pub fn record_event(&mut self, event: &Event, game: &Game) {
        match event {
            Event::Hatched => {
                self.stats.hatches = self.stats.hatches.saturating_add(1);
                self.grant_xp(HATCH_XP);
            }
            Event::Recovered => {
                self.stats.recoveries = self.stats.recoveries.saturating_add(1);
                self.grant_xp(RECOVERY_XP);
            }
            Event::Evolved(Stage::Adult) => self.record_adult(game),
            Event::Evolved(Stage::Elder) => {
                self.stats.elders_raised = self.stats.elders_raised.saturating_add(1);
                self.discover(game.species, game.palette(), true);
                self.grant_xp(EVOLVE_XP);
            }
            Event::Died(_) => {
                self.push_keepsake(game);
                self.grant_xp(KEEPSAKE_XP);
            }
            _ => {}
        }
    }

    fn record_adult(&mut self, game: &Game) {
        if game.care_mistakes == 0 {
            self.stats.perfect_adults = self.stats.perfect_adults.saturating_add(1);
        }
        self.discover(game.species, game.palette(), true);
        self.grant_xp(EVOLVE_XP);
    }

    fn discover(&mut self, species: Species, palette: u8, grant_xp: bool) {
        let Some(index) = look_index(species, palette) else {
            return;
        };
        let Some(species_index) = GUIDE_SPECIES.iter().position(|&known| known == species) else {
            return;
        };
        let species_bit = 1u8 << species_index;
        let look_bit = 1u32 << index;
        if self.stats.looks_seen & look_bit != 0 {
            return;
        }
        let new_species = self.stats.species_seen & species_bit == 0;
        self.stats.looks_seen |= look_bit;
        self.stats.species_seen |= species_bit;
        if grant_xp {
            self.grant_xp(NEW_LOOK_XP);
            if new_species {
                self.grant_xp(NEW_SPECIES_XP);
            }
        }
    }

    fn push_keepsake(&mut self, game: &Game) {
        let Some(death) = game.death else {
            return;
        };
        let duplicate = self.keepsakes.first().is_some_and(|kept| {
            kept.name == game.name && kept.generation == game.generation && kept.death == death
        });
        if duplicate {
            return;
        }
        self.keepsakes.insert(
            0,
            Keepsake {
                name: game.name.clone(),
                generation: game.generation,
                species: game.species,
                stage: game.stage,
                palette: game.palette(),
                age_secs: game.age.max(0.0) as u64,
                death,
            },
        );
        self.keepsakes.truncate(KEEPSAKE_LIMIT);
    }

    pub fn reach_generation(&mut self, generation: u32) {
        self.stats.generations = self.stats.generations.max(generation);
    }

    /// Collect every badge, wish, and level earned since the last refresh.
    pub fn refresh(&mut self) -> Vec<JournalEvent> {
        let mut events = Vec::new();
        self.unlock_badges(&mut events);
        self.finish_wishes(&mut events);
        let level = self.hearth().level;
        if level > self.last_level {
            events.push(JournalEvent::LevelUp { level });
        }
        self.last_level = level;
        events
    }

    fn unlock_badges(&mut self, events: &mut Vec<JournalEvent>) {
        let mut newly = Vec::new();
        for def in BADGES {
            let value = self.metric(def.metric);
            let earned = usize::from(self.earned_tiers(def.id));
            for (tier, &target) in def.targets.iter().enumerate().skip(earned) {
                if value < target {
                    break;
                }
                newly.push((def, tier as u8));
            }
        }
        for (def, tier) in newly {
            self.unlocked.push(Stamp {
                badge: def.id,
                tier,
            });
            events.push(JournalEvent::BadgeUnlocked {
                badge: def.id,
                tier,
            });
            let xp = BADGE_XP_BASE + u64::from(tier) * BADGE_XP_PER_TIER;
            self.grant_xp(xp);
        }
    }

    fn finish_wishes(&mut self, events: &mut Vec<JournalEvent>) {
        for slot in 0..WISH_SLOTS {
            let wish = self.wishes[slot];
            let def = wish.kind.def();
            let progress = self.metric(def.metric).saturating_sub(wish.baseline);
            if progress < def.amount {
                continue;
            }
            events.push(JournalEvent::WishCompleted {
                kind: wish.kind,
                xp: def.xp,
            });
            self.stats.wishes_done = self.stats.wishes_done.saturating_add(1);
            self.grant_xp(def.xp);
            let kind = self.next_wish_kind(slot);
            self.wishes[slot] = Wish {
                kind,
                baseline: self.metric(kind.def().metric),
            };
        }
    }

    fn next_wish_kind(&mut self, replacing: usize) -> WishKind {
        let start = self.wish_cursor % WISHES.len();
        for offset in 0..WISHES.len() {
            let index = (start + offset) % WISHES.len();
            let kind = WISHES[index].kind;
            let active = self
                .wishes
                .iter()
                .enumerate()
                .any(|(slot, wish)| slot != replacing && wish.kind == kind);
            if !active {
                self.wish_cursor = (index + 1) % WISHES.len();
                return kind;
            }
        }
        WishKind::CatchStars
    }

    fn grant_xp(&mut self, amount: u64) {
        self.xp = self.xp.saturating_add(amount).min(MAX_XP);
    }

    pub fn metric(&self, metric: Metric) -> u32 {
        let stats = &self.stats;
        match metric {
            Metric::Meals => stats.meals,
            Metric::Treats => stats.treats,
            Metric::Cleans => stats.cleans,
            Metric::Training => stats.training,
            Metric::Pats => stats.pats,
            Metric::Recoveries => stats.recoveries,
            Metric::GamesFinished => stats.games_finished,
            Metric::FruitCaught => stats.fruit_caught,
            Metric::StarsCaught => stats.stars_caught,
            Metric::GoldenCaught => stats.golden_caught,
            Metric::BestCombo => stats.best_combo,
            Metric::BestScore => stats.best_score,
            Metric::CleanGames => stats.clean_games,
            Metric::Hatches => stats.hatches,
            Metric::PerfectAdults => stats.perfect_adults,
            Metric::SpeciesFound => stats.species_seen.count_ones(),
            Metric::LooksFound => stats.looks_seen.count_ones(),
            Metric::Generations => stats.generations,
            Metric::EldersRaised => stats.elders_raised,
            Metric::Keepsakes => self.keepsakes.len() as u32,
        }
    }

    pub fn earned_tiers(&self, badge_id: &str) -> u8 {
        self.unlocked
            .iter()
            .filter(|stamp| stamp.badge == badge_id)
            .count() as u8
    }

    pub fn has_stamp(&self, badge_id: &str, tier: u8) -> bool {
        self.unlocked
            .iter()
            .any(|stamp| stamp.badge == badge_id && stamp.tier == tier)
    }

    pub fn badge_progress(&self, def: &BadgeDef) -> BadgeProgress {
        let value = self.metric(def.metric);
        let earned = self.earned_tiers(def.id);
        let total = def.targets.len() as u8;
        let index = usize::from(earned).min(def.targets.len() - 1);
        let target = def.targets[index];
        BadgeProgress {
            earned,
            total,
            value,
            target,
            complete: earned >= total,
        }
    }

    pub fn unlocked_badges(&self) -> u32 {
        self.unlocked.len() as u32
    }

    pub fn total_badges() -> u32 {
        BADGES.iter().map(|def| def.targets.len() as u32).sum()
    }

    pub fn looks_found(&self) -> u32 {
        self.stats.looks_seen.count_ones()
    }

    pub fn has_look(&self, species: Species, palette: u8) -> bool {
        look_index(species, palette).is_some_and(|index| self.stats.looks_seen & (1 << index) != 0)
    }

    pub fn best_score(&self) -> u32 {
        self.stats.best_score
    }

    pub fn wish_views(&self) -> [WishView; WISH_SLOTS] {
        std::array::from_fn(|slot| {
            let wish = self.wishes[slot];
            let def = wish.kind.def();
            let progress = self
                .metric(def.metric)
                .saturating_sub(wish.baseline)
                .min(def.amount);
            WishView {
                kind: wish.kind,
                title: def.title,
                progress,
                amount: def.amount,
                xp: def.xp,
            }
        })
    }

    pub fn hearth(&self) -> Hearth {
        let level = level_for_xp(self.xp);
        let floor = xp_for_level(level);
        let next = xp_for_level(level + 1);
        Hearth {
            level,
            title: hearth_title(level),
            xp_into: self.xp.saturating_sub(floor),
            xp_span: next - floor,
        }
    }
}

pub fn palette_name(palette: u8) -> &'static str {
    PALETTE_NAMES
        .get(usize::from(palette))
        .copied()
        .unwrap_or("Classic")
}

pub fn look_index(species: Species, palette: u8) -> Option<usize> {
    let species_index = GUIDE_SPECIES.iter().position(|&known| known == species)?;
    let palette_index = usize::from(palette);
    (palette_index < PALETTE_NAMES.len())
        .then_some(species_index * PALETTE_NAMES.len() + palette_index)
}

pub fn look_slot(index: usize) -> Option<(Species, u8)> {
    if index >= GUIDE_LOOKS {
        return None;
    }
    let species = GUIDE_SPECIES[index / PALETTE_NAMES.len()];
    Some((species, (index % PALETTE_NAMES.len()) as u8))
}

fn xp_for_level(level: u32) -> u64 {
    let steps = u64::from(level.saturating_sub(1));
    LEVEL_XP_STEP * steps * steps
}

fn level_for_xp(xp: u64) -> u32 {
    let root = ((xp as f64 / LEVEL_XP_STEP as f64).sqrt().floor()) as u64;
    u32::try_from(root.saturating_add(1)).unwrap_or(u32::MAX)
}

fn hearth_title(level: u32) -> &'static str {
    match level {
        1..=2 => "New Friend",
        3..=4 => "Gentle Sitter",
        5..=7 => "Meadow Keeper",
        8..=11 => "Star Whisperer",
        _ => "Hearth Legend",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn summary(score: i32, completed: bool) -> MiniSummary {
        MiniSummary {
            score,
            completed,
            fruit: 0,
            stars: 0,
            golden: 0,
            rocks: 0,
            best_combo: 0,
        }
    }

    fn adult_game() -> Game {
        let mut game = Game::new("Mochi", 2, 9);
        game.stage = Stage::Adult;
        game.age = 20_000.0;
        game.species = Species::Spark;
        game
    }

    #[test]
    fn catalog_ids_are_unique_and_tiers_ascend() {
        let mut ids: Vec<&str> = BADGES.iter().map(|badge| badge.id).collect();
        let families = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), families);
        for badge in BADGES {
            assert_eq!(badge.targets.len(), 3);
            assert!(badge.targets.windows(2).all(|pair| pair[0] < pair[1]));
            assert_eq!(badge.icon.chars().count(), 1);
        }
        assert_eq!(Journal::total_badges(), 60);
    }

    #[test]
    fn care_actions_unlock_tiers_without_duplicates() {
        let mut journal = Journal::new();
        journal.record_care(Action::Meal);
        let events = journal.refresh();
        assert!(events.iter().any(|event| matches!(
            event,
            JournalEvent::BadgeUnlocked {
                badge: "meals",
                tier: 0
            }
        )));
        assert!(journal.has_stamp("meals", 0));
        assert_eq!(journal.earned_tiers("meals"), 1);

        let second = journal.refresh();
        assert!(second.is_empty(), "refresh must be idempotent");
        assert_eq!(journal.earned_tiers("meals"), 1);
    }

    #[test]
    fn refresh_reports_the_final_level_when_xp_crosses_a_threshold() {
        let mut journal = Journal::new();
        journal.xp = 39;
        journal.record_care(Action::Meal);
        let events = journal.refresh();
        assert!(
            events
                .iter()
                .any(|event| matches!(event, JournalEvent::LevelUp { level: 2 }))
        );
        assert_eq!(journal.hearth().level, 2);
        assert!(journal.refresh().is_empty());
    }

    #[test]
    fn play_summary_tracks_catches_best_score_and_clean_games() {
        let mut journal = Journal::new();
        let mut run = summary(30, true);
        run.fruit = 4;
        run.stars = 3;
        run.golden = 1;
        run.best_combo = 6;
        journal.record_play(&run);
        journal.refresh();

        assert_eq!(journal.stats.fruit_caught, 4);
        assert_eq!(journal.stats.stars_caught, 3);
        assert_eq!(journal.stats.golden_caught, 1);
        assert_eq!(journal.stats.best_combo, 6);
        assert_eq!(journal.stats.best_score, 30);
        assert_eq!(journal.stats.clean_games, 1);
        assert!(journal.has_stamp("score", 0));
        assert!(journal.has_stamp("combo", 0));
        assert!(journal.has_stamp("clean_games", 0));
    }

    #[test]
    fn aborted_games_count_catches_but_not_finishes_or_best_score() {
        let mut journal = Journal::new();
        let mut run = summary(40, false);
        run.fruit = 2;
        journal.record_play(&run);
        journal.refresh();

        assert_eq!(journal.stats.fruit_caught, 2);
        assert_eq!(journal.stats.games_finished, 0);
        assert_eq!(journal.stats.best_score, 0);
        assert!(!journal.has_stamp("score", 0));
    }

    #[test]
    fn wishes_complete_replace_themselves_and_never_repeat_active_kinds() {
        let mut journal = Journal::new();
        let mut run = summary(20, true);
        run.stars = 5;
        journal.record_play(&run);
        let events = journal.refresh();

        assert!(events.iter().any(|event| matches!(
            event,
            JournalEvent::WishCompleted {
                kind: WishKind::CatchStars,
                ..
            }
        )));
        assert!(events.iter().any(|event| matches!(
            event,
            JournalEvent::WishCompleted {
                kind: WishKind::FinishGame,
                ..
            }
        )));
        assert_eq!(journal.stats.wishes_done, 2);
        let active: Vec<WishKind> = journal.wishes.iter().map(|wish| wish.kind).collect();
        let mut unique = active.clone();
        unique.sort_by_key(|kind| kind.token());
        unique.dedup();
        assert_eq!(unique.len(), active.len());
        assert!(!active.contains(&WishKind::CatchStars));
        assert!(!active.contains(&WishKind::FinishGame));

        let views = journal.wish_views();
        assert!(views.iter().all(|view| view.progress < view.amount));
    }

    #[test]
    fn wishes_measure_progress_from_their_baseline() {
        let mut journal = Journal::new();
        journal.wishes[0] = Wish {
            kind: WishKind::ShareMeals,
            baseline: 4,
        };
        journal.wishes[1].kind = WishKind::GentlePats;
        journal.wishes[2].kind = WishKind::FreshStart;
        journal.stats.meals = 6;
        journal.refresh();
        assert_eq!(journal.wish_views()[0].progress, 2);
        assert_eq!(journal.wish_views()[0].amount, 3);
    }

    #[test]
    fn adult_discovery_records_species_look_and_perfect_childhood() {
        let mut journal = Journal::new();
        let game = adult_game();
        journal.record_event(&Event::Evolved(Stage::Adult), &game);
        journal.refresh();

        assert!(journal.has_look(Species::Spark, game.palette()));
        assert_eq!(journal.looks_found(), 1);
        assert_eq!(journal.stats.species_seen.count_ones(), 1);
        assert_eq!(journal.stats.perfect_adults, 1);
        assert!(journal.has_stamp("looks", 0));
        assert!(journal.has_stamp("perfect_adults", 0));

        journal.record_event(&Event::Evolved(Stage::Elder), &game);
        journal.refresh();
        assert_eq!(journal.stats.elders_raised, 1);
        assert!(journal.has_stamp("elders", 0));
    }

    #[test]
    fn keepsakes_are_unique_newest_first_and_bounded() {
        let mut journal = Journal::new();
        for generation in 1..=15 {
            let mut game = adult_game();
            game.name = format!("Pal{generation}");
            game.generation = generation;
            game.alive = false;
            game.death = Some(DeathCause::OldAge);
            journal.record_event(&Event::Died(DeathCause::OldAge), &game);
            journal.record_event(&Event::Died(DeathCause::OldAge), &game);
        }
        journal.refresh();
        assert_eq!(journal.keepsakes.len(), KEEPSAKE_LIMIT);
        assert_eq!(journal.keepsakes[0].name, "Pal15");
        assert_eq!(journal.keepsakes[11].name, "Pal4");
        assert!(journal.has_stamp("keepsakes", 0));
        assert!(journal.has_stamp("keepsakes", 2));
    }

    #[test]
    fn legacy_adoption_seeds_collections_without_announcements() {
        let mut game = adult_game();
        game.stage = Stage::Elder;
        game.care_mistakes = 0;
        let journal = Journal::adopted(&game);

        assert_eq!(journal.stats.generations, 2);
        assert_eq!(journal.stats.hatches, 1);
        assert_eq!(journal.stats.elders_raised, 1);
        assert!(journal.has_look(Species::Spark, game.palette()));
        assert!(journal.has_stamp("hatches", 0));
        assert!(journal.has_stamp("elders", 0));
        assert_eq!(journal.wish_views()[0].progress, 0);
        assert!(journal.xp > 0, "seeded tiers grant their Hearth XP");
    }

    #[test]
    fn generation_progress_only_moves_forward() {
        let mut journal = Journal::new();
        journal.reach_generation(4);
        journal.reach_generation(2);
        assert_eq!(journal.stats.generations, 4);
        journal.refresh();
        assert!(journal.has_stamp("generations", 0));
    }

    #[test]
    fn hearth_thresholds_and_titles_match_formula() {
        assert_eq!(level_for_xp(0), 1);
        assert_eq!(level_for_xp(39), 1);
        assert_eq!(level_for_xp(40), 2);
        assert_eq!(level_for_xp(159), 2);
        assert_eq!(level_for_xp(160), 3);
        let mut journal = Journal::new();
        journal.xp = 160;
        let hearth = journal.hearth();
        assert_eq!(hearth.level, 3);
        assert_eq!(hearth.title, "Gentle Sitter");
        assert_eq!(hearth.xp_into, 0);
        assert_eq!(hearth.xp_span, 200);
    }

    #[test]
    fn guide_slots_round_trip_all_eighteen_looks() {
        for index in 0..GUIDE_LOOKS {
            let (species, palette) = look_slot(index).expect("slot");
            assert_eq!(look_index(species, palette), Some(index));
        }
        assert!(look_slot(GUIDE_LOOKS).is_none());
        assert!(look_index(Species::None, 0).is_none());
        assert!(look_index(Species::Spark, 6).is_none());
    }
}
