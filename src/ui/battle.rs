use crossterm::style::Color as C;

use crate::app::App;
use crate::game::battle::{
    Battle, BattleState, Enemy, EnemyKind, Particle, ParticleKind, Pickup, Projectile,
};
use crate::game::biome::BiomeMap;
use crate::game::items::ItemKind;

use super::item_art;
use super::pixel::{PixelCanvas, Rgb, hash2};
use super::{
    BAR_BG, BAR_GOLD, BAR_INK, BAR_MUTED, Canvas, EDGE, INK, PAPER, clipped, colors_enabled,
    draw_footer_line, draw_panel,
};

const WHITE: Rgb = Rgb::hex(0xFFFDF8);
const GOLD: Rgb = Rgb::hex(0xFFD86B);
const PINK: Rgb = Rgb::hex(0xFF7FA8);
const MINT: Rgb = Rgb::hex(0x9BE8B8);

const CHARACTER_PALETTES: [Rgb; 6] = [
    Rgb::hex(0xF3A8C8),
    Rgb::hex(0x8FE3D1),
    Rgb::hex(0xB8A7FF),
    Rgb::hex(0x8FD8FF),
    Rgb::hex(0xFFB7C8),
    Rgb::hex(0xFFD08A),
];

pub(crate) fn draw_battle(canvas: &mut Canvas, app: &App, color: bool) {
    let Some(battle) = app.battle() else {
        super::draw_main(canvas, app, color);
        return;
    };
    let w = canvas.width();
    let h = canvas.height();
    let scene_top = 1;
    let scene_rows = (h - 2).max(1);
    let pixel_h = scene_rows * 2;
    let color_enabled = colors_enabled();
    let mut pixels = PixelCanvas::new(w, pixel_h, Rgb::hex(0x241B38));
    let cam_x = (battle.player_x - f64::from(w) / 2.0)
        .clamp(0.0, (f64::from(battle.map.width()) - f64::from(w)).max(0.0))
        .floor();
    let cam_y = (battle.player_y - f64::from(pixel_h) / 2.0)
        .clamp(
            0.0,
            (f64::from(battle.map.height()) - f64::from(pixel_h)).max(0.0),
        )
        .floor();

    draw_terrain(
        &mut pixels,
        &battle.map,
        cam_x as i32,
        cam_y as i32,
        w,
        pixel_h,
    );
    for pickup in &battle.pickups {
        draw_pickup(&mut pixels, pickup, cam_x, cam_y);
    }
    for enemy in &battle.enemies {
        draw_enemy(&mut pixels, enemy, cam_x, cam_y);
    }
    for projectile in &battle.projectiles {
        draw_projectile(&mut pixels, projectile, cam_x, cam_y);
    }
    draw_player(&mut pixels, battle, cam_x, cam_y);
    for particle in &battle.particles {
        draw_particle(&mut pixels, particle, cam_x, cam_y);
    }

    if color && color_enabled {
        pixels.blit(canvas, 0, scene_top);
    } else {
        pixels.blit_mono(canvas, 0, scene_top);
    }

    draw_hud(canvas, battle);
    if battle.finished() {
        draw_result(canvas, app, battle);
        draw_footer_line(
            canvas,
            h - 1,
            "Enter / Esc return to Hatchwick",
            BAR_MUTED,
            false,
        );
    } else {
        draw_footer_line(
            canvas,
            h - 1,
            "WASD / Arrows move   Esc flee",
            BAR_MUTED,
            false,
        );
    }
}

fn draw_terrain(
    pixels: &mut PixelCanvas,
    map: &BiomeMap,
    cam_x: i32,
    cam_y: i32,
    width: i32,
    height: i32,
) {
    for sy in 0..height {
        for sx in 0..width {
            let wx = cam_x + sx;
            let wy = cam_y + sy;
            let color = map.color_at(wx, wy);
            let mut rgb = Rgb::new(color[0], color[1], color[2]);
            let h = hash2(wx, wy);
            if h.is_multiple_of(13) {
                rgb = rgb.shade(0.94);
            } else if h.is_multiple_of(29) {
                rgb = rgb.lerp(WHITE, 0.07);
            }
            if h.is_multiple_of(173) {
                let biome = map.biome_at(f64::from(wx), f64::from(wy));
                let accent = biome.palette().2;
                rgb = Rgb::new(accent[0], accent[1], accent[2]);
            }
            pixels.set(sx, sy, rgb);
        }
    }
}

