//! Survivor-style Delve battle simulation.
//!
//! The player moves with WASD/arrows while depot weapons fire automatically at
//! nearby enemies. Everything here is pure game logic: no terminal or IO.

use std::f64::consts::TAU;

use crate::game::Game;
use crate::game::biome::BiomeMap;
use crate::game::items::{Appearance, Depot, ItemKind, Stats};
use crate::rng::Rng;

pub const BATTLE_DURATION: f64 = 45.0;
pub const MAX_TICK: f64 = 0.05;
pub const MAX_ENEMIES: usize = 90;
pub const PLAYER_RADIUS: f64 = 2.6;
const SPAWN_MIN: f64 = 46.0;
const SPAWN_MAX: f64 = 58.0;
const BASE_PLAYER_SPEED: f64 = 16.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BattleState {
    Running,
    Victory,
    Defeat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyKind {
    Slime,
    Bat,
    Beetle,
    Wisp,
    Golem,
}

impl EnemyKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Slime => "Slime",
            Self::Bat => "Bat",
            Self::Beetle => "Beetle",
            Self::Wisp => "Wisp",
            Self::Golem => "Golem",
        }
    }

    pub fn base_hp(self) -> f64 {
        match self {
            Self::Slime => 7.0,
            Self::Bat => 5.0,
            Self::Beetle => 12.0,
            Self::Wisp => 9.0,
            Self::Golem => 42.0,
        }
    }

    pub fn base_speed(self) -> f64 {
        match self {
            Self::Slime => 6.2,
            Self::Bat => 11.2,
            Self::Beetle => 4.7,
            Self::Wisp => 8.8,
            Self::Golem => 3.5,
        }
    }

    pub fn base_damage(self) -> f64 {
        match self {
            Self::Slime => 1.8,
            Self::Bat => 1.4,
            Self::Beetle => 2.5,
            Self::Wisp => 2.0,
            Self::Golem => 5.0,
        }
    }

    pub fn radius(self) -> f64 {
        match self {
            Self::Golem => 4.0,
            Self::Beetle => 3.0,
            _ => 2.4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponStyle {
    Melee,
    Ranged,
}

#[derive(Debug, Clone)]
pub struct WeaponRuntime {
    pub slot: usize,
    pub name: String,
    pub style: WeaponStyle,
    pub appearance: Appearance,
    pub damage: f64,
    pub cooldown: f64,
    pub timer: f64,
    pub crit: f64,
}

#[derive(Debug, Clone)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub x: f64,
    pub y: f64,
    pub hp: f64,
    pub max_hp: f64,
    pub speed: f64,
    pub damage: f64,
    pub radius: f64,
    pub hit_flash: f64,
    pub elite: bool,
}

#[derive(Debug, Clone)]
pub struct Projectile {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub damage: f64,
    pub crit: bool,
    pub life: f64,
    pub color_seed: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleKind {
    Hit,
    Crit,
    Death,
    Heal,
    Slash,
}

#[derive(Debug, Clone)]
pub struct Particle {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub life: f64,
    pub max_life: f64,
    pub kind: ParticleKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickupKind {
    Heart,
}

#[derive(Debug, Clone)]
pub struct Pickup {
    pub kind: PickupKind,
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone)]
pub struct Battle {
    pub seed: u64,
    pub rng: Rng,
    pub map: BiomeMap,
    pub worn: [Option<(Appearance, ItemKind)>; 3],
    pub state: BattleState,
    pub time: f64,
    pub player_x: f64,
    pub player_y: f64,
    /// Optional click-to-move destination in world coordinates.
    pub move_target: Option<(f64, f64)>,
    pub hp: f64,
    pub max_hp: f64,
    pub stats: Stats,
    pub weapons: Vec<WeaponRuntime>,
    pub enemies: Vec<Enemy>,
    pub projectiles: Vec<Projectile>,
    pub pickups: Vec<Pickup>,
    pub particles: Vec<Particle>,
    pub kills: u32,
    pub damage_dealt: f64,
    pub damage_taken: f64,
    pub player_invuln: f64,
    pub swing_timer: f64,
    pub player_hit_flash: f64,
    pub elite_spawned: bool,
    spawn_timer: f64,
    pub character_palette: u8,
}

impl Battle {
    pub fn new(game: &Game, seed: u64) -> Self {
        let character = game.character();
        let depot = game.depot();
        let item_stats = depot.total_stats();
        let stats = character.stats.plus(item_stats);
        let max_hp = f64::from(stats.health.max(1));
        let weapons = build_weapons(depot, &character.stats, &stats);
        let worn = std::array::from_fn(|slot| {
            depot
                .worn_item(slot)
                .map(|item| (item.appearance, item.kind))
        });
        let map = BiomeMap::generate(seed ^ 0x51A7_E123_4567_89AB);
        Self {
            seed,
            rng: Rng::from_seed(seed ^ 0xD31B_0001_CAFE_BABE),
            map,
            worn,
            state: BattleState::Running,
            time: 0.0,
            player_x: 0.0,
            player_y: 0.0,
            move_target: None,
            hp: max_hp,
            max_hp,
            stats,
            weapons,
            enemies: Vec::new(),
            projectiles: Vec::new(),
            pickups: Vec::new(),
            particles: Vec::new(),
            kills: 0,
            damage_dealt: 0.0,
            damage_taken: 0.0,
            player_invuln: 0.0,
            swing_timer: 0.0,
            player_hit_flash: 0.0,
            elite_spawned: false,
            spawn_timer: 0.55,
            character_palette: character.palette,
        }
    }

    pub fn time_left(&self) -> f64 {
        (BATTLE_DURATION - self.time).max(0.0)
    }

    pub fn finished(&self) -> bool {
        self.state != BattleState::Running
    }

    pub fn biome_name(&self) -> &'static str {
        self.map.biome_at(self.player_x, self.player_y).name()
    }

    /// Walk toward a world-space point (for example a mouse click).
    pub fn set_move_target(&mut self, x: f64, y: f64) {
        if self.finished() || !x.is_finite() || !y.is_finite() {
            return;
        }
        self.move_target = Some((x, y));
    }

    pub fn clear_move_target(&mut self) {
        self.move_target = None;
    }

    pub fn tick(&mut self, dt: f64, input_x: f64, input_y: f64) {
        if self.finished() || !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let mut remaining = dt.min(BATTLE_DURATION);
        let (ix, iy) = normalize_input(input_x, input_y);
        if ix != 0.0 || iy != 0.0 {
            self.move_target = None;
        }
        while remaining > 0.0 && !self.finished() {
            let step = remaining.min(MAX_TICK);
            self.step(step, ix, iy);
            remaining -= step;
        }
    }

    fn step(&mut self, dt: f64, input_x: f64, input_y: f64) {
        self.time += dt;
        self.player_invuln = (self.player_invuln - dt).max(0.0);
        self.swing_timer = (self.swing_timer - dt).max(0.0);
        self.player_hit_flash = (self.player_hit_flash - dt).max(0.0);
        self.move_player(dt, input_x, input_y);
        self.spawn_wave(dt);
        self.fire_weapons(dt);
        self.update_projectiles(dt);
        self.update_enemies(dt);
        self.update_pickups();
        self.update_particles(dt);
        if self.time >= BATTLE_DURATION {
            self.time = BATTLE_DURATION;
            self.state = BattleState::Victory;
        } else if self.hp <= 0.0 {
            self.hp = 0.0;
            self.state = BattleState::Defeat;
        }
    }

    fn move_player(&mut self, dt: f64, input_x: f64, input_y: f64) {
        let speed_bonus = f64::from(self.stats.speed.clamp(-50, 200)) / 100.0;
        let speed = BASE_PLAYER_SPEED * (1.0 + speed_bonus * 0.55).max(0.55);
        let (move_x, move_y) = if input_x != 0.0 || input_y != 0.0 {
            (input_x, input_y)
        } else if let Some((target_x, target_y)) = self.move_target {
            let dx = target_x - self.player_x;
            let dy = target_y - self.player_y;
            let distance = dx.hypot(dy);
            let step = speed * dt;
            if distance <= step.max(1e-6) {
                self.player_x = target_x;
                self.player_y = target_y;
                self.move_target = None;
                return;
            }
            (dx / distance, dy / distance)
        } else {
            return;
        };
        self.player_x += move_x * speed * dt;
        self.player_y += move_y * speed * dt;
    }

    fn spawn_wave(&mut self, dt: f64) {
        let progress = (self.time / BATTLE_DURATION).clamp(0.0, 1.0);
        if !self.elite_spawned && self.time >= 32.0 {
            self.elite_spawned = true;
            let kind = EnemyKind::Golem;
            let jitter = self.rng.range(3) as f64 - 1.0;
            let pos = self.spawn_position(jitter);
            self.spawn_enemy(kind, pos.0, pos.1, progress, true);
        }
        self.spawn_timer -= dt;
        while self.spawn_timer <= 0.0 && self.enemies.len() < MAX_ENEMIES {
            let interval = (1.02 - progress * 0.58) * (0.80 + fraction(self.rng.next_u64()) * 0.45);
            self.spawn_timer += interval.max(0.22);
            let kind = self.random_enemy_kind(progress);
            let jitter = self.rng.range(5) as f64 - 2.0;
            let pos = self.spawn_position(jitter);
            self.spawn_enemy(kind, pos.0, pos.1, progress, false);
            // Later waves arrive in loose pairs so the arena stays lively.
            if progress > 0.40 && self.rng.range(100) < 20 && self.enemies.len() < MAX_ENEMIES {
                let extra = self.random_enemy_kind(progress);
                let pos = self.spawn_position(jitter + 3.0);
                self.spawn_enemy(extra, pos.0, pos.1, progress, false);
            }
        }
    }

    fn random_enemy_kind(&mut self, progress: f64) -> EnemyKind {
        let roll = self.rng.range(100);
        if progress < 0.15 {
            if roll < 75 {
                EnemyKind::Slime
            } else {
                EnemyKind::Bat
            }
        } else if progress < 0.35 {
            match roll {
                0..=44 => EnemyKind::Slime,
                45..=69 => EnemyKind::Bat,
                _ => EnemyKind::Beetle,
            }
        } else if progress < 0.62 {
            match roll {
                0..=30 => EnemyKind::Slime,
                31..=52 => EnemyKind::Bat,
                53..=74 => EnemyKind::Beetle,
                _ => EnemyKind::Wisp,
            }
        } else {
            match roll {
                0..=20 => EnemyKind::Slime,
                21..=42 => EnemyKind::Bat,
                43..=64 => EnemyKind::Beetle,
                65..=86 => EnemyKind::Wisp,
                _ => EnemyKind::Golem,
            }
        }
    }

    fn spawn_position(&mut self, jitter: f64) -> (f64, f64) {
        let angle = fraction(self.rng.next_u64()) * TAU;
        let distance = SPAWN_MIN + fraction(self.rng.next_u64()) * (SPAWN_MAX - SPAWN_MIN) + jitter;
        (
            self.player_x + angle.cos() * distance,
            self.player_y + angle.sin() * distance,
        )
    }

    fn spawn_enemy(&mut self, kind: EnemyKind, x: f64, y: f64, progress: f64, elite: bool) {
        let scale = 1.0 + progress * 1.05 + if elite { 0.7 } else { 0.0 };
        let hp = kind.base_hp() * scale * if elite { 1.15 } else { 1.0 };
        let speed = kind.base_speed() * (0.90 + progress * 0.25) * if elite { 0.8 } else { 1.0 };
        self.enemies.push(Enemy {
            kind,
            x,
            y,
            hp,
            max_hp: hp,
            speed,
            damage: kind.base_damage() * (1.0 + progress * 0.50) * if elite { 1.4 } else { 1.0 },
            radius: kind.radius() * if elite { 1.15 } else { 1.0 },
            hit_flash: 0.0,
            elite,
        });
    }

    fn fire_weapons(&mut self, dt: f64) {
        let mut shots = Vec::new();
        let weapon_count = self.weapons.len();
        for index in 0..weapon_count {
            self.weapons[index].timer -= dt;
            if self.weapons[index].timer > 0.0 {
                continue;
            }
            let style = self.weapons[index].style;
            let Some(target_index) = self.nearest_enemy_index(style) else {
                continue;
            };
            let target = &self.enemies[target_index];
            let dx = target.x - self.player_x;
            let dy = target.y - self.player_y;
            let distance = (dx * dx + dy * dy).sqrt();
            if style == WeaponStyle::Melee && distance > 13.0 + target.radius {
                continue;
            }
            let crit_chance = self.weapons[index].crit.clamp(0.0, 100.0);
            let crit = self.rng.range(100) < crit_chance as u64;
            let damage = self.weapons[index].damage * if crit { 2.0 } else { 1.0 };
            self.weapons[index].timer = self.weapons[index].cooldown;
            shots.push((index, target_index, damage, crit));
        }
        for (weapon_index, target_index, damage, crit) in shots {
            let style = self.weapons[weapon_index].style;
            match style {
                WeaponStyle::Melee => {
                    self.swing_timer = 0.16;
                    let tx = self.enemies[target_index].x;
                    let ty = self.enemies[target_index].y;
                    let mut hits = Vec::new();
                    for (index, enemy) in self.enemies.iter().enumerate() {
                        let dx = enemy.x - tx;
                        let dy = enemy.y - ty;
                        if dx * dx + dy * dy <= 9.0 {
                            hits.push(index);
                        }
                    }
                    hits.sort_unstable();
                    for index in hits.into_iter().rev() {
                        self.damage_enemy(index, damage, crit, true);
                    }
                    self.spawn_hit_particles(tx, ty, crit, ParticleKind::Slash);
                }
                WeaponStyle::Ranged => {
                    let target = &self.enemies[target_index];
                    let dx = target.x - self.player_x;
                    let dy = target.y - self.player_y;
                    let length = (dx * dx + dy * dy).sqrt().max(0.001);
                    let speed = 48.0;
                    let color_seed = self.weapons[weapon_index].appearance.primary;
                    self.projectiles.push(Projectile {
                        x: self.player_x,
                        y: self.player_y,
                        vx: dx / length * speed,
                        vy: dy / length * speed,
                        damage,
                        crit,
                        life: 1.35,
                        color_seed,
                    });
                }
            }
        }
    }

    fn nearest_enemy_index(&self, style: WeaponStyle) -> Option<usize> {
        let max_range = if style == WeaponStyle::Melee {
            18.0
        } else {
            64.0
        };
        let max_range2 = max_range * max_range;
        let mut best: Option<(usize, f64)> = None;
        for (index, enemy) in self.enemies.iter().enumerate() {
            let dx = enemy.x - self.player_x;
            let dy = enemy.y - self.player_y;
            let dist2 = dx * dx + dy * dy;
            if dist2 <= max_range2 && best.is_none_or(|(_, best_d)| dist2 < best_d) {
                best = Some((index, dist2));
            }
        }
        best.map(|(index, _)| index)
    }

    fn update_projectiles(&mut self, dt: f64) {
        let mut alive = Vec::new();
        let projectiles = std::mem::take(&mut self.projectiles);
        for mut projectile in projectiles {
            projectile.x += projectile.vx * dt;
            projectile.y += projectile.vy * dt;
            projectile.life -= dt;
            if projectile.life <= 0.0 {
                continue;
            }
            let mut hit_index = None;
            for (index, enemy) in self.enemies.iter().enumerate() {
                let dx = enemy.x - projectile.x;
                let dy = enemy.y - projectile.y;
                let reach = enemy.radius + 1.7;
                if dx * dx + dy * dy <= reach * reach {
                    hit_index = Some(index);
                    break;
                }
            }
            if let Some(index) = hit_index {
                self.damage_enemy(index, projectile.damage, projectile.crit, false);
                continue;
            }
            alive.push(projectile);
        }
        self.projectiles = alive;
    }

    fn damage_enemy(&mut self, index: usize, damage: f64, crit: bool, _melee: bool) {
        if index >= self.enemies.len() {
            return;
        }
        let enemy_hp;
        let ex;
        let ey;
        {
            let enemy = &mut self.enemies[index];
            enemy.hp -= damage;
            enemy.hit_flash = 0.14;
            enemy_hp = enemy.hp;
            ex = enemy.x;
            ey = enemy.y;
        }
        self.damage_dealt += damage;
        self.spawn_hit_particles(
            ex,
            ey,
            crit,
            if crit {
                ParticleKind::Crit
            } else {
                ParticleKind::Hit
            },
        );
        if enemy_hp <= 0.0 {
            let removed = self.enemies.remove(index);
            self.kills += 1;
            self.spawn_hit_particles(removed.x, removed.y, false, ParticleKind::Death);
            let drop_chance = if removed.elite { 100 } else { 12 };
            if self.rng.range(100) < drop_chance {
                self.pickups.push(Pickup {
                    kind: PickupKind::Heart,
                    x: removed.x,
                    y: removed.y,
                });
            }
        }
    }

    fn spawn_hit_particles(&mut self, x: f64, y: f64, crit: bool, kind: ParticleKind) {
        if self.particles.len() > 140 {
            return;
        }
        let count = if kind == ParticleKind::Death {
            5
        } else if crit {
            3
        } else {
            2
        };
        for index in 0..count {
            let angle = self.rng.range(360) as f64 / 360.0 * TAU + index as f64 * 0.6;
            let speed = 4.0 + self.rng.range(8) as f64;
            let life = 0.20 + fraction(self.rng.next_u64()) * 0.22;
            self.particles.push(Particle {
                x,
                y,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed,
                life,
                max_life: life,
                kind: if crit && kind == ParticleKind::Hit {
                    ParticleKind::Crit
                } else {
                    kind
                },
            });
        }
    }

    fn update_enemies(&mut self, dt: f64) {
        let mut damage_to_player: f64 = 0.0;
        let mut kills_this_step = Vec::new();
        for (index, enemy) in self.enemies.iter_mut().enumerate() {
            enemy.hit_flash = (enemy.hit_flash - dt).max(0.0);
            let dx = self.player_x - enemy.x;
            let dy = self.player_y - enemy.y;
            let distance = (dx * dx + dy * dy).sqrt().max(0.001);
            let speed = enemy.speed;
            enemy.x += dx / distance * speed * dt;
            enemy.y += dy / distance * speed * dt;
            if enemy.hp <= 0.0 {
                kills_this_step.push(index);
                continue;
            }
            if distance < enemy.radius + PLAYER_RADIUS && self.player_invuln <= 0.0 {
                damage_to_player = damage_to_player.max(enemy.damage);
            }
        }
        if damage_to_player > 0.0 && self.player_invuln <= 0.0 {
            let defense = f64::from(self.stats.defense.max(0));
            let taken = (damage_to_player - defense * 0.35).max(0.8);
            self.hp -= taken;
            self.damage_taken += taken;
            self.player_invuln = 0.48;
            self.player_hit_flash = 0.2;
            self.spawn_hit_particles(self.player_x, self.player_y, false, ParticleKind::Hit);
            if self.hp <= 0.0 {
                self.hp = 0.0;
                self.state = BattleState::Defeat;
            }
        }
        // Remove any enemies that died earlier (already removed in damage_enemy);
        // this loop is only a defensive cleanup.
        for index in kills_this_step.into_iter().rev() {
            self.enemies.swap_remove(index);
        }
    }

    fn update_pickups(&mut self) {
        let mut remaining = Vec::new();
        let pickups = std::mem::take(&mut self.pickups);
        for pickup in pickups {
            let dx = pickup.x - self.player_x;
            let dy = pickup.y - self.player_y;
            if dx * dx + dy * dy <= 5.5 * 5.5 {
                let heal = (self.max_hp * 0.18).max(3.5);
                self.hp = (self.hp + heal).min(self.max_hp);
                self.spawn_hit_particles(pickup.x, pickup.y, false, ParticleKind::Heal);
            } else {
                remaining.push(pickup);
            }
        }
        self.pickups = remaining;
    }

    fn update_particles(&mut self, dt: f64) {
        for particle in &mut self.particles {
            particle.x += particle.vx * dt;
            particle.y += particle.vy * dt;
            particle.vx *= (1.0 - dt * 2.4).max(0.0);
            particle.vy *= (1.0 - dt * 2.4).max(0.0);
            particle.life -= dt;
        }
        self.particles.retain(|particle| particle.life > 0.0);
    }
}

fn normalize_input(x: f64, y: f64) -> (f64, f64) {
    let x = if x.is_finite() {
        x.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let y = if y.is_finite() {
        y.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let len = (x * x + y * y).sqrt();
    if len > 1.0 {
        (x / len, y / len)
    } else {
        (x, y)
    }
}

fn fraction(value: u64) -> f64 {
    (value >> 11) as f64 / ((1_u64 << 53) as f64)
}

fn build_weapons(depot: &Depot, character: &Stats, total: &Stats) -> Vec<WeaponRuntime> {
    let haste = f64::from(total.haste.clamp(-50, 300)) / 100.0;
    let mut weapons: Vec<WeaponRuntime> = depot
        .weapons()
        .into_iter()
        .map(|slot| {
            let style = match slot.item.appearance.shape % 6 {
                0 | 3 | 4 => WeaponStyle::Melee,
                _ => WeaponStyle::Ranged,
            };
            let damage = 2.0 + f64::from(slot.effective.attack) + f64::from(character.attack) * 0.5;
            let crit = f64::from(total.crit.clamp(0, 100));
            let cooldown = (slot.item.rate / (1.0 + haste * 0.75)).clamp(0.16, 1.4);
            WeaponRuntime {
                slot: slot.slot,
                name: slot.item.name,
                style,
                appearance: slot.item.appearance,
                damage: damage.max(1.0),
                cooldown,
                timer: 0.15,
                crit,
            }
        })
        .collect();
    if weapons.is_empty() {
        weapons.push(WeaponRuntime {
            slot: usize::MAX,
            name: "Paw Swipe".to_string(),
            style: WeaponStyle::Melee,
            appearance: Appearance {
                shape: 0,
                pattern: 0,
                primary: 0,
                secondary: 1,
                accent: 2,
            },
            damage: 4.0 + f64::from(character.attack) * 0.55,
            cooldown: 0.85,
            timer: 0.2,
            crit: f64::from(total.crit.clamp(0, 100)),
        });
    }
    weapons
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Stage;
    use crate::game::items::{Item, ItemKind};

    fn ready_game() -> Game {
        let mut game = Game::new("Mochi", 1, 42);
        game.stage = Stage::Child;
        game.age = 1_800.0;
        game
    }

    #[test]
    fn battle_spawns_enemies_and_player_moves() {
        let game = ready_game();
        let mut battle = Battle::new(&game, 7);
        let start_x = battle.player_x;
        battle.tick(0.5, 1.0, 0.0);
        assert!(battle.player_x > start_x);
        battle.tick(1.0, 0.0, 0.0);
        assert!(!battle.enemies.is_empty());
        assert!(battle.time > 1.4);
    }

    #[test]
    fn click_target_moves_player_and_stops_on_arrival() {
        let game = ready_game();
        let mut battle = Battle::new(&game, 17);
        battle.enemies.clear();
        battle.set_move_target(6.0, 3.0);
        for _ in 0..240 {
            battle.tick(1.0 / 120.0, 0.0, 0.0);
        }
        assert!((battle.player_x - 6.0).abs() < 1e-6);
        assert!((battle.player_y - 3.0).abs() < 1e-6);
        assert!(battle.move_target.is_none());

        // Keyboard movement cancels click-to-move immediately.
        battle.set_move_target(-4.0, 0.0);
        battle.tick(0.05, 1.0, 0.0);
        assert!(battle.move_target.is_none());
    }

    #[test]
    fn weapons_damage_nearby_enemies() {
        let game = ready_game();
        let mut battle = Battle::new(&game, 11);
        battle.enemies.push(Enemy {
            kind: EnemyKind::Slime,
            x: battle.player_x + 4.0,
            y: battle.player_y,
            hp: 30.0,
            max_hp: 30.0,
            speed: 0.0,
            damage: 0.0,
            radius: 2.4,
            hit_flash: 0.0,
            elite: false,
        });
        for _ in 0..20 {
            battle.tick(0.05, 0.0, 0.0);
        }
        assert!(battle.damage_dealt > 0.0 || battle.kills > 0);
    }

    #[test]
    fn battle_finishes_within_its_duration() {
        let game = ready_game();
        let mut battle = Battle::new(&game, 3);
        let mut ticks = 0;
        while !battle.finished() && ticks < 2_000 {
            battle.tick(0.05, 0.6, (ticks as f64 * 0.03).sin());
            ticks += 1;
        }
        assert!(battle.finished());
        assert!(battle.time <= BATTLE_DURATION + 0.001);
        assert!(battle.time >= 1.0);
        assert!(battle.kills > 0 || battle.state == BattleState::Defeat);
    }

    #[test]
    fn generated_depot_weapons_are_used_in_battle() {
        let mut game = ready_game();
        game.depot.slots[0] = Some(Item::from_parts(
            123,
            ItemKind::Weapon,
            crate::game::items::Rarity::Epic,
        ));
        let battle = Battle::new(&game, 5);
        assert!(battle.weapons.iter().any(|weapon| weapon.slot == 0));
        assert!(battle.stats.health > 0);
    }
}
