//! Procedurally generated gear, decor, depot layout, and hatch characters.
//!
//! Every item's appearance, name, stats, weapon speed, and adjacency synergy are
//! derived deterministically from its seed, so saves only need a tiny encoding.

use std::fmt::Write as _;

use crate::rng::Rng;

pub const DEPOT_COLS: usize = 4;
pub const DEPOT_ROWS: usize = 3;
pub const DEPOT_SLOTS: usize = DEPOT_COLS * DEPOT_ROWS;
pub const ITEM_PALETTE_LEN: usize = 16;
pub const WEAPON_SHAPES: u8 = 8;
pub const DECOR_SHAPES: u8 = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemKind {
    Weapon,
    Decor,
}

impl ItemKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Weapon => "Weapon",
            Self::Decor => "Decor",
        }
    }

    pub fn token(self) -> &'static str {
        match self {
            Self::Weapon => "weapon",
            Self::Decor => "decor",
        }
    }

    pub fn from_token(text: &str) -> Option<Self> {
        match text {
            "weapon" => Some(Self::Weapon),
            "decor" => Some(Self::Decor),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rarity {
    Common,
    Rare,
    Epic,
    Legendary,
}

impl Rarity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Common => "Common",
            Self::Rare => "Rare",
            Self::Epic => "Epic",
            Self::Legendary => "Legendary",
        }
    }

    pub fn token(self) -> &'static str {
        match self {
            Self::Common => "common",
            Self::Rare => "rare",
            Self::Epic => "epic",
            Self::Legendary => "legendary",
        }
    }

    pub fn from_token(text: &str) -> Option<Self> {
        match text {
            "common" => Some(Self::Common),
            "rare" => Some(Self::Rare),
            "epic" => Some(Self::Epic),
            "legendary" => Some(Self::Legendary),
            _ => None,
        }
    }

    pub fn index(self) -> usize {
        match self {
            Self::Common => 0,
            Self::Rare => 1,
            Self::Epic => 2,
            Self::Legendary => 3,
        }
    }

    pub fn multiplier(self) -> i32 {
        match self {
            Self::Common => 10,
            Self::Rare => 15,
            Self::Epic => 21,
            Self::Legendary => 30,
        }
    }
}