fn screen_pos(x: f64, y: f64, cam_x: f64, cam_y: f64) -> (i32, i32) {
    ((x - cam_x).round() as i32, (y - cam_y).round() as i32)
}

fn draw_player(pixels: &mut PixelCanvas, battle: &Battle, cam_x: f64, cam_y: f64) {
    if battle.player_invuln > 0.0 && (battle.time * 20.0).fract() < 0.5 {
        return;
    }
    let (px, py) = screen_pos(battle.player_x, battle.player_y, cam_x, cam_y);
    pixels.ellipse_blend(px, py + 3, 4, 1, Rgb::hex(0x142033), 0.35);
    const MASK: [&str; 7] = [
        "..a.a..", ".obbbbo", "obbbbbo", "obebebo", "ocbbbco", ".obbbbo", "..oooo.",
    ];
    let body = CHARACTER_PALETTES[battle.character_palette as usize % CHARACTER_PALETTES.len()];
    let body = if battle.player_hit_flash > 0.0 {
        body.lerp(WHITE, 0.65)
    } else {
        body
    };
    let outline = Rgb::hex(0x4A3B5C);
    let accent = Rgb::hex(0xFF9EC4);
    let left = px - 3;
    let top = py - 3;
    for (row, line) in MASK.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            let color = match ch {
                'o' => outline,
                'b' => body,
                'a' => accent,
                'e' => Rgb::hex(0x3E3350),
                'c' => Rgb::hex(0xFF8FA8),
                _ => continue,
            };
            pixels.set(left + col as i32, top + row as i32, color);
        }
    }
    for (slot, worn) in battle.worn.iter().enumerate() {
        let Some((appearance, kind)) = worn else {
            continue;
        };
        match slot {
            1 => {
                item_art::draw_icon_centered(pixels, appearance, *kind, px, py - 7, 5, 1);
            }
            2 => {
                item_art::draw_icon_centered(pixels, appearance, *kind, px + 7, py, 5, 1);
            }
            _ => {}
        }
    }
    let equipped: Vec<_> = battle
        .weapons
        .iter()
        .filter(|weapon| weapon.slot != usize::MAX)
        .collect();
    for (index, weapon) in equipped.iter().enumerate() {
        let angle = battle.time * 1.35
            + index as f64 * std::f64::consts::TAU / equipped.len().max(1) as f64;
        let wx = px + (angle.cos() * 9.0).round() as i32;
        let wy = py + (angle.sin() * 7.0).round() as i32;
        item_art::draw_icon_centered(pixels, &weapon.appearance, ItemKind::Weapon, wx, wy, 5, 1);
    }
    if battle.swing_timer > 0.0 {
        let fade = (battle.swing_timer / 0.16).clamp(0.0, 1.0);
        for step in 0..10 {
            let angle = std::f64::consts::TAU * step as f64 / 10.0 + battle.time * 9.0;
            let x = px + (angle.cos() * 7.0).round() as i32;
            let y = py + (angle.sin() * 7.0).round() as i32;
            pixels.blend(x, y, GOLD, fade * 0.9);
        }
    }
}

fn enemy_colors(kind: EnemyKind) -> (Rgb, Rgb) {
    match kind {
        EnemyKind::Slime => (Rgb::hex(0x7FDD9A), Rgb::hex(0x4FB878)),
        EnemyKind::Bat => (Rgb::hex(0xB8A7FF), Rgb::hex(0x8574D6)),
        EnemyKind::Beetle => (Rgb::hex(0xFFB86B), Rgb::hex(0xD98A3C)),
        EnemyKind::Wisp => (Rgb::hex(0x8FE3D1), Rgb::hex(0x4FC7BA)),
        EnemyKind::Golem => (Rgb::hex(0xB0A8C0), Rgb::hex(0x776E8A)),
    }
}

