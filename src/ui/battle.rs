use crossterm::style::Color as C;

use crate::app::App;
use crate::engine::EngineGraphics;
use crate::game::battle::{
    Battle, BattleState, Enemy, EnemyKind, Particle, ParticleKind, Pickup, Projectile,
};
use crate::game::biome::{Biome, BiomeMap};
use crate::game::items::{DEPOT_SLOTS, ItemKind, Rarity};

use super::item_art;
use super::pixel::{PixelCanvas, Rgb, hash2};
use super::{
    BAR_BG, BAR_GOLD, BAR_INK, BAR_MUTED, Canvas, INK, PAPER, clipped, colors_enabled,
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

pub(crate) fn draw_battle(
    canvas: &mut Canvas,
    app: &App,
    color: bool,
    graphics: &mut EngineGraphics,
) {
    let Some(battle) = app.battle() else {
        super::draw_main(canvas, app, color, graphics);
        return;
    };
    let w = canvas.width();
    let h = canvas.height();
    let scene_top = 1;
    let scene_rows = (h - 2).max(1);
    let color_enabled = colors_enabled();
    let mode = graphics.mode();
    let mut pixels = PixelCanvas::for_cells(mode, w, scene_rows, Rgb::hex(0x241B38));
    let pixel_w = pixels.width();
    let pixel_h = pixels.height();
    // Continuous camera with no world bounds: the companion stays fixed at
    // the centre of the screen while the endless map pans around it.
    let cam_x = battle.player_x - f64::from(w) / 2.0;
    let cam_y = battle.player_y - f64::from(pixel_h) / 2.0;

    draw_terrain(&mut pixels, &battle.map, cam_x, cam_y, pixel_w, pixel_h);
    draw_biome_decor(&mut pixels, &battle.map, cam_x, cam_y, pixel_w, pixel_h);
    draw_move_target(&mut pixels, battle, cam_x, cam_y);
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
        graphics.render_2d(w, scene_rows, &pixels.to_rgba());
        graphics.blit(canvas, 0, scene_top);
    } else {
        pixels.blit_mono(canvas, 0, scene_top);
    }

    draw_hud(canvas, battle);
    if battle.finished() {
        draw_result(canvas, app, battle, graphics);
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
            "WASD / Arrows / Click move   Esc flee",
            BAR_MUTED,
            false,
        );
    }
}

fn paint_px(pixels: &mut PixelCanvas, x: i32, y: i32, color: Rgb) {
    let hx = pixels.horizontal_scale();
    pixels.fill_rect(x, y, hx, 1, color);
}

fn blend_px(pixels: &mut PixelCanvas, x: i32, y: i32, color: Rgb, amount: f64) {
    let hx = pixels.horizontal_scale();
    pixels.blend_rect(x, y, hx, 1, color, amount);
}

fn draw_move_target(pixels: &mut PixelCanvas, battle: &Battle, cam_x: f64, cam_y: f64) {
    let Some((target_x, target_y)) = battle.move_target else {
        return;
    };
    if battle.finished() {
        return;
    }
    let hx = pixels.horizontal_scale();
    let hxf = f64::from(hx);
    let (px, py) = screen_pos(target_x, target_y, cam_x, cam_y, hx);
    let pulse = 0.5 + 0.5 * (battle.time * 7.0).sin();
    let radius = 3.0 + pulse * 1.5;
    let alpha = 0.45 + 0.4 * pulse;
    for step in 0..16 {
        let angle = f64::from(step) / 16.0 * std::f64::consts::TAU;
        let x = px + (angle.cos() * radius * hxf).round() as i32;
        let y = py + (angle.sin() * radius).round() as i32;
        blend_px(pixels, x, y, GOLD, alpha);
    }
    paint_px(pixels, px - hx, py, GOLD);
    paint_px(pixels, px + hx, py, GOLD);
    paint_px(pixels, px, py - 1, GOLD);
    paint_px(pixels, px, py + 1, GOLD);
    blend_px(pixels, px, py, WHITE, 0.7 + 0.3 * pulse);
}

