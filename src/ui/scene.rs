use std::f64::consts::{PI, TAU};

use crate::app::{Effect, EffectKind};
use crate::engine::EngineGraphics;
use crate::game::{Game, ItemKind, MINI_COLUMNS, MINI_ROWS, MiniGame, Stage};

use super::Canvas;
use super::item_art;
use super::pixel::{PixelCanvas, Rgb, hash2};
use super::sprites::{PetSprite, sprite_for};

const HEART: Rgb = Rgb::hex(0xFF7FA8);
const HEART_LIGHT: Rgb = Rgb::hex(0xFFB7D5);
const GOLD: Rgb = Rgb::hex(0xFFD86B);
const AQUA: Rgb = Rgb::hex(0x8FE3D1);
const LAVENDER: Rgb = Rgb::hex(0xB8A7FF);
const WHITE: Rgb = Rgb::hex(0xFFFDF8);
const COOKIE: Rgb = Rgb::hex(0xD99A6C);
const BUBBLE: Rgb = Rgb::hex(0xE8FBFF);
const MINT: Rgb = Rgb::hex(0x9BE8B8);
const SICK_TINT: Rgb = Rgb::hex(0xB7D8B2);
const PAPER: Rgb = Rgb::hex(0xFFF8EB);
const INK: Rgb = Rgb::hex(0x4A3B5C);
const BUBBLE_EDGE: Rgb = Rgb::hex(0xFF8FB3);

const HATCH_CRACK_AGE: f64 = 44.0;

#[derive(Debug, Clone, Copy)]
struct Colors {
    sky_top: Rgb,
    sky_mid: Rgb,
    sky_low: Rgb,
    sky_horizon: Rgb,
    celestial: Rgb,
    cloud: Rgb,
    cloud_shade: Rgb,
    hill_far: Rgb,
    hill_near: Rgb,
    ground_top: Rgb,
    ground_bottom: Rgb,
    flower: Rgb,
    flower_alt: Rgb,
    flower_center: Rgb,
    petal: Rgb,
    firefly: Rgb,
    star: Rgb,
    shadow: Rgb,
    bird: Rgb,
}

const DAY: Colors = Colors {
    sky_top: Rgb::hex(0x7CC6FF),
    sky_mid: Rgb::hex(0xA8B8FF),
    sky_low: Rgb::hex(0xFFB9D9),
    sky_horizon: Rgb::hex(0xFFE6B8),
    celestial: Rgb::hex(0xFFF1A8),
    cloud: Rgb::hex(0xFFFFFF),
    cloud_shade: Rgb::hex(0xE3D6F7),
    hill_far: Rgb::hex(0x9CA8E8),
    hill_near: Rgb::hex(0x7FD3B0),
    ground_top: Rgb::hex(0xA8E6B8),
    ground_bottom: Rgb::hex(0x7CCB9A),
    flower: Rgb::hex(0xFF9EC4),
    flower_alt: Rgb::hex(0xFFF6E8),
    flower_center: Rgb::hex(0xFFD86B),
    petal: Rgb::hex(0xFFC4DC),
    firefly: Rgb::hex(0xE8FF9C),
    star: Rgb::hex(0xFFF6D8),
    shadow: Rgb::hex(0x4C3D6B),
    bird: Rgb::hex(0x5B6AA8),
};

const NIGHT: Colors = Colors {
    sky_top: Rgb::hex(0x171B45),
    sky_mid: Rgb::hex(0x2B2E68),
    sky_low: Rgb::hex(0x514685),
    sky_horizon: Rgb::hex(0x7B5F9F),
    celestial: Rgb::hex(0xFFF6D8),
    cloud: Rgb::hex(0x8E92D8),
    cloud_shade: Rgb::hex(0x6D70B8),
    hill_far: Rgb::hex(0x3D417E),
    hill_near: Rgb::hex(0x2F5E76),
    ground_top: Rgb::hex(0x3F7E84),
    ground_bottom: Rgb::hex(0x28596A),
    flower: Rgb::hex(0xC9B9E8),
    flower_alt: Rgb::hex(0xE8E2FF),
    flower_center: Rgb::hex(0xFFE29A),
    petal: Rgb::hex(0x8E7FC4),
    firefly: Rgb::hex(0xE8FF9C),
    star: Rgb::hex(0xFFF6D8),
    shadow: Rgb::hex(0x14122C),
    bird: Rgb::hex(0xA9B4F0),
};

impl Colors {
    fn mix(night: f64) -> Self {
        let t = night.clamp(0.0, 1.0);
        macro_rules! blend {
            ($field:ident) => {
                DAY.$field.lerp(NIGHT.$field, t)
            };
        }
        Self {
            sky_top: blend!(sky_top),
            sky_mid: blend!(sky_mid),
            sky_low: blend!(sky_low),
            sky_horizon: blend!(sky_horizon),
            celestial: blend!(celestial),
            cloud: blend!(cloud),
            cloud_shade: blend!(cloud_shade),
            hill_far: blend!(hill_far),
            hill_near: blend!(hill_near),
            ground_top: blend!(ground_top),
            ground_bottom: blend!(ground_bottom),
            flower: blend!(flower),
            flower_alt: blend!(flower_alt),
            flower_center: blend!(flower_center),
            petal: blend!(petal),
            firefly: blend!(firefly),
            star: blend!(star),
            shadow: blend!(shadow),
            bird: blend!(bird),
        }
    }