fn draw_enemy(pixels: &mut PixelCanvas, enemy: &Enemy, cam_x: f64, cam_y: f64) {
    let (px, py) = screen_pos(enemy.x, enemy.y, cam_x, cam_y);
    let (mut body, shade) = enemy_colors(enemy.kind);
    if enemy.elite {
        body = body.lerp(GOLD, 0.25);
    }
    if enemy.hit_flash > 0.0 {
        body = body.lerp(WHITE, 0.7);
    }
    let outline = if enemy.elite {
        Rgb::hex(0xB8860B)
    } else {
        Rgb::hex(0x4A3B5C)
    };
    let mask: [&str; 5] = match enemy.kind {
        EnemyKind::Slime => ["..o..", ".opo.", "opwpo", "opppo", ".ooo."],
        EnemyKind::Bat => ["o...o", "oo.oo", ".opo.", "..o..", "....."],
        EnemyKind::Beetle => [".ooo.", "opppo", "oswso", "opppo", ".o.o."],
        EnemyKind::Wisp => ["..o..", ".opo.", "opppo", ".oso.", "..o.."],
        EnemyKind::Golem => ["ooooo", "opppo", "opwpo", "opppo", "ooooo"],
    };
    let left = px - 2;
    let top = py - 2;
    for (row, line) in mask.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            let color = match ch {
                'o' => outline,
                'p' => body,
                's' => shade,
                'w' => WHITE,
                _ => continue,
            };
            pixels.set(left + col as i32, top + row as i32, color);
        }
    }
    if enemy.hp < enemy.max_hp {
        let total = 5;
        let filled = ((enemy.hp / enemy.max_hp).clamp(0.0, 1.0) * f64::from(total)).ceil() as i32;
        for index in 0..total {
            let color = if index < filled {
                Rgb::hex(0xFF8FA8)
            } else {
                Rgb::hex(0x4A3B5C)
            };
            pixels.set(px - 2 + index, py - 4, color);
        }
    }
}

fn draw_projectile(pixels: &mut PixelCanvas, projectile: &Projectile, cam_x: f64, cam_y: f64) {
    let (px, py) = screen_pos(projectile.x, projectile.y, cam_x, cam_y);
    let color = if projectile.crit {
        Rgb::hex(0xFFF1A8)
    } else {
        item_art::color(projectile.color_seed)
    };
    pixels.set(px, py, color);
    pixels.blend(px + 1, py, color, 0.7);
    pixels.blend(px, py + 1, color, 0.6);
    pixels.blend(px - 1, py, color, 0.35);
    pixels.sparkle(px, py, color, 1, 0.35);
}

fn draw_pickup(pixels: &mut PixelCanvas, pickup: &Pickup, cam_x: f64, cam_y: f64) {
    let (px, py) = screen_pos(pickup.x, pickup.y, cam_x, cam_y);
    const HEART: [&str; 4] = [".o.o.", "opppo", ".opo.", "..o.."];
    let outline = Rgb::hex(0x7A2D4A);
    for (row, line) in HEART.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            let color = match ch {
                'o' => outline,
                'p' => PINK,
                _ => continue,
            };
            pixels.set(px - 2 + col as i32, py - 2 + row as i32, color);
        }
    }
}

fn draw_particle(pixels: &mut PixelCanvas, particle: &Particle, cam_x: f64, cam_y: f64) {
    if particle.max_life <= 0.0 {
        return;
    }
    let alpha = (particle.life / particle.max_life).clamp(0.0, 1.0);
    let color = match particle.kind {
        ParticleKind::Hit => WHITE,
        ParticleKind::Crit => GOLD,
        ParticleKind::Death => PINK,
        ParticleKind::Heal => MINT,
        ParticleKind::Slash => GOLD,
    };
    let (px, py) = screen_pos(particle.x, particle.y, cam_x, cam_y);
    pixels.blend(px, py, color, alpha);
}