fn draw_terrain(
    pixels: &mut PixelCanvas,
    map: &BiomeMap,
    cam_x: f64,
    cam_y: f64,
    width: i32,
    height: i32,
) {
    let hx = pixels.horizontal_scale();
    for sy in 0..height {
        let wy = (cam_y + f64::from(sy)).floor() as i32;
        for sx in 0..width {
            let wx = (cam_x + f64::from(sx) / f64::from(hx)).floor() as i32;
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

fn draw_biome_decor(
    pixels: &mut PixelCanvas,
    map: &BiomeMap,
    cam_x: f64,
    cam_y: f64,
    width: i32,
    height: i32,
) {
    const GRID_X: f64 = 11.0;
    const GRID_Y: f64 = 9.0;
    let hx = pixels.horizontal_scale();
    let hxf = f64::from(hx);
    let gx0 = ((cam_x / GRID_X).floor() as i32) - 1;
    let gy0 = ((cam_y / GRID_Y).floor() as i32) - 1;
    let gx1 = ((cam_x + f64::from(width) / hxf) / GRID_X).ceil() as i32 + 1;
    let gy1 = ((cam_y + f64::from(height)) / GRID_Y).ceil() as i32 + 1;
    for gy in gy0..=gy1 {
        for gx in gx0..=gx1 {
            let h = hash2(gx, gy);
            if h.is_multiple_of(5) {
                continue;
            }
            let jx = f64::from(h & 7) / 7.0;
            let jy = f64::from((h >> 3) & 7) / 7.0;
            let wx = (f64::from(gx) + jx) * GRID_X;
            let wy = (f64::from(gy) + jy) * GRID_Y;
            let sx = ((wx - cam_x) * hxf).round() as i32;
            let sy = (wy - cam_y).round() as i32;
            if sx < -3 * hx || sy < -3 || sx > width + 3 * hx || sy > height + 3 {
                continue;
            }
            let biome = map.biome_at(wx, wy);
            let (_, shade, accent) = biome.palette();
            let accent = Rgb::new(accent[0], accent[1], accent[2]);
            let shade = Rgb::new(shade[0], shade[1], shade[2]);
            match biome {
                Biome::Meadow | Biome::Forest | Biome::Autumn => {
                    if h.is_multiple_of(3) {
                        paint_px(pixels, sx, sy, Rgb::hex(0xFFF6D8));
                        paint_px(pixels, sx + hx, sy, accent);
                        paint_px(pixels, sx - hx, sy, accent);
                        paint_px(pixels, sx, sy + 1, accent);
                        paint_px(pixels, sx, sy - 1, accent);
                    } else {
                        blend_px(pixels, sx, sy, shade, 0.9);
                        blend_px(pixels, sx + hx, sy - 1, shade, 0.75);
                        blend_px(pixels, sx - hx, sy + 1, shade, 0.75);
                    }
                }
                Biome::Beach | Biome::Desert => {
                    paint_px(pixels, sx, sy, accent);
                    blend_px(pixels, sx + hx, sy, Rgb::hex(0xFFFDF8), 0.8);
                    blend_px(pixels, sx - hx, sy + 1, shade, 0.8);
                }
                Biome::Snow => {
                    paint_px(pixels, sx, sy, Rgb::hex(0xFFFDF8));
                    blend_px(pixels, sx + hx, sy, accent, 0.85);
                    blend_px(pixels, sx - hx, sy, accent, 0.85);
                    blend_px(pixels, sx, sy + 1, accent, 0.85);
                    blend_px(pixels, sx, sy - 1, accent, 0.85);
                }
                Biome::Swamp => {
                    blend_px(pixels, sx, sy, shade.shade(0.85), 0.9);
                    blend_px(pixels, sx + hx, sy, shade.shade(0.85), 0.85);
                    paint_px(pixels, sx, sy - 1, accent);
                }
                Biome::Crystal => {
                    paint_px(pixels, sx, sy, accent);
                    blend_px(pixels, sx + hx, sy, accent, 0.7);
                    blend_px(pixels, sx - hx, sy, accent, 0.7);
                    blend_px(pixels, sx, sy - 1, Rgb::hex(0xFFFDF8), 0.85);
                    blend_px(pixels, sx, sy + 1, accent, 0.55);
                }
            }
        }
    }
}

fn screen_pos(x: f64, y: f64, cam_x: f64, cam_y: f64, hx: i32) -> (i32, i32) {
    (
        ((x - cam_x) * f64::from(hx)).round() as i32,
        (y - cam_y).round() as i32,
    )
}

fn draw_player(pixels: &mut PixelCanvas, battle: &Battle, cam_x: f64, cam_y: f64) {
    if battle.player_invuln > 0.0 && (battle.time * 20.0).fract() < 0.5 {
        return;
    }
    let hx = pixels.horizontal_scale();
    let (px, py) = screen_pos(battle.player_x, battle.player_y, cam_x, cam_y, hx);
    pixels.ellipse_blend(px, py + 3, 4 * hx, 1, Rgb::hex(0x142033), 0.35);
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
    let left = px - 3 * hx;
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
            paint_px(pixels, left + col as i32 * hx, top + row as i32, color);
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
                item_art::draw_icon_centered(pixels, appearance, *kind, px + 7 * hx, py, 5, 1);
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
        let wx = px + (angle.cos() * 9.0 * f64::from(hx)).round() as i32;
        let wy = py + (angle.sin() * 7.0).round() as i32;
        item_art::draw_icon_centered(pixels, &weapon.appearance, ItemKind::Weapon, wx, wy, 5, 1);
    }
    if battle.swing_timer > 0.0 {
        let fade = (battle.swing_timer / 0.16).clamp(0.0, 1.0);
        for step in 0..10 {
            let angle = std::f64::consts::TAU * step as f64 / 10.0 + battle.time * 9.0;
            let x = px + (angle.cos() * 7.0 * f64::from(hx)).round() as i32;
            let y = py + (angle.sin() * 7.0).round() as i32;
            blend_px(pixels, x, y, GOLD, fade * 0.9);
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
    let hx = pixels.horizontal_scale();
    let (px, py) = screen_pos(enemy.x, enemy.y, cam_x, cam_y, hx);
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
    let left = px - 2 * hx;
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
            paint_px(pixels, left + col as i32 * hx, top + row as i32, color);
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
            paint_px(pixels, px - 2 * hx + index * hx, py - 4, color);
        }
    }
}

fn draw_projectile(pixels: &mut PixelCanvas, projectile: &Projectile, cam_x: f64, cam_y: f64) {
    let hx = pixels.horizontal_scale();
    let (px, py) = screen_pos(projectile.x, projectile.y, cam_x, cam_y, hx);
    let color = if projectile.crit {
        Rgb::hex(0xFFF1A8)
    } else {
        item_art::color(projectile.color_seed)
    };
    blend_px(pixels, px, py, color, 1.0);
    blend_px(pixels, px + hx, py, color, 0.7);
    blend_px(pixels, px, py + 1, color, 0.6);
    blend_px(pixels, px - hx, py, color, 0.35);
    pixels.sparkle(px, py, color, 1, 0.35);
}

fn draw_pickup(pixels: &mut PixelCanvas, pickup: &Pickup, cam_x: f64, cam_y: f64) {
    let hx = pixels.horizontal_scale();
    let (px, py) = screen_pos(pickup.x, pickup.y, cam_x, cam_y, hx);
    const HEART: [&str; 4] = [".o.o.", "opppo", ".opo.", "..o.."];
    let outline = Rgb::hex(0x7A2D4A);
    for (row, line) in HEART.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            let color = match ch {
                'o' => outline,
                'p' => PINK,
                _ => continue,
            };
            paint_px(
                pixels,
                px - 2 * hx + col as i32 * hx,
                py - 2 + row as i32,
                color,
            );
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
    let hx = pixels.horizontal_scale();
    let (px, py) = screen_pos(particle.x, particle.y, cam_x, cam_y, hx);
    blend_px(pixels, px, py, color, alpha);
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

fn draw_result(canvas: &mut Canvas, app: &App, battle: &Battle, graphics: &mut EngineGraphics) {
    let w = canvas.width();
    let h = canvas.height();
    let scene_top = 1;
    let scene_rows = (h - 2).max(1);
    let victory = battle.state == BattleState::Victory;
    let loot = &app.battle_loot;
    let max_rarity = loot
        .iter()
        .map(|item| item.rarity)
        .max()
        .unwrap_or(Rarity::Common);
    let accent_rgb = item_art::rarity_color(max_rarity);
    let accent = accent_rgb.color();

    let box_width = (w - 4).clamp(44, 72);
    let inner_w = (box_width - 4).max(1) as usize;
    let compact = w < 64;
    let mut rows: Vec<(String, bool, C)> = Vec::new();
    let mut title = if victory {
        "DELVE VICTORY!".to_string()
    } else {
        "DELVE FAILED".to_string()
    };
    if !loot.is_empty() && max_rarity >= Rarity::Epic {
        let star = if max_rarity == Rarity::Legendary {
            "✦"
        } else {
            "★"
        };
        title = format!("{star} {title} {star}");
    }
    rows.push((title, true, if victory { rgb_green() } else { rgb_pink() }));
    rows.push((
        format!(
            "Time {:.0}s · Kills {} · Dealt {:.0}",
            battle.time, battle.kills, battle.damage_dealt
        ),
        false,
        INK,
    ));
    if loot.is_empty() {
        let text = if victory && app.game().depot().item_count() >= DEPOT_SLOTS {
            "Depot is full! Discard gear to make room."
        } else if victory {
            "No loot found this time."
        } else {
            "No loot this run. Rest and try again."
        };
        rows.push((text.to_string(), false, INK));
    } else {
        if !compact {
            rows.push(("Found in the Delve:".to_string(), true, INK));
        }
        for item in loot {
            rows.push((
                format!(
                    "{} — {} {}",
                    item.name,
                    item.rarity.label(),
                    item.kind.label()
                ),
                false,
                rarity_text(item.rarity),
            ));
        }
    }
    if !compact {
        rows.push((
            "Gear added to your Depot. Press Enter/Esc.".to_string(),
            false,
            rgb_pink(),
        ));
    }
    let wrapped: Vec<(String, bool, C)> = rows
        .into_iter()
        .flat_map(|(text, bold, color)| {
            wrap_words(&text, inner_w)
                .into_iter()
                .map(move |line| (line, bold, color))
        })
        .collect();
    let panel_height = (wrapped.len() as i32 + 2).min((h - 4).max(5));
    let panel_x = (w - box_width) / 2;
    let panel_y = h - 1 - panel_height;
    let avail_px = ((panel_y - scene_top) * 2).max(0);
    let age = app.battle_result_age;

    let mode = graphics.mode();
    let mut pixels = PixelCanvas::for_cells(mode, w, scene_rows, Rgb::hex(0x130F26));
    let pixel_w = pixels.width();
    let pixel_h = pixels.height();
    let hscale = pixels.horizontal_scale();
    draw_celebration_background(&mut pixels, pixel_w, pixel_h, age, accent_rgb);
    if !loot.is_empty() && avail_px >= 8 {
        let icon_scale = if avail_px >= 20 && panel_height <= 9 {
            2
        } else {
            1
        };
        let count = loot.len() as f64;
        let spacing = if loot.len() <= 1 {
            0
        } else {
            ((w as f64).min(96.0) * 0.34).round() as i32 * hscale
        };
        let base_cx = pixel_w / 2;
        let icon_px = 9 * icon_scale;
        let rest_cy = (avail_px / 2)
            .max(icon_px / 2 + 1)
            .min((avail_px - icon_px / 2 - 1).max(icon_px / 2 + 1));
        for (index, item) in loot.iter().enumerate() {
            let cx = base_cx
                + ((index as f64 - (count - 1.0) * 0.5) * f64::from(spacing)).round() as i32;
            let delay = index as f64 * 0.18;
            let drop_time = 0.65;
            let t = ((age - delay) / drop_time).clamp(0.0, 1.0);
            let eased = 1.0 - (1.0 - t).powi(3);
            let mut cy_f = -(icon_px as f64) + (rest_cy as f64 + icon_px as f64) * eased;
            if t >= 1.0 {
                let since = (age - delay - drop_time).max(0.0);
                cy_f = rest_cy as f64 - (since * 9.0).sin() * 2.4 * (-since * 5.0).exp();
            }
            let cy = cy_f.round() as i32;
            draw_loot_beam(&mut pixels, &item.rarity, cx, cy, icon_px, age, index);
            if t >= 1.0 {
                draw_landing_shockwave(
                    &mut pixels,
                    cx,
                    rest_cy,
                    icon_px,
                    item.rarity,
                    age - delay - drop_time,
                );
            }
            item_art::draw_icon_centered(
                &mut pixels,
                &item.appearance,
                item.kind,
                cx,
                cy,
                9,
                icon_scale,
            );
            draw_item_sparkles(&mut pixels, cx, cy, icon_px, item.rarity, age, index);
        }
    }
    draw_celebration_particles(&mut pixels, pixel_w, pixel_h, age, max_rarity, loot.len());
    graphics.render_2d(w, scene_rows, &pixels.to_rgba());
    graphics.blit(canvas, 0, scene_top);

    draw_panel(
        canvas,
        panel_x,
        panel_y,
        box_width,
        panel_height,
        PAPER,
        accent,
    );
    for (row, (text, bold, fg)) in (panel_y + 1..).zip(wrapped) {
        if row >= panel_y + panel_height - 1 {
            break;
        }
        let clipped_text = clipped(&text, inner_w);
        canvas.text_on(panel_x + 2, row, &clipped_text, fg, PAPER, bold);
    }
}

fn draw_celebration_background(
    pixels: &mut PixelCanvas,
    width: i32,
    height: i32,
    age: f64,
    accent: Rgb,
) {
    let hx = pixels.horizontal_scale();
    let top = Rgb::hex(0x130F26);
    let bottom = Rgb::hex(0x251A3F);
    for y in 0..height {
        let t = f64::from(y) / f64::from(height.max(1) - 1);
        pixels.fill_rect(0, y, width, 1, top.lerp(bottom, t));
    }
    pixels.ellipse_blend(
        width / 2,
        height / 2,
        (width / 3).max(10),
        (height / 2).max(6),
        accent,
        0.07,
    );
    let stars = (width / (3 * hx)).max(10);
    for index in 0..stars {
        let x = (hash2(index, 801) % width.max(1) as u32) as i32;
        let y = (hash2(index, 809) % height.max(1) as u32) as i32;
        let phase = f64::from(hash2(index, 811) % 1000) / 1000.0 * std::f64::consts::TAU;
        let twinkle = 0.5 + 0.5 * (age * 2.4 + phase).sin();
        blend_px(pixels, x, y, Rgb::hex(0xFFF6D8), 0.12 + 0.30 * twinkle);
    }
}

fn draw_loot_beam(
    pixels: &mut PixelCanvas,
    rarity: &Rarity,
    cx: i32,
    cy: i32,
    icon_px: i32,
    age: f64,
    index: usize,
) {
    let hx = pixels.horizontal_scale();
    let hxf = f64::from(hx);
    let color = item_art::rarity_color(*rarity);
    let width = match rarity {
        Rarity::Common => 3,
        Rarity::Rare => 5,
        Rarity::Epic => 8,
        Rarity::Legendary => 11,
    } * hx;
    let pulse = 0.5 + 0.5 * (age * 4.2 + index as f64 * 1.7).sin();
    let height = pixels.height();
    pixels.blend_rect(cx - width / 2, 0, width, height, color, 0.10 + 0.14 * pulse);
    pixels.blend_rect(cx - hx, 0, 2 * hx, height, WHITE, 0.05 + 0.08 * pulse);
    pixels.circle_blend(cx, cy, icon_px / 2 + 4, color, 0.16 + 0.10 * pulse);
    if matches!(rarity, Rarity::Epic | Rarity::Legendary) {
        let rays = if *rarity == Rarity::Legendary { 12 } else { 8 };
        let ray_len = if *rarity == Rarity::Legendary { 16 } else { 11 };
        for ray in 0..rays {
            let angle = age * 1.5 + ray as f64 * std::f64::consts::TAU / rays as f64;
            let ray_color = if *rarity == Rarity::Legendary && ray % 2 == 0 {
                item_art::color((ray as u8 + (age * 4.0) as u8) % 16)
            } else {
                color
            };
            for step in 0..ray_len {
                let dist = icon_px as f64 * 0.55 + f64::from(step);
                let x = cx + (angle.cos() * dist * hxf).round() as i32;
                let y = cy + (angle.sin() * dist * 0.72).round() as i32;
                let alpha = (1.0 - f64::from(step) / f64::from(ray_len)) * (0.45 + 0.35 * pulse);
                blend_px(pixels, x, y, ray_color, alpha);
            }
        }
    }
}

fn draw_landing_shockwave(
    pixels: &mut PixelCanvas,
    cx: i32,
    cy: i32,
    icon_px: i32,
    rarity: Rarity,
    since: f64,
) {
    if !(0.0..0.65).contains(&since) {
        return;
    }
    let hx = pixels.horizontal_scale();
    let hxf = f64::from(hx);
    let progress = since / 0.65;
    let radius = icon_px / 2 + 3 + (progress * 20.0) as i32;
    let color = if rarity == Rarity::Legendary {
        Rgb::hex(0xFFF1A8)
    } else {
        item_art::rarity_color(rarity)
    };
    let alpha = (1.0 - progress) * 0.9;
    let steps = 28;
    for step in 0..steps {
        let angle = f64::from(step) / f64::from(steps) * std::f64::consts::TAU;
        let x = cx + (angle.cos() * f64::from(radius) * hxf).round() as i32;
        let y = cy + (angle.sin() * f64::from(radius) * 0.72).round() as i32;
        blend_px(pixels, x, y, color, alpha);
        if matches!(rarity, Rarity::Epic | Rarity::Legendary) {
            blend_px(pixels, x + hx, y, color, alpha * 0.5);
        }
    }
    if since < 0.12 {
        pixels.blend_rect(
            cx - icon_px * hx,
            cy - icon_px / 2,
            icon_px * 2 * hx,
            icon_px,
            WHITE,
            0.22 * (1.0 - since / 0.12),
        );
    }
}

fn draw_item_sparkles(
    pixels: &mut PixelCanvas,
    cx: i32,
    cy: i32,
    icon_px: i32,
    rarity: Rarity,
    age: f64,
    index: usize,
) {
    let hx = f64::from(pixels.horizontal_scale());
    let count = match rarity {
        Rarity::Common => 2,
        Rarity::Rare => 4,
        Rarity::Epic => 7,
        Rarity::Legendary => 12,
    };
    let color = item_art::rarity_color(rarity);
    for spark in 0..count {
        let phase = age * 1.6 + spark as f64 * 1.7 + index as f64;
        let radius = f64::from(icon_px) * 0.55 + 2.0 + f64::from((spark % 3) as u8) * 2.5;
        let x = cx + (phase.cos() * radius * hx).round() as i32;
        let y = cy + (phase.sin() * radius * 0.72).round() as i32;
        let twinkle = 0.5 + 0.5 * (age * 5.0 + spark as f64 * 2.1).sin();
        let sparkle_color = if rarity == Rarity::Legendary && spark % 3 == 0 {
            Rgb::hex(0xFFFDF8)
        } else {
            color
        };
        pixels.sparkle(x, y, sparkle_color, 1 + icon_px / 18, 0.45 + 0.5 * twinkle);
    }
}

fn draw_celebration_particles(
    pixels: &mut PixelCanvas,
    width: i32,
    height: i32,
    age: f64,
    max_rarity: Rarity,
    loot_count: usize,
) {
    if loot_count == 0 {
        return;
    }
    let hx = pixels.horizontal_scale();
    let count = match max_rarity {
        Rarity::Common => 10,
        Rarity::Rare => 26,
        Rarity::Epic => 52,
        Rarity::Legendary => 96,
    };
    for index in 0..count {
        let h1 = hash2(index, 911);
        let h2 = hash2(index, 919);
        let speed = 5.0 + f64::from(h2 % 8);
        let x = (h1 % width.max(1) as u32) as i32
            + ((age * 2.2 + index as f64).sin() * 1.5 * f64::from(hx)).round() as i32;
        let y = ((age * speed + f64::from(h2 % height.max(1) as u32)) % f64::from(height.max(1)))
            as i32;
        let color = if max_rarity == Rarity::Legendary {
            item_art::color((index as u8).wrapping_add((age * 5.0) as u8) % 16)
        } else if index % 4 == 0 {
            WHITE
        } else {
            item_art::rarity_color(max_rarity)
        };
        let alpha = 0.55 + 0.35 * (age * 3.0 + index as f64).sin().abs();
        blend_px(pixels, x, y, color, alpha);
        if index % 3 == 0 {
            blend_px(pixels, x + hx, y, color, alpha * 0.6);
            blend_px(pixels, x, y + 1, color, alpha * 0.6);
        }
    }
}

fn rarity_text(rarity: Rarity) -> C {
    match rarity {
        Rarity::Common => rgb_pink(),
        Rarity::Rare => rgb_blue(),
        Rarity::Epic => rgb_purple(),
        Rarity::Legendary => rgb_gold(),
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

fn rgb_blue() -> C {
    C::Rgb {
        r: 0x3E,
        g: 0x6F,
        b: 0xB8,
    }
}

fn rgb_purple() -> C {
    C::Rgb {
        r: 0x7A,
        g: 0x4C,
        b: 0xB8,
    }
}

fn rgb_gold() -> C {
    C::Rgb {
        r: 0xB8,
        g: 0x86,
        b: 0x20,
    }
}