pub fn roll_rarity(rng: &mut Rng, bonus: u32) -> Rarity {
    let roll = rng.range(100) as u32 + bonus.min(25);
    if roll >= 96 {
        Rarity::Legendary
    } else if roll >= 82 {
        Rarity::Epic
    } else if roll >= 55 {
        Rarity::Rare
    } else {
        Rarity::Common
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Stats {
    pub attack: i32,
    pub defense: i32,
    pub health: i32,
    pub speed: i32,
    pub crit: i32,
    pub haste: i32,
}

impl Stats {
    pub fn add(&mut self, other: Stats) {
        self.attack += other.attack;
        self.defense += other.defense;
        self.health += other.health;
        self.speed += other.speed;
        self.crit += other.crit;
        self.haste += other.haste;
    }

    pub fn plus(mut self, other: Stats) -> Stats {
        self.add(other);
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatKind {
    Attack,
    Defense,
    Health,
    Speed,
    Crit,
    Haste,
}

impl StatKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Attack => "ATK",
            Self::Defense => "DEF",
            Self::Health => "HP",
            Self::Speed => "SPD",
            Self::Crit => "CRIT",
            Self::Haste => "HASTE",
        }
    }

    pub fn apply(self, stats: &mut Stats, amount: i32) {
        match self {
            Self::Attack => stats.attack += amount,
            Self::Defense => stats.defense += amount,
            Self::Health => stats.health += amount,
            Self::Speed => stats.speed += amount,
            Self::Crit => stats.crit += amount,
            Self::Haste => stats.haste += amount,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SynergyTarget {
    All,
    Weapons,
    Decors,
}

impl SynergyTarget {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "adjacent",
            Self::Weapons => "adjacent weapons",
            Self::Decors => "adjacent decor",
        }
    }

    pub fn matches(self, kind: ItemKind) -> bool {
        match self {
            Self::All => true,
            Self::Weapons => kind == ItemKind::Weapon,
            Self::Decors => kind == ItemKind::Decor,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Synergy {
    pub stat: StatKind,
    pub amount: i32,
    pub target: SynergyTarget,
}

impl Synergy {
    pub fn describe(self) -> String {
        format!(
            "+{} {} to {}",
            self.amount,
            self.stat.label(),
            self.target.label()
        )
    }

    pub fn short_describe(self) -> String {
        let target = match self.target {
            SynergyTarget::All => "all",
            SynergyTarget::Weapons => "weapons",
            SynergyTarget::Decors => "decor",
        };
        format!("+{} {} {}", self.amount, self.stat.label(), target)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Appearance {
    pub shape: u8,
    pub pattern: u8,
    pub primary: u8,
    pub secondary: u8,
    pub accent: u8,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub seed: u64,
    pub kind: ItemKind,
    pub rarity: Rarity,
    pub name: String,
    pub appearance: Appearance,
    pub stats: Stats,
    /// Base seconds between attacks for weapons (0.0 for decor).
    pub rate: f64,
    pub synergy: Synergy,
}

impl Item {
    pub fn random(rng: &mut Rng, kind: ItemKind, rarity: Rarity) -> Self {
        let seed = rng.next_u64();
        Self::from_parts(seed, kind, rarity)
    }

    pub fn from_parts(seed: u64, kind: ItemKind, rarity: Rarity) -> Self {
        let mut rng = Rng::from_seed(seed ^ 0x9E37_79B9_7F4A_7C15);
        let shape_count = match kind {
            ItemKind::Weapon => WEAPON_SHAPES,
            ItemKind::Decor => DECOR_SHAPES,
        };
        let primary = rng.range(ITEM_PALETTE_LEN as u64) as u8;
        let mut secondary = rng.range(ITEM_PALETTE_LEN as u64) as u8;
        if secondary == primary {
            secondary = (secondary + 1) % ITEM_PALETTE_LEN as u8;
        }
        let mut accent = rng.range(ITEM_PALETTE_LEN as u64) as u8;
        if accent == primary {
            accent = (accent + 2) % ITEM_PALETTE_LEN as u8;
        }
        let appearance = Appearance {
            shape: rng.range(u64::from(shape_count)) as u8,
            pattern: rng.range(8) as u8,
            primary,
            secondary,
            accent,
        };
        let name = generate_name(&mut rng, kind, rarity);
        let stats = generate_stats(&mut rng, kind, rarity);
        let rate = match kind {
            ItemKind::Weapon => {
                let base = 0.92 - rarity.index() as f64 * 0.07 - fraction(rng.next_u64()) * 0.22;
                base.clamp(0.34, 1.15)
            }
            ItemKind::Decor => 0.0,
        };
        let synergy = generate_synergy(&mut rng, kind, rarity);
        Self {
            seed,
            kind,
            rarity,
            name,
            appearance,
            stats,
            rate,
            synergy,
        }
    }

    pub fn display_stats(&self) -> String {
        let mut parts = Vec::new();
        for (value, label) in [
            (self.stats.attack, "ATK"),
            (self.stats.defense, "DEF"),
            (self.stats.health, "HP"),
            (self.stats.speed, "SPD"),
            (self.stats.crit, "CRIT"),
            (self.stats.haste, "HASTE"),
        ] {
            if value != 0 {
                parts.push(format!("{label} {value:+}"));
            }
        }
        if self.kind == ItemKind::Weapon {
            parts.push(format!("{:.2}s", self.rate));
        }
        if parts.is_empty() {
            "no stats".to_string()
        } else {
            parts.join("  ")
        }
    }
}

fn fraction(value: u64) -> f64 {
    (value >> 11) as f64 / ((1_u64 << 53) as f64)
}

fn generate_name(rng: &mut Rng, kind: ItemKind, rarity: Rarity) -> String {
    const WEAPON_NOUNS: [&str; 8] = [
        "Blade", "Bow", "Wand", "Axe", "Spear", "Staff", "Dagger", "Mallet",
    ];
    const DECOR_NOUNS: [&str; 8] = [
        "Lamp", "Rug", "Chime", "Banner", "Plant", "Jar", "Mobile", "Cushion",
    ];
    const WEAPON_PREFIXES: [[&str; 4]; 4] = [
        ["Mossy", "Breezy", "Pebble", "Dewy"],
        ["Ember", "Frost", "Lunar", "Thorned"],
        ["Gilded", "Runic", "Dreaming", "Starlit"],
        ["Mythic", "Radiant", "Eternal", "Fabled"],
    ];
    const DECOR_PREFIXES: [[&str; 4]; 4] = [
        ["Cozy", "Tiny", "Rosy", "Patchwork"],
        ["Starry", "Quiet", "Mossy", "Pocket"],
        ["Enchanted", "Velvet", "Sunlit", "Gilded"],
        ["Dreaming", "Ancient", "Radiant", "Legendary"],
    ];
    let noun_list = match kind {
        ItemKind::Weapon => &WEAPON_NOUNS,
        ItemKind::Decor => &DECOR_NOUNS,
    };
    let prefixes = match kind {
        ItemKind::Weapon => &WEAPON_PREFIXES[rarity.index()],
        ItemKind::Decor => &DECOR_PREFIXES[rarity.index()],
    };
    let prefix = prefixes[rng.range(prefixes.len() as u64) as usize];
    let noun = noun_list[rng.range(noun_list.len() as u64) as usize];
    format!("{prefix} {noun}")
}

fn generate_stats(rng: &mut Rng, kind: ItemKind, rarity: Rarity) -> Stats {
    let r = rarity.index() as i32;
    let roll = |rng: &mut Rng, low: u64, high: u64| -> i32 {
        low as i32 + rng.range(high - low + 1) as i32
    };
    match kind {
        ItemKind::Weapon => {
            let bonus = rng.range(2) as i32;
            Stats {
                attack: roll(rng, 2, 4) + r + bonus,
                defense: if r >= 1 { roll(rng, 0, r as u64) } else { 0 },
                health: if r >= 2 { roll(rng, 2, 4) } else { 0 },
                speed: roll(rng, 0, 2 + r as u64),
                crit: roll(rng, 0, 6 + r as u64 * 2),
                haste: roll(rng, 0, 8 + r as u64 * 2),
            }
        }
        ItemKind::Decor => Stats {
            attack: if r >= 2 {
                roll(rng, 0, 1 + r as u64)
            } else {
                0
            },
            defense: roll(rng, 1, 2 + r as u64),
            health: roll(rng, 2, 5 + r as u64 * 2),
            speed: roll(rng, 1, 4 + r as u64 * 2),
            crit: roll(rng, 0, 4 + r as u64 * 2),
            haste: roll(rng, 0, 5 + r as u64 * 2),
        },
    }
}

fn generate_synergy(rng: &mut Rng, kind: ItemKind, rarity: Rarity) -> Synergy {
    let r = rarity.index() as i32;
    let roll = rng.range(100);
    let stat = match (kind, roll) {
        (ItemKind::Weapon, 0..=34) => StatKind::Attack,
        (ItemKind::Weapon, 35..=59) => StatKind::Crit,
        (ItemKind::Weapon, 60..=79) => StatKind::Haste,
        (ItemKind::Weapon, _) => StatKind::Speed,
        (ItemKind::Decor, 0..=29) => StatKind::Defense,
        (ItemKind::Decor, 30..=54) => StatKind::Health,
        (ItemKind::Decor, 55..=74) => StatKind::Speed,
        (ItemKind::Decor, 75..=89) => StatKind::Crit,
        (ItemKind::Decor, _) => StatKind::Attack,
    };
    let target_roll = rng.range(100);
    let target = match (kind, target_roll) {
        (ItemKind::Weapon, 0..=44) => SynergyTarget::Weapons,
        (ItemKind::Weapon, 45..=74) => SynergyTarget::Decors,
        (ItemKind::Weapon, _) => SynergyTarget::All,
        (ItemKind::Decor, 0..=49) => SynergyTarget::Weapons,
        (ItemKind::Decor, 50..=79) => SynergyTarget::Decors,
        (ItemKind::Decor, _) => SynergyTarget::All,
    };
    let amount = match stat {
        StatKind::Health => 2 + r * 2 + rng.range(2) as i32,
        StatKind::Attack => 1 + r + rng.range(2) as i32,
        _ => 1 + r + rng.range(2) as i32,
    };
    Synergy {
        stat,
        amount,
        target,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct EffectiveItem {
    pub slot: usize,
    pub item: Item,
    pub base: Stats,
    pub bonus: Stats,
    pub effective: Stats,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Depot {
    pub slots: [Option<Item>; DEPOT_SLOTS],
}

impl Default for Depot {
    fn default() -> Self {
        Self::empty()
    }
}

impl Depot {
    pub fn empty() -> Self {
        Self {
            slots: std::array::from_fn(|_| None),
        }
    }

    /// A fresh companion starts with one weapon and one decor placed next to
    /// each other, so the depot already hints at adjacency bonuses.
    pub fn starter(seed: u64) -> Self {
        let mut rng = Rng::from_seed(seed ^ 0xBADC_0FFE_E123_4567);
        let weapon = Item::random(&mut rng, ItemKind::Weapon, Rarity::Common);
        let decor = Item::random(&mut rng, ItemKind::Decor, Rarity::Common);
        let mut depot = Self::empty();
        depot.slots[5] = Some(weapon);
        depot.slots[6] = Some(decor);
        depot
    }

    pub fn get(&self, slot: usize) -> Option<&Item> {
        self.slots.get(slot).and_then(Option::as_ref)
    }

    pub fn items(&self) -> impl Iterator<Item = (usize, &Item)> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(index, item)| item.as_ref().map(|item| (index, item)))
    }

    pub fn item_count(&self) -> usize {
        self.slots.iter().filter(|item| item.is_some()).count()
    }

    pub fn is_empty(&self) -> bool {
        self.item_count() == 0
    }

    pub fn add(&mut self, item: Item) -> Option<usize> {
        let slot = self.slots.iter().position(Option::is_none)?;
        self.slots[slot] = Some(item);
        Some(slot)
    }

    pub fn remove(&mut self, slot: usize) -> Option<Item> {
        self.slots.get_mut(slot)?.take()
    }

    pub fn swap(&mut self, a: usize, b: usize) {
        if a < DEPOT_SLOTS && b < DEPOT_SLOTS && a != b {
            self.slots.swap(a, b);
        }
    }

    pub fn neighbors(slot: usize) -> impl Iterator<Item = usize> {
        let col = (slot % DEPOT_COLS) as i32;
        let row = (slot / DEPOT_COLS) as i32;
        let mut out = Vec::with_capacity(4);
        if col > 0 {
            out.push(slot - 1);
        }
        if col + 1 < DEPOT_COLS as i32 {
            out.push(slot + 1);
        }
        if row > 0 {
            out.push(slot - DEPOT_COLS);
        }
        if row + 1 < DEPOT_ROWS as i32 {
            out.push(slot + DEPOT_COLS);
        }
        out.into_iter()
    }

    /// Adjacency synergies from neighbouring items. A bonus is included only
    /// when the source's target matches the receiving item's kind.
    pub fn bonus_for(&self, slot: usize) -> Stats {
        let Some(item) = self.get(slot) else {
            return Stats::default();
        };
        let mut bonus = Stats::default();
        for neighbor in Self::neighbors(slot) {
            if let Some(source) = self.get(neighbor)
                && source.synergy.target.matches(item.kind)
            {
                source.synergy.stat.apply(&mut bonus, source.synergy.amount);
            }
        }
        bonus
    }

    pub fn effective_items(&self) -> Vec<Option<EffectiveItem>> {
        (0..DEPOT_SLOTS)
            .map(|slot| {
                self.get(slot).map(|item| {
                    let base = item.stats;
                    let bonus = self.bonus_for(slot);
                    EffectiveItem {
                        slot,
                        item: item.clone(),
                        base,
                        bonus,
                        effective: base.plus(bonus),
                    }
                })
            })
            .collect()
    }

    pub fn effective(&self, slot: usize) -> Option<EffectiveItem> {
        let item = self.get(slot)?;
        let base = item.stats;
        let bonus = self.bonus_for(slot);
        Some(EffectiveItem {
            slot,
            item: item.clone(),
            base,
            bonus,
            effective: base.plus(bonus),
        })
    }

    /// Sum of every placed item's effective stats after adjacency bonuses.
    pub fn total_stats(&self) -> Stats {
        let mut total = Stats::default();
        for slot in 0..DEPOT_SLOTS {
            if let Some(item) = self.effective(slot) {
                total.add(item.effective);
            }
        }
        total
    }

    pub fn weapons(&self) -> Vec<EffectiveItem> {
        (0..DEPOT_SLOTS)
            .filter_map(|slot| self.effective(slot))
            .filter(|item| item.item.kind == ItemKind::Weapon)
            .collect()
    }

    pub fn encode(&self) -> String {
        let mut out = String::new();
        for (slot, item) in self.items() {
            if !out.is_empty() {
                out.push(',');
            }
            let _ = write!(
                out,
                "{slot}:{}:{}:{}",
                item.seed,
                item.kind.token(),
                item.rarity.token()
            );
        }
        out
    }

    pub fn decode(text: &str) -> Result<Self, String> {
        let mut depot = Self::empty();
        if text.trim().is_empty() {
            return Ok(depot);
        }
        for token in text.split(',') {
            let parts: Vec<&str> = token.split(':').collect();
            if parts.len() != 4 {
                return Err("invalid depot entry".to_string());
            }
            let slot: usize = parts[0]
                .parse()
                .map_err(|_| "invalid depot slot".to_string())?;
            if slot >= DEPOT_SLOTS {
                return Err("depot slot out of range".to_string());
            }
            if depot.slots[slot].is_some() {
                return Err("duplicate depot slot".to_string());
            }
            let seed: u64 = parts[1]
                .parse()
                .map_err(|_| "invalid item seed".to_string())?;
            let kind =
                ItemKind::from_token(parts[2]).ok_or_else(|| "invalid item kind".to_string())?;
            let rarity =
                Rarity::from_token(parts[3]).ok_or_else(|| "invalid item rarity".to_string())?;
            depot.slots[slot] = Some(Item::from_parts(seed, kind, rarity));
        }
        Ok(depot)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharacterTrait {
    Brave,
    Sturdy,
    Swift,
    Clever,
}

impl CharacterTrait {
    pub fn label(self) -> &'static str {
        match self {
            Self::Brave => "Brave",
            Self::Sturdy => "Sturdy",
            Self::Swift => "Swift",
            Self::Clever => "Clever",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Brave => "Brave: +2 ATK",
            Self::Sturdy => "Sturdy: +1 DEF +4 HP",
            Self::Swift => "Swift: +15 SPD",
            Self::Clever => "Clever: +10 CRIT",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Character {
    pub seed: u64,
    pub palette: u8,
    pub trait_kind: CharacterTrait,
    pub stats: Stats,
}

impl Character {
    pub fn generate(seed: u64) -> Self {
        let mut rng = Rng::from_seed(seed ^ 0xC0FF_EE12_3456_789A);
        let palette = rng.range(6) as u8;
        let trait_kind = match rng.range(4) {
            0 => CharacterTrait::Brave,
            1 => CharacterTrait::Sturdy,
            2 => CharacterTrait::Swift,
            _ => CharacterTrait::Clever,
        };
        let mut stats = Stats {
            attack: 2 + rng.range(3) as i32,
            defense: 1 + rng.range(3) as i32,
            health: 24 + rng.range(9) as i32,
            speed: rng.range(21) as i32,
            crit: rng.range(11) as i32,
            haste: rng.range(11) as i32,
        };
        match trait_kind {
            CharacterTrait::Brave => stats.attack += 2,
            CharacterTrait::Sturdy => {
                stats.defense += 1;
                stats.health += 4;
            }
            CharacterTrait::Swift => stats.speed += 15,
            CharacterTrait::Clever => stats.crit += 10,
        }
        Self {
            seed,
            palette,
            trait_kind,
            stats,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_items_are_deterministic_and_varied() {
        let a = Item::from_parts(12345, ItemKind::Weapon, Rarity::Rare);
        let b = Item::from_parts(12345, ItemKind::Weapon, Rarity::Rare);
        assert_eq!(a, b);

        let mut rng = Rng::from_seed(42);
        let items: Vec<Item> = (0..30)
            .map(|index| {
                Item::random(
                    &mut rng,
                    if index % 2 == 0 {
                        ItemKind::Weapon
                    } else {
                        ItemKind::Decor
                    },
                    Rarity::Common,
                )
            })
            .collect();
        let unique_shapes: std::collections::HashSet<_> = items
            .iter()
            .map(|item| (item.kind, item.appearance.shape, item.appearance.primary))
            .collect();
        let unique_names: std::collections::HashSet<_> =
            items.iter().map(|item| item.name.clone()).collect();
        assert!(unique_shapes.len() >= 8);
        assert!(unique_names.len() >= 4);
        assert!(items.iter().all(|item| !item.name.is_empty()));
        assert!(
            items
                .iter()
                .filter(|item| item.kind == ItemKind::Weapon)
                .all(|item| item.stats.attack > 0 && item.rate > 0.0)
        );
        assert!(
            items
                .iter()
                .filter(|item| item.kind == ItemKind::Decor)
                .all(|item| item.rate == 0.0 && item.stats.health > 0)
        );
    }

    #[test]
    fn rarity_improves_generated_stats() {
        let mut common_total = 0;
        let mut legendary_total = 0;
        for seed in 1..=20 {
            let common = Item::from_parts(seed, ItemKind::Weapon, Rarity::Common);
            let legendary = Item::from_parts(seed, ItemKind::Weapon, Rarity::Legendary);
            common_total += common.stats.attack + common.stats.crit + common.stats.haste;
            legendary_total +=
                legendary.stats.attack + legendary.stats.crit + legendary.stats.haste;
        }
        assert!(legendary_total > common_total);
    }

    #[test]
    fn adjacency_boosts_neighbor_stats() {
        let mut booster = Item::from_parts(7, ItemKind::Decor, Rarity::Common);
        booster.synergy = Synergy {
            stat: StatKind::Attack,
            amount: 4,
            target: SynergyTarget::Weapons,
        };
        let weapon = Item::from_parts(8, ItemKind::Weapon, Rarity::Common);
        let mut depot = Depot::empty();
        depot.slots[5] = Some(weapon.clone());
        depot.slots[6] = Some(booster.clone());
        let boosted = depot.effective(5).expect("weapon");
        assert_eq!(boosted.bonus.attack, 4);
        assert_eq!(boosted.effective.attack, weapon.stats.attack + 4);

        // Move the booster far away: the bonus disappears.
        depot.swap(6, 11);
        let unboosted = depot.effective(5).expect("weapon");
        assert_eq!(unboosted.bonus.attack, 0);

        // A weapon-only aura does not buff adjacent decor.
        depot.swap(11, 6);
        let decor = depot.effective(6).expect("decor");
        assert_eq!(decor.bonus.attack, 0);
    }

    #[test]
    fn depot_encoding_round_trips() {
        let mut depot = Depot::starter(99);
        let extra = Item::from_parts(555, ItemKind::Decor, Rarity::Epic);
        depot.slots[0] = Some(extra);
        let encoded = depot.encode();
        let decoded = Depot::decode(&encoded).expect("decode");
        assert_eq!(decoded, depot);
        assert!(Depot::decode("99:1:weapon:common").is_err());
        assert!(Depot::decode("1:1:bad:common").is_err());
    }

    #[test]
    fn characters_have_random_traits_and_valid_stats() {
        let a = Character::generate(1);
        let b = Character::generate(2);
        assert_eq!(a, Character::generate(1));
        assert!(a.stats.attack >= 2);
        assert!(a.stats.health >= 18);
        assert!(a.palette < 6);
        assert_ne!(format!("{a:?}"), format!("{b:?}"));
    }
}