fn draw_hud(canvas: &mut Canvas, battle: &Battle) {
    let w = canvas.width();
    canvas.fill_rect(0, 0, w, 1, ' ', BAR_INK, BAR_BG);
    let left = if w >= 70 {
        format!("✦ DELVE · {}", battle.biome_name())
    } else {
        "✦ DELVE".to_string()
    };
    canvas.text_on(1, 0, &left, BAR_GOLD, BAR_BG, true);
    let right = if w >= 80 {
        format!(
            "♥{:.0}/{:.0}  ATK {}  DEF {}  {:.0}s  Kills {}",
            battle.hp,
            battle.max_hp,
            battle.stats.attack,
            battle.stats.defense,
            battle.time_left(),
            battle.kills
        )
    } else {
        format!(
            "♥{:.0}/{:.0} ATK{} {:.0}s K{}",
            battle.hp,
            battle.max_hp,
            battle.stats.attack,
            battle.time_left(),
            battle.kills
        )
    };
    let right = clipped(
        &right,
        (w - left.chars().count() as i32 - 4).max(8) as usize,
    );
    let sx = (w - 1 - right.chars().count() as i32).max(1);
    canvas.text_on(sx, 0, &right, BAR_INK, BAR_BG, true);
}

fn draw_result(canvas: &mut Canvas, app: &App, battle: &Battle) {
    let w = canvas.width();
    let h = canvas.height();
    let victory = battle.state == BattleState::Victory;
    let mut rows: Vec<(String, bool, C)> = Vec::new();
    rows.push((
        if victory {
            "DELVE VICTORY!".to_string()
        } else {
            "DELVE FAILED".to_string()
        },
        true,
        if victory { rgb_green() } else { rgb_pink() },
    ));
    rows.push((
        format!(
            "Time {:.0}s  ·  Kills {}  ·  Dealt {:.0}",
            battle.time, battle.kills, battle.damage_dealt
        ),
        false,
        INK,
    ));
    if app.battle_loot.is_empty() {
        let text = if victory && app.game().depot().item_count() >= crate::game::items::DEPOT_SLOTS
        {
            "Depot is full! Discard gear to make room.".to_string()
        } else if victory {
            "No loot found this time.".to_string()
        } else {
            "No loot this run. Rest and try again.".to_string()
        };
        rows.push((text, false, INK));
    } else {
        rows.push(("Found in the Delve:".to_string(), true, INK));
        for item in &app.battle_loot {
            rows.push((
                format!(
                    "{} — {} {}",
                    item.name,
                    item.rarity.label(),
                    item.kind.label()
                ),
                false,
                INK,
            ));
        }
    }
    rows.push((
        "Gear added to your Depot. Press Enter/Esc.".to_string(),
        false,
        rgb_pink(),
    ));

    let box_width = (w - 6).clamp(40, 74);
    let inner_w = (box_width - 4).max(1) as usize;
    let wrapped: Vec<(String, bool, C)> = rows
        .into_iter()
        .flat_map(|(text, bold, color)| {
            wrap_words(&text, inner_w)
                .into_iter()
                .map(move |line| (line, bold, color))
        })
        .collect();
    let max_height = (h - 4).max(5);
    let box_height = (wrapped.len() as i32 + 2).min(max_height);
    let x = (w - box_width) / 2;
    let y = ((h - box_height) / 2).max(1);
    draw_panel(canvas, x, y, box_width, box_height, PAPER, EDGE);
    for (row, (text, bold, fg)) in (y + 1..).zip(wrapped) {
        if row >= y + box_height - 1 {
            break;
        }
        let clipped_text = clipped(&text, inner_w);
        canvas.text_on(x + 2, row, &clipped_text, fg, PAPER, bold);
    }
}

fn wrap_words(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let word_len = word.chars().count();
        let current_len = current.chars().count();
        if current.is_empty() {
            current.push_str(word);
        } else if current_len + 1 + word_len <= width {
            current.push(' ');
            current.push_str(word);
        } else {
            lines.push(std::mem::take(&mut current));
            current.push_str(word);
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn rgb_green() -> C {
    C::Rgb {
        r: 0x4F,
        g: 0x9E,
        b: 0x78,
    }
}

fn rgb_pink() -> C {
    C::Rgb {
        r: 0xC8,
        g: 0x5C,
        b: 0x7A,
    }
}