    fn sky_at(&self, fraction: f64) -> Rgb {
        let banded = ((fraction.clamp(0.0, 1.0) * 24.0).floor() / 24.0).clamp(0.0, 1.0);
        if banded < 0.45 {
            self.sky_top.lerp(self.sky_mid, banded / 0.45)
        } else if banded < 0.78 {
            self.sky_mid.lerp(self.sky_low, (banded - 0.45) / 0.33)
        } else {
            self.sky_low.lerp(self.sky_horizon, (banded - 0.78) / 0.22)
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Metrics {
    center_x: i32,
    base_top: i32,
    width: i32,
    height: i32,
    scale: i32,
    hscale: i32,
}

/// Compose the full pixel-art scene, blit it to the canvas, then overlay the
/// speech bubble. `scene_rows` is a count of terminal rows.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_scene(
    canvas: &mut Canvas,
    graphics: &mut EngineGraphics,
    scene_top: i32,
    scene_rows: i32,
    game: &Game,
    anim: f64,
    night: f64,
    effect: Option<Effect>,
    bubble: Option<&str>,
    color: bool,
    reduce_motion: bool,
) {
    let cell_w = canvas.width();
    let mode = graphics.mode();
    let colors = Colors::mix(night);
    let mut pixels = PixelCanvas::for_cells(mode, cell_w, scene_rows.max(1), colors.sky_top);
    let w = pixels.width();
    let pixel_h = pixels.height();
    let motion = if reduce_motion { 0.2 } else { 1.0 };
    let ambient_t = anim * motion;
    let pet_t = anim * if reduce_motion { 0.45 } else { 1.0 };

    let horizon = ((f64::from(pixel_h) * 0.66).round() as i32).clamp(6, (pixel_h - 6).max(6));
    let ground_y = if pixel_h < 28 {
        pixel_h
    } else {
        pixel_h - (pixel_h / 7).max(5)
    };

    let scale = if pixel_h >= 60 && cell_w >= 100 { 2 } else { 1 };
    let sprite = sprite_for(game);
    let metrics = pet_metrics(w, ground_y, &sprite, scale, pixels.horizontal_scale());

    let sky = Sky {
        horizon,
        pixel_h,
        scale,
    };
    draw_sky(&mut pixels, &colors, &sky);
    draw_stars(&mut pixels, &colors, &sky, ambient_t, night);
    draw_celestial(&mut pixels, &colors, &sky, night);
    draw_clouds(&mut pixels, &colors, &sky, ambient_t, night);
    draw_birds(&mut pixels, &colors, &sky, ambient_t, night);
    draw_hills(&mut pixels, &colors, &sky);
    draw_ground(&mut pixels, &colors, &sky);
    draw_flowers(&mut pixels, &colors, horizon, pixel_h, w, ambient_t);
    draw_petals(&mut pixels, &colors, horizon, w, ambient_t, night);
    draw_fireflies(&mut pixels, &colors, horizon, pixel_h, w, ambient_t, night);

    draw_shadow(
        &mut pixels,
        &colors,
        metrics,
        ground_y.min(pixel_h - 1),
        pet_t,
        game,
        reduce_motion,
    );
    let pet = draw_pet(
        &mut pixels,
        &sprite,
        game,
        effect,
        anim,
        pet_t,
        metrics,
        reduce_motion,
    );
    if game.alive && game.stage != Stage::Egg {
        draw_fairy(&mut pixels, pet, ambient_t);
        draw_worn_gear(&mut pixels, game, pet, ambient_t, reduce_motion);
    }
    if !game.alive {
        draw_halo(&mut pixels, pet, &sprite);
    }
    if let Some(effect) = effect {
        let progress = (effect.age / effect.duration).clamp(0.0, 1.0);
        draw_effect(
            &mut pixels,
            effect.kind,
            progress,
            pet,
            pet_t,
            reduce_motion,
        );
    }

    if color {
        graphics.render_2d(cell_w, scene_rows.max(1), &pixels.to_rgba());
        graphics.blit(canvas, 0, scene_top);
    } else {
        pixels.blit_mono(canvas, 0, scene_top);
    }

    if let Some(text) = bubble {
        // Only float a bubble when there is clear sky above the pet.
        if pet.base_top.max(0) / 2 >= 5 {
            draw_bubble(canvas, scene_top, cell_w, pet, text);
        }
    }
}

struct Sky {
    horizon: i32,
    pixel_h: i32,
    scale: i32,
}

fn pet_metrics(width: i32, ground_y: i32, sprite: &PetSprite, scale: i32, hscale: i32) -> Metrics {
    let pet_w = sprite.width * scale * hscale;
    let pet_h = sprite.height * scale;
    Metrics {
        center_x: width / 2,
        base_top: (ground_y - pet_h).max(0),
        width: pet_w,
        height: pet_h,
        scale,
        hscale,
    }
}

fn draw_sky(pixels: &mut PixelCanvas, colors: &Colors, sky: &Sky) {
    let width = pixels.width();
    for y in 0..sky.horizon {
        let fraction = (f64::from(y) + 0.5) / f64::from(sky.horizon);
        pixels.fill_rect(0, y, width, 1, colors.sky_at(fraction));
    }
}

fn draw_stars(pixels: &mut PixelCanvas, colors: &Colors, sky: &Sky, ambient_t: f64, night: f64) {
    if night <= 0.03 {
        return;
    }
    let width = pixels.width();
    let star_count = (width / 4).max(12);
    let max_y = ((sky.horizon as f64) * 0.72).max(2.0) as i32;
    for index in 0..star_count {
        let h1 = hash2(index, 17);
        let h2 = hash2(index, 29);
        let x = (h1 % width.max(1) as u32) as i32;
        let y = (h2 % max_y.max(1) as u32) as i32;
        let phase = fraction(hash2(index, 43)) * TAU;
        let twinkle = 0.5 + 0.5 * (ambient_t * 1.8 + phase).sin();
        let alpha = night * (0.35 + 0.65 * twinkle);
        if index % 6 == 0 {
            pixels.sparkle(x, y, colors.star, sky.scale, alpha * 0.75);
        } else {
            pixels.blend(x, y, colors.star, alpha);
        }
    }
}

fn draw_celestial(pixels: &mut PixelCanvas, colors: &Colors, sky: &Sky, night: f64) {
    let width = pixels.width();
    let cx = (width as f64 * 0.81) as i32;
    let cy = ((sky.horizon as f64 * 0.25) as i32).max(5 + sky.scale);
    let radius = 3 * sky.scale;
    let sun_alpha = (1.0 - night).powf(1.3);
    let moon_alpha = night.powf(1.3);

    if sun_alpha > 0.02 {
        pixels.circle_blend(cx, cy, radius * 2 + 2, colors.celestial, 0.10 * sun_alpha);
        pixels.circle_blend(cx, cy, radius + 2, colors.celestial, 0.25 * sun_alpha);
        pixels.circle_blend(cx, cy, radius, colors.celestial, sun_alpha);
    }
    if moon_alpha > 0.02 {
        pixels.circle_blend(cx, cy, radius * 2 + 2, colors.celestial, 0.08 * moon_alpha);
        pixels.circle_blend(cx, cy, radius + 2, colors.celestial, 0.18 * moon_alpha);
        pixels.circle_blend(cx, cy, radius, colors.celestial, moon_alpha);
        // A little crater/shadow makes the moon read as a moon, not a second sun.
        let hx = pixels.horizontal_scale();
        pixels.circle_blend(
            cx + (radius / 2) * hx,
            cy - radius / 3,
            radius / 2,
            Rgb::hex(0xE6D7B8),
            0.35 * moon_alpha,
        );
        pixels.circle_blend(
            cx - (radius / 2) * hx,
            cy + radius / 3,
            radius / 3,
            Rgb::hex(0xE6D7B8),
            0.28 * moon_alpha,
        );
    }
}

fn draw_clouds(pixels: &mut PixelCanvas, colors: &Colors, sky: &Sky, ambient_t: f64, night: f64) {
    const CLOUD: [&str; 5] = [
        "....XXXX.....",
        "..XXXXXXXX...",
        ".XXXXXXXXXXX.",
        "XXXXXXXXXXXXX",
        "..sssssssss..",
    ];
    let width = pixels.width();
    let hx = pixels.horizontal_scale();
    let s = sky.scale;
    let cell_w = 13 * s * hx;
    let span = width + cell_w * 2;
    let alpha = 1.0 - 0.42 * night;

    for index in 0..3 {
        let base = width / 6 + index * width / 3;
        let speed = (1.3 + index as f64 * 0.35) * f64::from(s * hx);
        let x = ((base + (ambient_t * speed) as i32).rem_euclid(span.max(1))) - cell_w;
        let y = ((sky.horizon as f64 * (0.18 + index as f64 * 0.11)) as i32).max(2);
        for (row, line) in CLOUD.iter().enumerate() {
            for (col, ch) in line.chars().enumerate() {
                let color = match ch {
                    'X' => colors.cloud,
                    's' => colors.cloud_shade,
                    _ => continue,
                };
                pixels.blend_rect(
                    x + col as i32 * s * hx,
                    y + row as i32 * s,
                    s * hx,
                    s,
                    color,
                    alpha,
                );
            }
        }
    }
}

fn draw_birds(pixels: &mut PixelCanvas, colors: &Colors, sky: &Sky, ambient_t: f64, night: f64) {
    let alpha = (1.0 - night).max(0.0) * 0.8;
    if alpha < 0.08 {
        return;
    }
    let width = pixels.width();
    let hx = pixels.horizontal_scale();
    let margin = 12 * hx;
    for index in 0..2 {
        let speed = (5.0 + index as f64 * 1.4) * f64::from(hx);
        let x = ((ambient_t * speed + index as f64 * width as f64 * 0.5)
            .rem_euclid(width as f64 + f64::from(margin * 2))
            - f64::from(margin)) as i32;
        let y = (sky.horizon as f64 * (0.34 + index as f64 * 0.09)
            + (ambient_t * 2.0 + index as f64).sin() * 2.0) as i32;
        let up = (ambient_t * 6.0 + index as f64).sin() > 0.0;
        let wing_y = if up { y - 1 } else { y + 1 };
        pixels.blend(x - 2 * hx, wing_y, colors.bird, alpha);
        pixels.blend(x - hx, y, colors.bird, alpha);
        pixels.blend(x, y, colors.bird, alpha);
        pixels.blend(x + hx, y, colors.bird, alpha);
        pixels.blend(x + 2 * hx, wing_y, colors.bird, alpha);
    }
}

fn draw_hills(pixels: &mut PixelCanvas, colors: &Colors, sky: &Sky) {
    let width = pixels.width();
    let base = (f64::from(sky.horizon) * 0.10).max(2.0);

    let hx = f64::from(pixels.horizontal_scale());
    for x in 0..width {
        let f = f64::from(x) / hx;
        let far_height =
            base * (1.05 + 0.85 * (f * 0.055 + 0.7).sin()) + base * 0.5 * (f * 0.14 + 2.1).sin();
        let far_top = (f64::from(sky.horizon) - far_height.max(0.0)).round() as i32;
        for y in far_top.max(0)..sky.horizon {
            pixels.set(x, y, colors.hill_far);
        }
        pixels.blend(x, far_top.max(0), colors.hill_far.lerp(WHITE, 0.25), 0.55);
    }

    for x in 0..width {
        let f = f64::from(x) / hx;
        let near_height =
            base * (0.55 + 0.55 * (f * 0.085 + 2.6).sin()) + base * 0.32 * (f * 0.21 + 0.2).sin();
        let near_top = (f64::from(sky.horizon) - near_height.max(0.0)).round() as i32;
        for y in near_top.max(0)..sky.horizon {
            pixels.set(x, y, colors.hill_near);
        }
        pixels.blend(x, near_top.max(0), colors.hill_near.lerp(WHITE, 0.3), 0.6);
    }
}

fn draw_ground(pixels: &mut PixelCanvas, colors: &Colors, sky: &Sky) {
    let width = pixels.width();
    let ground_rows = (sky.pixel_h - sky.horizon).max(1);
    for y in sky.horizon..sky.pixel_h {
        let raw = f64::from(y - sky.horizon) / f64::from(ground_rows - 1).max(1.0);
        let banded = ((raw * 6.0).floor() / 6.0).clamp(0.0, 1.0);
        pixels.fill_rect(
            0,
            y,
            width,
            1,
            colors.ground_top.lerp(colors.ground_bottom, banded),
        );
    }
    pixels.fill_rect(
        0,
        sky.horizon,
        width,
        1,
        colors.ground_top.lerp(WHITE, 0.25),
    );

    // A few soft tufts so the field does not feel like a flat rectangle.
    let hx = pixels.horizontal_scale();
    let tufts = (width / (8 * hx)).max(4);
    for index in 0..tufts {
        let h1 = hash2(index, 61);
        let h2 = hash2(index, 67);
        let x = (h1 % width.max(1) as u32) as i32;
        let y = sky.horizon + 2 + (h2 % (ground_rows - 4).max(1) as u32) as i32;
        let color = colors.ground_bottom.shade(0.9);
        pixels.blend(x, y, color, 0.7);
        pixels.blend(x + hx, y - 1, color, 0.55);
        pixels.blend(x + 2 * hx, y, color, 0.6);
    }
}

fn draw_flowers(
    pixels: &mut PixelCanvas,
    colors: &Colors,
    horizon: i32,
    pixel_h: i32,
    width: i32,
    ambient_t: f64,
) {
    let hx = pixels.horizontal_scale();
    let count = (width / (13 * hx)).max(4);
    let band = (pixel_h - horizon - 5).max(2);
    for index in 0..count {
        let h1 = hash2(index, 71);
        let h2 = hash2(index, 73);
        let margin = 4 * hx;
        let fx = margin + (h1 % (width - margin * 2).max(1) as u32) as i32;
        let fy = horizon + 3 + (h2 % band as u32) as i32;
        let sway =
            ((ambient_t * 1.3 + index as f64 * 0.8).sin() * 1.1 * f64::from(hx)).round() as i32;
        let x = fx + sway;
        let big = h2.is_multiple_of(3);
        let petal = if h2.is_multiple_of(2) {
            colors.flower
        } else {
            colors.flower_alt
        };
        let stem = colors.ground_bottom.shade(0.8);
        pixels.blend_rect(x, fy + 1, hx, 1, stem, 0.8);
        pixels.blend_rect(x, fy + 3, hx, 1, stem, 0.7);

        pixels.fill_rect(x, fy, hx, 1, colors.flower_center);
        for (dx, dy) in [(-hx, 0), (hx, 0), (0, -1), (0, 1)] {
            pixels.fill_rect(x + dx, fy + dy, hx, 1, petal);
        }
        if big {
            for (dx, dy) in [(-hx, -1), (hx, -1), (-hx, 1), (hx, 1)] {
                pixels.blend_rect(x + dx, fy + dy, hx, 1, petal, 0.85);
            }
        }
    }
}

fn draw_petals(
    pixels: &mut PixelCanvas,
    colors: &Colors,
    horizon: i32,
    width: i32,
    ambient_t: f64,
    night: f64,
) {
    let alpha = 1.0 - night;
    if alpha < 0.05 {
        return;
    }
    let hx = pixels.horizontal_scale();
    let count = 11;
    for index in 0..count {
        let h1 = hash2(index, 83);
        let h2 = hash2(index, 89);
        let x = ((fraction(h1) * f64::from(width)
            + ambient_t * 4.0 * f64::from(hx)
            + (ambient_t * 1.3 + index as f64).sin() * 11.0 * f64::from(hx))
        .rem_euclid(f64::from(width))) as i32;
        let speed = 4.0 + fraction(h2) * 5.0;
        let y = ((fraction(h2) * f64::from(horizon) + ambient_t * speed)
            .rem_euclid(f64::from(horizon))) as i32;
        pixels.blend_rect(x, y, hx, 1, colors.petal, alpha);
        pixels.blend_rect(x + hx, y, hx, 1, colors.petal, alpha * 0.6);
        if index % 3 == 0 {
            pixels.blend_rect(x, y + 1, hx, 1, colors.petal, alpha * 0.5);
        }
    }
}

fn draw_fireflies(
    pixels: &mut PixelCanvas,
    colors: &Colors,
    horizon: i32,
    pixel_h: i32,
    width: i32,
    ambient_t: f64,
    night: f64,
) {
    if night < 0.06 {
        return;
    }
    let hx = pixels.horizontal_scale();
    let count = 12;
    let top = horizon + 2;
    let band = (pixel_h - top - 3).max(2);
    for index in 0..count {
        let h1 = hash2(index, 97);
        let h2 = hash2(index, 101);
        let margin = 4 * hx;
        let x = margin
            + (h1 % (width - margin * 2).max(1) as u32) as i32
            + ((ambient_t * 1.1 + index as f64).sin() * 3.0 * f64::from(hx)).round() as i32;
        let y = top
            + (h2 % band as u32) as i32
            + ((ambient_t * 1.7 + index as f64 * 0.7).cos() * 2.0).round() as i32;
        let pulse = 0.35 + 0.65 * (ambient_t * 2.1 + index as f64).sin().abs();
        let alpha = night * pulse;
        pixels.blend_rect(x, y, hx, 1, colors.firefly, alpha);
        pixels.blend_rect(x + hx, y, hx, 1, colors.firefly, alpha * 0.35);
        pixels.blend_rect(x, y - 1, hx, 1, colors.firefly, alpha * 0.3);
    }
}

fn draw_shadow(
    pixels: &mut PixelCanvas,
    colors: &Colors,
    metrics: Metrics,
    ground_y: i32,
    pet_t: f64,
    game: &Game,
    reduce_motion: bool,
) {
    let hop = if game.stage == Stage::Egg || !game.alive || reduce_motion {
        0.0
    } else {
        (pet_t * 2.0).sin().max(0.0) * 1.5 * f64::from(metrics.scale)
    };
    let rx = ((metrics.width as f64) * 0.30 * (1.0 - hop * 0.06)).round() as i32;
    let ry = (2 * metrics.scale).max(2);
    pixels.ellipse_blend(
        metrics.center_x,
        ground_y,
        rx.max(3 * metrics.hscale),
        ry,
        colors.shadow,
        0.34,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_pet(
    pixels: &mut PixelCanvas,
    sprite: &PetSprite,
    game: &Game,
    effect: Option<Effect>,
    anim: f64,
    pet_t: f64,
    metrics: Metrics,
    reduce_motion: bool,
) -> Metrics {
    let s = metrics.scale;
    let sf = f64::from(s);
    let hx = metrics.hscale;
    let sx = s * hx;
    let mut dx = 0.0_f64;
    let mut dy = 0.0_f64;
    let alive = game.alive;
    let waking_happy = alive
        && !game.asleep
        && effect.is_some_and(|effect| {
            matches!(
                effect.kind,
                EffectKind::Pet | EffectKind::Treat | EffectKind::Play
            ) && effect.age < effect.duration * 0.55
        });
    let hopping = alive
        && !game.asleep
        && effect.is_some_and(|effect| {
            matches!(
                effect.kind,
                EffectKind::Meal
                    | EffectKind::Treat
                    | EffectKind::Clean
                    | EffectKind::Medicine
                    | EffectKind::Train
                    | EffectKind::Pet
                    | EffectKind::Play
                    | EffectKind::Hatch
                    | EffectKind::Evolve
            )
        });

    if alive && game.stage != Stage::Egg {
        if game.asleep {
            dy = (pet_t * 1.2).sin() * 0.6 * sf;
        } else {
            dy = (pet_t * 2.0).sin() * 0.8 * sf;
            if game.mood() == "Happy" && effect.is_none() {
                dy -= (pet_t * 4.0).sin().abs() * 1.4 * sf;
            }
            if hopping && let Some(effect) = effect {
                let progress = (effect.age / effect.duration).clamp(0.0, 1.0);
                let height = match effect.kind {
                    EffectKind::Hatch | EffectKind::Evolve => 6.0,
                    EffectKind::Pet | EffectKind::Treat | EffectKind::Play => 4.0,
                    EffectKind::Train => 3.0,
                    EffectKind::Clean => 2.0,
                    EffectKind::Meal => 1.5,
                    EffectKind::Medicine => 1.0,
                };
                dy -= (progress * PI).sin().abs() * height * sf;
                match effect.kind {
                    EffectKind::Clean => dx += (progress * TAU * 2.0).sin() * 2.0 * sf,
                    EffectKind::Medicine | EffectKind::Train if !reduce_motion => {
                        dx += (progress * PI * 10.0).sin() * 0.8 * sf;
                    }
                    _ => {}
                }
            }
            if game.sick && !reduce_motion {
                dx += (pet_t * 17.0).sin() * 0.9 * sf;
                dy += 0.6;
            }
        }
    }

    let ox = (pixels.width() - metrics.width) / 2 + (dx * f64::from(hx)).round() as i32;
    let oy = metrics.base_top + dy.round() as i32;
    let egg_urgent = game.stage == Stage::Egg && game.age >= HATCH_CRACK_AGE;
    let egg_angle = if egg_urgent { 7.5 } else { 3.2 };
    let egg_amp = if egg_urgent { 0.26 } else { 0.11 };

    let closed = !alive || game.asleep || waking_happy || blinking(pet_t);
    let sick_tint = alive && game.sick && !game.asleep;
    let eyes = sprite.eye_clusters();
    let center_row = f64::from(sprite.height) * 0.5;

    for (art_y, row) in sprite.rows.iter().enumerate() {
        let row_shift = if game.stage == Stage::Egg {
            (((art_y as f64 - center_row) * egg_amp * (anim * egg_angle).sin()) * sf).round() as i32
        } else {
            0
        };
        for (art_x, ch) in row.chars().enumerate() {
            let mapped = if ch == 'e' || ch == 'w' { 'b' } else { ch };
            let Some(color) = map_pet_color(mapped, &sprite.palette, sick_tint) else {
                continue;
            };
            paint_art_pixel(
                pixels,
                ox + row_shift * hx + art_x as i32 * sx,
                oy + art_y as i32 * s,
                s,
                color,
            );
        }
    }

    if alive && !closed {
        for (art_y, row) in sprite.rows.iter().enumerate() {
            for (art_x, ch) in row.chars().enumerate() {
                let color = match ch {
                    'e' => sprite.palette.eye,
                    'w' => sprite.palette.eye_hi,
                    _ => continue,
                };
                paint_art_pixel(
                    pixels,
                    ox + art_x as i32 * sx,
                    oy + art_y as i32 * s,
                    s,
                    color,
                );
            }
        }
    } else {
        for eye in &eyes {
            for art_x in eye.min_x..=eye.max_x {
                paint_art_pixel(
                    pixels,
                    ox + art_x * sx,
                    oy + eye.max_y * s,
                    s,
                    sprite.palette.eye,
                );
            }
        }
    }

    if egg_urgent && alive {
        let crack = [(6, 5), (5, 6), (6, 7), (7, 8), (6, 9)];
        for (art_x, art_y) in crack {
            paint_art_pixel(
                pixels,
                ox + art_x * sx,
                oy + art_y * s,
                s,
                sprite.palette.outline,
            );
        }
    }

    if game.stage == Stage::Elder && alive {
        let cx = sprite.width / 2;
        for art_x in (cx - 3)..=(cx + 3) {
            paint_art_pixel(pixels, ox + art_x * sx, oy + 2 * s, s, sprite.palette.gold);
        }
        for art_x in [cx - 3, cx, cx + 3] {
            paint_art_pixel(pixels, ox + art_x * sx, oy + s, s, sprite.palette.gold);
        }
        paint_art_pixel(pixels, ox + cx * sx, oy + 2 * s, s, sprite.palette.gem);
    }

    Metrics {
        center_x: ox + metrics.width / 2,
        base_top: oy,
        width: metrics.width,
        height: metrics.height,
        scale: s,
        hscale: hx,
    }
}

fn map_pet_color(ch: char, palette: &super::sprites::Palette, sick: bool) -> Option<Rgb> {
    let color = match ch {
        'o' => palette.outline,
        'b' => palette.body,
        'l' => palette.light,
        'd' => palette.shade,
        'p' => palette.belly,
        'c' => palette.cheek,
        'a' => palette.accent,
        'h' => palette.accent_hi,
        'm' => palette.mouth,
        _ => return None,
    };
    if sick && ch != 'o' {
        Some(color.lerp(SICK_TINT, 0.30))
    } else {
        Some(color)
    }
}

fn paint_art_pixel(pixels: &mut PixelCanvas, x: i32, y: i32, scale: i32, color: Rgb) {
    let width = scale * pixels.horizontal_scale();
    pixels.fill_rect(x, y, width, scale, color);
}

fn blinking(t: f64) -> bool {
    let phase = (t + 0.7) % 4.3;
    phase > 4.12
}

fn draw_worn_gear(
    pixels: &mut PixelCanvas,
    game: &Game,
    pet: Metrics,
    ambient_t: f64,
    reduce_motion: bool,
) {
    let s = pet.scale;
    let sf = f64::from(s);
    let hxf = f64::from(pet.hscale);
    let icon_size = if pet.base_top < 8 * s { 5 } else { 7 };
    let bob = if reduce_motion {
        0
    } else {
        (ambient_t * 2.1).sin().mul_add(1.0 * sf, 0.0).round() as i32
    };
    let half_w = pet.width / 2;

    if let Some(item) = game.depot().worn_item(0) {
        let sway = if reduce_motion {
            0
        } else {
            (ambient_t * 0.8).cos().mul_add(1.5 * sf * hxf, 0.0).round() as i32
        };
        let cx = pet.center_x - half_w - (4.0 * sf * hxf).round() as i32 + sway;
        let cy = pet.base_top + (f64::from(pet.height) * 0.50) as i32 + bob;
        item_art::draw_icon_centered(pixels, &item.appearance, item.kind, cx, cy, icon_size, s);
        worn_sparkles(pixels, item, cx, cy, icon_size * s, ambient_t, 0.0);
    }
    if let Some(item) = game.depot().worn_item(1) {
        let icon_px = icon_size * s;
        let top = (pet.base_top - icon_px - s).max(2);
        let cx = pet.center_x;
        let cy = top + icon_px / 2;
        item_art::draw_icon_centered(pixels, &item.appearance, item.kind, cx, cy, icon_size, s);
        worn_sparkles(pixels, item, cx, cy, icon_size * s, ambient_t, 2.1);
    }
    if let Some(item) = game.depot().worn_item(2) {
        let sway = if reduce_motion {
            0
        } else {
            (ambient_t * 0.8 + PI)
                .cos()
                .mul_add(1.5 * sf * hxf, 0.0)
                .round() as i32
        };
        let cx = pet.center_x + half_w + (4.0 * sf * hxf).round() as i32 + sway;
        let cy = pet.base_top + (f64::from(pet.height) * 0.42) as i32 - bob;
        item_art::draw_icon_centered(pixels, &item.appearance, item.kind, cx, cy, icon_size, s);
        worn_sparkles(pixels, item, cx, cy, icon_size * s, ambient_t, 4.2);
    }
}

fn worn_sparkles(
    pixels: &mut PixelCanvas,
    item: &crate::game::items::Item,
    cx: i32,
    cy: i32,
    icon_px: i32,
    ambient_t: f64,
    phase: f64,
) {
    use crate::game::items::Rarity;
    if !matches!(item.rarity, Rarity::Epic | Rarity::Legendary) {
        return;
    }
    let color = item_art::rarity_color(item.rarity);
    let count = if item.rarity == Rarity::Legendary {
        5
    } else {
        3
    };
    for index in 0..count {
        let angle = ambient_t * 1.8 + phase + index as f64 * TAU / f64::from(count);
        let radius = f64::from(icon_px) * 0.62 + 1.5;
        let hx = f64::from(pixels.horizontal_scale());
        let x = cx + (angle.cos() * radius * hx).round() as i32;
        let y = cy + (angle.sin() * radius * 0.8).round() as i32;
        let twinkle = 0.5 + 0.5 * (ambient_t * 5.0 + index as f64 * 2.0 + phase).sin();
        pixels.sparkle(x, y, color, 1, 0.35 + 0.5 * twinkle);
    }
}

fn draw_fairy(pixels: &mut PixelCanvas, pet: Metrics, ambient_t: f64) {
    let sf = f64::from(pet.scale);
    let angle = ambient_t * 0.45 + 0.55;
    let fx = pet.center_x + (angle.cos() * f64::from(pet.width) * 0.95) as i32;
    let fy = pet.base_top
        + (f64::from(pet.height) * 0.28) as i32
        + (ambient_t * 1.9).sin().mul_add(3.0 * sf, 0.0) as i32
        - (angle.sin() * 3.0 * sf) as i32;
    let flap = if (ambient_t * 11.0).sin() > 0.0 {
        -1
    } else {
        1
    };
    let wing = Rgb::hex(0xFFC4E0);
    let core = Rgb::hex(0xFFF6C8);
    let hx = pixels.horizontal_scale();

    pixels.blend_rect(
        fx - 2 * pet.scale * hx,
        fy + flap * pet.scale,
        pet.scale * hx,
        1,
        wing,
        0.85,
    );
    pixels.blend_rect(
        fx + 2 * pet.scale * hx,
        fy + flap * pet.scale,
        pet.scale * hx,
        1,
        wing,
        0.85,
    );
    pixels.sparkle(fx, fy, GOLD, 2 * pet.scale, 0.65);
    pixels.fill_rect(fx, fy, pet.scale * hx, pet.scale, core);
}

fn draw_halo(pixels: &mut PixelCanvas, pet: Metrics, sprite: &PetSprite) {
    if pet.base_top < 5 * pet.scale {
        return;
    }
    let cy = pet.base_top - 3 * pet.scale;
    let rx = 5 * pet.scale * pet.hscale;
    let ry = (1.5 * f64::from(pet.scale)).round() as i32;
    for step in 0..20 {
        let angle = f64::from(step) / 20.0 * TAU;
        let x = pet.center_x + (angle.cos() * f64::from(rx)).round() as i32;
        let y = cy + (angle.sin() * f64::from(ry.max(1))).round() as i32;
        pixels.blend(x, y, sprite.palette.gold, 0.9);
    }
}

fn draw_effect(
    pixels: &mut PixelCanvas,
    kind: EffectKind,
    progress: f64,
    pet: Metrics,
    ambient_t: f64,
    _reduce_motion: bool,
) {
    let s = pet.scale;
    let sf = f64::from(s);
    let hxf = f64::from(pet.hscale);
    let px_w = s * pet.hscale;
    let fade = (1.0 - progress).clamp(0.0, 1.0);
    let cx = pet.center_x;

    match kind {
        EffectKind::Meal => {
            for index in 0..8 {
                let h1 = hash2(index, 201);
                let h2 = hash2(index, 203);
                let side = if index % 2 == 0 { -1.0 } else { 1.0 };
                let x = cx
                    + (side * (f64::from(pet.width) * 0.45 + progress * 16.0 * sf * hxf)
                        + (fraction(h1) - 0.5) * 8.0 * sf * hxf) as i32;
                let y = pet.base_top + (f64::from(pet.height) * 0.55) as i32
                    - ((progress * 13.0 - progress * progress * 8.0) * sf) as i32
                    + (fraction(h2) * 8.0 * sf) as i32;
                let color = match index % 3 {
                    0 => GOLD,
                    1 => COOKIE,
                    _ => WHITE,
                };
                if fade > 0.08 {
                    pixels.fill_rect(x, y, px_w, s, color);
                }
            }
        }
        EffectKind::Treat | EffectKind::Pet => {
            let count = if kind == EffectKind::Treat { 4 } else { 3 };
            for index in 0..count {
                let start = index as f64 * 0.09;
                if progress < start {
                    continue;
                }
                let local = ((progress - start) / (1.0 - start)).clamp(0.0, 1.0);
                let x = cx
                    + ((index as f64 - (count as f64 - 1.0) * 0.5) * f64::from(pet.width) * 0.30
                        + (ambient_t * 2.4 + index as f64).sin() * 4.0 * sf * hxf)
                        as i32;
                let y = pet.base_top + (f64::from(pet.height) * 0.15) as i32
                    - (local * (18.0 + index as f64 * 3.0) * sf) as i32;
                if local < 0.94 {
                    draw_heart(
                        pixels,
                        x,
                        y,
                        s,
                        if index % 2 == 0 { HEART } else { HEART_LIGHT },
                    );
                }
            }
            for index in 0..3 {
                let x = cx + ((index as f64 - 1.0) * f64::from(pet.width) * 0.62) as i32;
                let y = pet.base_top + (f64::from(pet.height) * 0.28) as i32
                    - (progress * 12.0 * sf) as i32;
                pixels.sparkle(x, y, GOLD, s, fade * 0.9);
            }
        }
        EffectKind::Clean => {
            for index in 0..10 {
                let h1 = hash2(index, 301);
                let h2 = hash2(index, 307);
                let side = fraction(h1) - 0.5;
                let x = cx + (side * f64::from(pet.width) * 1.3) as i32;
                let base = pet.base_top
                    + (f64::from(pet.height) * 0.8) as i32
                    + (fraction(h2) * f64::from(pet.height) * 0.25) as i32;
                let y = base - (progress * (18.0 + fraction(h2) * 16.0) * sf) as i32
                    + ((ambient_t * 4.0 + index as f64).sin() * 2.0 * sf) as i32;
                let radius = ((1.0 + fraction(h2) * 2.0) * sf).round() as i32;
                if fade > 0.06 {
                    draw_bubble_px(pixels, x, y, radius.max(1), progress * TAU + index as f64);
                }
            }
            for index in 0..4 {
                let x = cx + ((index as f64 - 1.5) * f64::from(pet.width) * 0.5) as i32;
                let y = pet.base_top + (f64::from(pet.height) * 0.3) as i32
                    - (progress * 10.0 * sf) as i32;
                pixels.sparkle(x, y, AQUA, s, fade);
            }
        }
        EffectKind::Medicine => {
            for index in 0..5 {
                let h1 = hash2(index, 401);
                let x = cx + ((fraction(h1) - 0.5) * f64::from(pet.width) * 1.1) as i32;
                let y = pet.base_top + (f64::from(pet.height) * 0.6) as i32
                    - (progress * (12.0 + index as f64 * 2.0) * sf) as i32;
                let color = if index % 2 == 0 { MINT } else { GOLD };
                pixels.sparkle(x, y, color, (1 + s / 2).min(2), fade * 0.95);
            }
        }
        EffectKind::Train => {
            for index in 0..5 {
                let angle = ambient_t * 3.2 + index as f64 * TAU / 5.0;
                let x = cx + (angle.cos() * f64::from(pet.width) * 0.75) as i32;
                let y = pet.base_top
                    + (f64::from(pet.height) * 0.42) as i32
                    + (angle.sin() * f64::from(pet.height) * 0.28) as i32
                    - (progress * 6.0 * sf) as i32;
                pixels.sparkle(x, y, GOLD, s, fade);
                pixels.sparkle(x, y, LAVENDER, (s - 1).max(1), fade * 0.6);
            }
        }
        EffectKind::Play => {
            let confetti = [HEART, GOLD, AQUA, LAVENDER, WHITE, HEART_LIGHT];
            for index in 0..20 {
                let h1 = hash2(index, 501);
                let h2 = hash2(index, 503);
                let x = cx
                    + ((fraction(h1) - 0.5) * f64::from(pet.width) * 2.1
                        + (progress * 7.0 + index as f64).sin() * 3.0 * sf * hxf)
                        as i32;
                let y = pet.base_top - (10.0 * sf) as i32
                    + (progress * (f64::from(pet.height) + 28.0 * sf)) as i32
                    + (fraction(h2) * 10.0 * sf) as i32;
                if progress < 0.97 {
                    let color = confetti[index as usize % confetti.len()];
                    pixels.fill_rect(x, y, px_w, s.max(1), color);
                }
            }
        }
        EffectKind::Hatch | EffectKind::Evolve => {
            let confetti = [HEART, GOLD, AQUA, LAVENDER, WHITE, HEART_LIGHT];
            let count = if kind == EffectKind::Evolve { 28 } else { 22 };
            for index in 0..count {
                let h1 = hash2(index, 601);
                let angle = index as f64 / count as f64 * TAU + 0.35;
                let speed = 12.0 + fraction(h1) * 22.0;
                let distance = progress.sqrt() * speed * sf;
                let x = cx + (angle.cos() * distance * hxf) as i32;
                let y = pet.base_top
                    + (f64::from(pet.height) * 0.5) as i32
                    + (angle.sin() * distance * 0.8) as i32
                    + (progress * progress * 8.0 * sf) as i32;
                if fade > 0.04 {
                    pixels.fill_rect(
                        x,
                        y,
                        px_w,
                        s.max(1),
                        confetti[index as usize % confetti.len()],
                    );
                }
            }
            for index in 0..6 {
                let angle = index as f64 / 6.0 * TAU + progress * 2.0;
                let distance = (10.0 + progress * f64::from(pet.width) * 0.9) * sf;
                let x = cx + (angle.cos() * distance * hxf) as i32;
                let y = pet.base_top
                    + (f64::from(pet.height) * 0.5) as i32
                    + (angle.sin() * distance * 0.65) as i32;
                pixels.sparkle(x, y, WHITE, s, fade);
            }
        }
    }
}

fn draw_heart(pixels: &mut PixelCanvas, cx: i32, cy: i32, scale: i32, color: Rgb) {
    const MASK: [&str; 4] = [".X.X.", "XXXXX", ".XXX.", "..X.."];
    let hx = pixels.horizontal_scale();
    let width = scale * hx;
    for (row, line) in MASK.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            if ch == 'X' {
                pixels.fill_rect(
                    cx + (col as i32 - 2) * width,
                    cy + row as i32 * scale,
                    width,
                    scale,
                    color,
                );
            }
        }
    }
}

fn draw_bubble_px(pixels: &mut PixelCanvas, cx: i32, cy: i32, radius: i32, phase: f64) {
    let hx = f64::from(pixels.horizontal_scale());
    for step in 0..14 {
        let angle = f64::from(step) / 14.0 * TAU + phase;
        let x = cx + (angle.cos() * f64::from(radius) * hx).round() as i32;
        let y = cy + (angle.sin() * f64::from(radius) * 0.85).round() as i32;
        pixels.blend(x, y, BUBBLE, 0.9);
    }
    pixels.blend(
        cx - (f64::from(radius) * hx / 2.0).round() as i32,
        cy - radius / 2,
        WHITE,
        0.9,
    );
}

fn fraction(hash: u32) -> f64 {
    f64::from(hash) / f64::from(u32::MAX)
}

fn wrap_text(text: &str, width: usize, max_lines: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let word_len = word.chars().count();
        let current_len = current.chars().count();
        let needed = if current.is_empty() {
            word_len
        } else {
            current_len + 1 + word_len
        };
        if needed <= width || current.is_empty() {
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(word);
        } else {
            lines.push(std::mem::take(&mut current));
            current.push_str(word);
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.len() > max_lines {
        lines.truncate(max_lines);
        if let Some(last) = lines.last_mut() {
            let keep = width.saturating_sub(3);
            let mut shortened: String = last.chars().take(keep).collect();
            shortened.push_str("...");
            *last = shortened;
        }
    }
    lines
}

fn draw_bubble(canvas: &mut Canvas, scene_top: i32, width: i32, pet: Metrics, text: &str) {
    let max_inner = (width - 8).clamp(16, 42) as usize;
    let lines = wrap_text(text, max_inner, 2);
    if lines.is_empty() {
        return;
    }
    let inner_w = lines
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(1)
        .max(1) as i32;
    let bubble_w = inner_w + 4;
    let bubble_h = lines.len() as i32 + 2;
    let pet_top_rel = (pet.base_top.max(0)) / 2;
    let top_rel = (pet_top_rel - lines.len() as i32 - 3).max(1);
    let bottom_rel = top_rel + bubble_h - 1;
    let tail_rel = bottom_rel + 1;
    let x = ((width - bubble_w) / 2).max(1);
    let y = scene_top + top_rel;

    let paper = PAPER.color();
    let ink = INK.color();
    let edge = BUBBLE_EDGE.color();
    canvas.fill_rect(x, y, bubble_w, bubble_h, ' ', ink, paper);
    let right = x + bubble_w - 1;
    let bottom = y + bubble_h - 1;
    canvas.paint(x, y, '╭', edge, paper, false);
    canvas.paint(right, y, '╮', edge, paper, false);
    canvas.paint(x, bottom, '╰', edge, paper, false);
    canvas.paint(right, bottom, '╯', edge, paper, false);
    for col in x + 1..right {
        canvas.paint(col, y, '─', edge, paper, false);
        canvas.paint(col, bottom, '─', edge, paper, false);
    }
    for row in y + 1..bottom {
        canvas.paint(x, row, '│', edge, paper, false);
        canvas.paint(right, row, '│', edge, paper, false);
    }
    for (index, line) in lines.iter().enumerate() {
        let text_x = x + 2 + (inner_w - line.chars().count() as i32) / 2;
        canvas.text_on(text_x, y + 1 + index as i32, line, ink, paper, false);
    }
    canvas.put(x + bubble_w / 2, scene_top + tail_rel, '▼', edge);
}

/// Default friendly line for the bubble when no event has been logged yet.
pub(crate) fn default_bubble(game: &Game) -> String {
    if !game.alive {
        return "I had a lovely time.".to_string();
    }
    if game.stage == Stage::Egg {
        return "Something is wiggling inside...".to_string();
    }
    if game.asleep {
        return "Zzz... sweet dreams...".to_string();
    }
    if game.sick {
        return "I don't feel so well...".to_string();
    }
    if game.satiety < 20.0 {
        return "My tummy is rumbling...".to_string();
    }
    if game.energy < 20.0 {
        return "So sleepy...".to_string();
    }
    if game.hygiene < 20.0 {
        return "I could use a bubble bath!".to_string();
    }
    if game.happiness < 25.0 {
        return "Will you play with me?".to_string();
    }
    if game.bond < 20.0 {
        return "Hi! I'm glad you're here!".to_string();
    }
    match game.mood() {
        "Happy" => "Today is a lovely day!".to_string(),
        "Tired" => "Maybe a little nap soon...".to_string(),
        _ => "What shall we do next?".to_string(),
    }
}

/// The pixel-art catching mini-game: a moonlit meadow, falling pixel treats,
/// and a smoothly gliding basket with a little catch flash.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_minigame_scene(
    canvas: &mut Canvas,
    graphics: &mut EngineGraphics,
    scene_top: i32,
    scene_rows: i32,
    mini: &MiniGame,
    anim: f64,
    color: bool,
    reduce_motion: bool,
) {
    let cell_w = canvas.width();
    let mode = graphics.mode();
    let night = 0.72;
    let colors = Colors::mix(night);
    let mut pixels = PixelCanvas::for_cells(mode, cell_w, scene_rows.max(1), colors.sky_top);
    let w = pixels.width();
    let pixel_h = pixels.height();
    let hscale = pixels.horizontal_scale();
    let ambient_t = anim * if reduce_motion { 0.25 } else { 1.0 };

    let horizon = ((f64::from(pixel_h) * 0.72).round() as i32).clamp(6, (pixel_h - 6).max(6));
    let ground_y = pixel_h - (pixel_h / 8).max(2);
    let scale = if pixel_h >= 60 && cell_w >= 100 { 2 } else { 1 };
    let sky = Sky {
        horizon,
        pixel_h,
        scale,
    };

    draw_sky(&mut pixels, &colors, &sky);
    draw_stars(&mut pixels, &colors, &sky, ambient_t, night);
    draw_celestial(&mut pixels, &colors, &sky, night);
    draw_clouds(&mut pixels, &colors, &sky, ambient_t, night);
    draw_hills(&mut pixels, &colors, &sky);
    draw_ground(&mut pixels, &colors, &sky);
    draw_flowers(&mut pixels, &colors, horizon, pixel_h, w, ambient_t);
    draw_fireflies(&mut pixels, &colors, horizon, pixel_h, w, ambient_t, night);

    let margin = if cell_w >= 100 {
        18
    } else if cell_w >= 70 {
        8
    } else {
        5
    } * hscale;
    let span = f64::from((w - margin * 2).max(1));
    let columns = (MINI_COLUMNS.max(2) - 1) as f64;
    let column_x =
        |col: f64| -> i32 { margin + (col.clamp(0.0, columns) / columns * span).round() as i32 };
    let top_y = (f64::from(pixel_h) * 0.12).round() as i32;
    let catch_y = (ground_y - 5 * scale).max(top_y + 12 * scale);

    for item in &mini.items {
        let px = column_x(item.col as f64);
        let progress = (item.y / MINI_ROWS).clamp(0.0, 1.0);
        let py = top_y + ((catch_y - top_y) as f64 * progress).round() as i32;
        let trail = item_color(item.kind);
        pixels.blend_rect(px, py - 2 * scale, hscale, 1, trail, 0.35);
        pixels.blend_rect(px, py - 4 * scale, hscale, 1, trail, 0.18);
        draw_mini_item(&mut pixels, item.kind, px, py, scale);
    }

    let basket_x = column_x(mini.visual_x);
    pixels.ellipse_blend(
        basket_x,
        ground_y,
        6 * scale * hscale,
        (2 * scale).max(2),
        colors.shadow,
        0.38,
    );
    draw_basket(&mut pixels, basket_x, ground_y - 6 * scale, scale);

    if let Some(kind) = mini.last_catch {
        let fade = (1.0 - mini.catch_age / 0.45).clamp(0.0, 1.0);
        if fade > 0.02 {
            let burst = match kind {
                ItemKind::Fruit => MINT,
                ItemKind::Star => GOLD,
                ItemKind::Rock => Rgb::hex(0xFF8FA8),
            };
            let cx = basket_x;
            let cy = catch_y - (8.0 * (1.0 - fade) * f64::from(scale)) as i32;
            pixels.sparkle(cx, cy, burst, 2 + scale, fade);
            for index in 0..4 {
                let angle = index as f64 / 4.0 * TAU + 0.4;
                let radius = (6.0 + (1.0 - fade) * 12.0) * f64::from(scale);
                pixels.fill_rect(
                    cx + (angle.cos() * radius * f64::from(hscale)) as i32,
                    cy + (angle.sin() * radius * 0.7) as i32,
                    scale * hscale,
                    scale,
                    burst,
                );
            }
        }
    }

    if color {
        graphics.render_2d(cell_w, scene_rows.max(1), &pixels.to_rgba());
        graphics.blit(canvas, 0, scene_top);
    } else {
        pixels.blit_mono(canvas, 0, scene_top);
    }
}

fn item_color(kind: ItemKind) -> Rgb {
    match kind {
        ItemKind::Fruit => Rgb::hex(0xFF7FA8),
        ItemKind::Star => Rgb::hex(0xFFD86B),
        ItemKind::Rock => Rgb::hex(0x9AA0B8),
    }
}

fn draw_mini_item(pixels: &mut PixelCanvas, kind: ItemKind, cx: i32, cy: i32, scale: i32) {
    const FRUIT: [&str; 5] = ["..g..", ".rrr.", "rrwrr", "rrrrr", ".rdd."];
    const STAR: [&str; 5] = ["..y..", ".yyy.", "yywyy", ".yhy.", ".y.y."];
    const ROCK: [&str; 5] = [".ggg.", "ggwgg", "ggggg", "gddgg", ".ddd."];
    let mask: &[&str] = match kind {
        ItemKind::Fruit => &FRUIT,
        ItemKind::Star => &STAR,
        ItemKind::Rock => &ROCK,
    };
    let hscale = pixels.horizontal_scale();
    let left = cx - 2 * scale * hscale;
    let top = cy - 2 * scale;
    for (row, line) in mask.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            let color = match (kind, ch) {
                (ItemKind::Fruit, 'g') => Rgb::hex(0x62C7B5),
                (ItemKind::Fruit, 'r') => Rgb::hex(0xFF7FA8),
                (ItemKind::Fruit, 'w') => Rgb::hex(0xFFD1E3),
                (ItemKind::Fruit, 'd') => Rgb::hex(0xD95886),
                (ItemKind::Star, 'y') => Rgb::hex(0xFFD86B),
                (ItemKind::Star, 'w') => Rgb::hex(0xFFF6D8),
                (ItemKind::Star, 'h') => Rgb::hex(0xFFF6D8),
                (ItemKind::Rock, 'g') => Rgb::hex(0x9AA0B8),
                (ItemKind::Rock, 'w') => Rgb::hex(0xD8DEEE),
                (ItemKind::Rock, 'd') => Rgb::hex(0x6E7594),
                _ => continue,
            };
            paint_art_pixel(
                pixels,
                left + col as i32 * scale * hscale,
                top + row as i32 * scale,
                scale,
                color,
            );
        }
    }
}

fn draw_basket(pixels: &mut PixelCanvas, cx: i32, top: i32, scale: i32) {
    const BASKET: [&str; 6] = [
        "...www...",
        "..wbbbw..",
        ".wbbbbbg.",
        "wbbbbbbgg",
        "wwwwwwwww",
        ".w.w.w.w.",
    ];
    let hscale = pixels.horizontal_scale();
    let left = cx - 4 * scale * hscale;
    for (row, line) in BASKET.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            let color = match ch {
                'w' => Rgb::hex(0xFFEED6),
                'b' => Rgb::hex(0xD99A6C),
                'g' => Rgb::hex(0xB8784C),
                _ => continue,
            };
            paint_art_pixel(
                pixels,
                left + col as i32 * scale * hscale,
                top + row as i32 * scale,
                scale,
                color,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapping_keeps_at_most_two_short_lines() {
        let lines = wrap_text(
            "Mochi loved the game! Score 12. Happiness is up, energy is down.",
            30,
            2,
        );
        assert!(lines.len() <= 2);
        assert!(lines.iter().all(|line| line.chars().count() <= 30));
    }

    #[test]
    fn wrapping_truncates_with_an_ellipsis_when_needed() {
        let text = "one two three four five six seven eight nine ten eleven twelve";
        let lines = wrap_text(text, 12, 2);
        assert_eq!(lines.len(), 2);
        assert!(lines[1].ends_with("..."));
        assert!(lines[1].chars().count() <= 12);
    }

    #[test]
    fn default_bubble_matches_the_pet_state() {
        let mut game = Game::new("Mochi", 1, 1);
        assert!(default_bubble(&game).contains("wiggling"));
        game.stage = Stage::Child;
        game.satiety = 10.0;
        assert!(default_bubble(&game).contains("tummy"));
        game.satiety = 80.0;
        game.asleep = true;
        assert!(default_bubble(&game).contains("Zzz"));
    }
}
