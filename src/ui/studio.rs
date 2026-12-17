//! Interactive 3D companion studio rendered through the shell game engine.

use crate::engine::{Mesh, PixelMode, Rgb as EngineRgb, Vec3, Viewport};
use crate::game::{Game, Species, Stage};

use super::pixel::Rgb as PixelRgb;
use super::sprites::{Palette, sprite_for};
use super::{BAR_BG, BAR_BG_ALT, BAR_GOLD, BAR_INK, BAR_MUTED, Canvas, DARK_BG};

const STUDIO_DAY_BG: EngineRgb = EngineRgb::hex(0x352A5C);
const STUDIO_NIGHT_BG: EngineRgb = EngineRgb::hex(0x120F2B);
const PEDESTAL_LOW: EngineRgb = EngineRgb::hex(0x2A2148);
const PEDESTAL_TOP: EngineRgb = EngineRgb::hex(0x4A3A78);
const PEDESTAL_RIM: EngineRgb = EngineRgb::hex(0xFFD86B);

pub(crate) fn draw_studio(canvas: &mut Canvas, app: &crate::app::App, _color: bool) {
    let width = canvas.width();
    let height = canvas.height();
    canvas.fill_rect(0, 0, width, height, ' ', BAR_INK, DARK_BG);
    let view_height = (height - 2).max(1);
    let background = STUDIO_DAY_BG.lerp(STUDIO_NIGHT_BG, app.night as f32);
    let mesh = companion_mesh(app.game(), app.anim_time);

    let backend_label = {
        let mut guard = app.studio.viewport.borrow_mut();
        let viewport =
            guard.get_or_insert_with(|| Viewport::new(width, view_height, PixelMode::Quadrant));
        viewport.resize(width, view_height, PixelMode::Quadrant);
        viewport.render(&mesh, &app.studio.camera, background);
        let label = viewport.backend().short_label();
        viewport.blit(canvas, 0, 1);
        label
    };

    draw_header(canvas, app, width, &backend_label);
    draw_hint(canvas, width, height);
}

fn draw_header(canvas: &mut Canvas, app: &crate::app::App, width: i32, backend: &str) {
    canvas.fill_rect(0, 0, width, 1, ' ', BAR_GOLD, BAR_BG);
    canvas.text_on(1, 0, "✦ HATCHWICK · 3D STUDIO", BAR_GOLD, BAR_BG, true);
    let badge = if width >= 84 {
        format!("{} · {}", app.game.name, backend)
    } else {
        backend.to_string()
    };
    let max_chars = (width - 28).max(8) as usize;
    let badge = clipped(&badge, max_chars);
    let x = (width - 1 - badge.chars().count() as i32).max(2);
    canvas.text_on(x, 0, &badge, BAR_MUTED, BAR_BG, false);
}

fn draw_hint(canvas: &mut Canvas, width: i32, height: i32) {
    let y = height - 1;
    canvas.fill_rect(0, y, width, 1, ' ', BAR_MUTED, BAR_BG_ALT);
    let hint = if width >= 76 {
        "[Mouse drag] Rotate  [Wheel] Zoom  [R] Reset  [Arrows] Orbit  [V] Back"
    } else {
        "Drag rotate · Wheel zoom · R reset · V back"
    };
    canvas.center_on(0, width, y, hint, BAR_INK, BAR_BG_ALT, false);
}

fn clipped(text: &str, max_chars: usize) -> String {
    let count = text.chars().count();
    if count <= max_chars {
        return text.to_string();
    }
    if max_chars <= 3 {
        return text.chars().take(max_chars).collect();
    }
    let mut out: String = text.chars().take(max_chars - 3).collect();
    out.push_str("...");
    out
}

#[derive(Clone, Copy)]
struct PetColors {
    body: EngineRgb,
    shade: EngineRgb,
    belly: EngineRgb,
    cheek: EngineRgb,
    eye: EngineRgb,
    eye_hi: EngineRgb,
    accent: EngineRgb,
    accent_hi: EngineRgb,
    mouth: EngineRgb,
    gold: EngineRgb,
}

impl PetColors {
    fn from_palette(palette: &Palette) -> Self {
        Self {
            body: convert(palette.body),
            shade: convert(palette.shade),
            belly: convert(palette.belly),
            cheek: convert(palette.cheek),
            eye: convert(palette.eye),
            eye_hi: convert(palette.eye_hi),
            accent: convert(palette.accent),
            accent_hi: convert(palette.accent_hi),
            mouth: convert(palette.mouth),
            gold: convert(palette.gold),
        }
    }
}

fn convert(color: PixelRgb) -> EngineRgb {
    EngineRgb::new(color.r, color.g, color.b)
}

pub(crate) fn companion_mesh(game: &Game, time: f64) -> Mesh {
    let sprite = sprite_for(game);
    let colors = PetColors::from_palette(&sprite.palette);
    let mut mesh = Mesh::new();

    // Pedestal and a warm gold rim.
    mesh.merge(&Mesh::cylinder(
        Vec3::new(0.0, -0.14, 0.0),
        1.18,
        0.18,
        PEDESTAL_LOW,
        40,
    ));
    mesh.merge(&Mesh::cylinder(
        Vec3::new(0.0, -0.02, 0.0),
        1.05,
        0.08,
        PEDESTAL_TOP,
        40,
    ));
    mesh.merge(&Mesh::cylinder(
        Vec3::new(0.0, 0.015, 0.0),
        1.09,
        0.025,
        PEDESTAL_RIM,
        40,
    ));

    let bob = (time * 2.1).sin() as f32 * 0.025;
    if game.stage == Stage::Egg {
        build_egg(&mut mesh, &colors, bob);
    } else {
        let scale = stage_scale(game.stage);
        build_creature(&mut mesh, &colors, game.stage, game.species, scale, bob);
    }
    mesh
}

fn stage_scale(stage: Stage) -> f32 {
    match stage {
        Stage::Egg => 1.0,
        Stage::Baby => 0.84,
        Stage::Child => 0.92,
        Stage::Teen => 1.0,
        Stage::Adult => 1.06,
        Stage::Elder => 1.08,
    }
}

fn build_egg(mesh: &mut Mesh, colors: &PetColors, bob: f32) {
    let center = Vec3::new(0.0, 0.84 + bob, 0.0);
    mesh.merge(&Mesh::sphere(
        center,
        Vec3::new(0.64, 0.86, 0.64),
        colors.body,
        32,
        20,
    ));
    mesh.merge(&Mesh::sphere(
        Vec3::new(0.0, 0.62 + bob, 0.16),
        Vec3::new(0.47, 0.55, 0.49),
        colors.belly,
        24,
        16,
    ));
    let spots = [
        (Vec3::new(0.30, 1.22 + bob, 0.43), 0.14, colors.accent),
        (Vec3::new(-0.34, 0.97 + bob, 0.45), 0.12, colors.accent_hi),
        (Vec3::new(0.18, 0.52 + bob, 0.58), 0.10, colors.accent),
        (Vec3::new(-0.24, 1.46 + bob, 0.26), 0.08, colors.accent_hi),
        (Vec3::new(0.50, 0.82 + bob, 0.16), 0.08, colors.accent_hi),
    ];
    for (position, radius, color) in spots {
        mesh.merge(&Mesh::sphere(
            position,
            Vec3::new(radius, radius * 0.9, radius * 0.55),
            color,
            16,
            10,
        ));
    }
}

fn build_creature(
    mesh: &mut Mesh,
    colors: &PetColors,
    stage: Stage,
    species: Species,
    s: f32,
    bob: f32,
) {
    let up = bob;
    // Feet stay planted on the pedestal while the body breathes.
    for side in [-1.0_f32, 1.0] {
        mesh.merge(&Mesh::sphere(
            Vec3::new(side * 0.25 * s, 0.12, 0.20 * s),
            Vec3::new(0.22 * s, 0.12 * s, 0.28 * s),
            colors.shade,
            20,
            12,
        ));
    }
    // Tail.
    mesh.merge(&Mesh::sphere(
        Vec3::new(0.0, 0.58 * s + up, -0.46 * s),
        Vec3::new(0.19 * s, 0.19 * s, 0.22 * s),
        colors.accent,
        18,
        12,
    ));
    // Body and belly.
    mesh.merge(&Mesh::sphere(
        Vec3::new(0.0, 0.68 * s + up, 0.0),
        Vec3::new(0.50 * s, 0.56 * s, 0.44 * s),
        colors.body,
        28,
        18,
    ));
    mesh.merge(&Mesh::sphere(
        Vec3::new(0.0, 0.64 * s + up, 0.25 * s),
        Vec3::new(0.33 * s, 0.39 * s, 0.28 * s),
        colors.belly,
        22,
        14,
    ));
    // Arms.
    for side in [-1.0_f32, 1.0] {
        mesh.merge(&Mesh::sphere(
            Vec3::new(side * 0.52 * s, 0.78 * s + up, 0.06 * s),
            Vec3::new(0.14 * s, 0.25 * s, 0.16 * s),
            colors.body,
            18,
            12,
        ));
    }
    // Head.
    let head = Vec3::new(0.0, 1.42 * s + up, 0.0);
    mesh.merge(&Mesh::sphere(
        head,
        Vec3::new(0.58 * s, 0.53 * s, 0.52 * s),
        colors.body,
        30,
        20,
    ));
    // Ears.
    for side in [-1.0_f32, 1.0] {
        mesh.merge(&Mesh::cone(
            Vec3::new(side * 0.40 * s, 1.80 * s + up, -0.02 * s),
            0.18 * s,
            0.50 * s,
            colors.accent,
            20,
        ));
        mesh.merge(&Mesh::sphere(
            Vec3::new(side * 0.40 * s, 1.87 * s + up, 0.07 * s),
            Vec3::new(0.075 * s, 0.16 * s, 0.06 * s),
            colors.accent_hi,
            14,
            8,
        ));
    }
    // Face: eyes, highlights, cheeks, nose.
    for side in [-1.0_f32, 1.0] {
        let eye = Vec3::new(side * 0.23 * s, 1.47 * s + up, 0.45 * s);
        mesh.merge(&Mesh::sphere(
            eye,
            Vec3::new(0.105 * s, 0.14 * s, 0.09 * s),
            colors.eye,
            18,
            12,
        ));
        mesh.merge(&Mesh::sphere(
            eye + Vec3::new(0.035 * s, 0.045 * s, 0.07 * s),
            Vec3::new(0.038 * s, 0.045 * s, 0.03 * s),
            colors.eye_hi,
            12,
            8,
        ));
        mesh.merge(&Mesh::sphere(
            Vec3::new(side * 0.40 * s, 1.30 * s + up, 0.39 * s),
            Vec3::new(0.11 * s, 0.075 * s, 0.06 * s),
            colors.cheek,
            14,
            8,
        ));
    }
    mesh.merge(&Mesh::sphere(
        Vec3::new(0.0, 1.36 * s + up, 0.54 * s),
        Vec3::new(0.05 * s, 0.042 * s, 0.04 * s),
        colors.mouth,
        12,
        8,
    ));

    if matches!(stage, Stage::Adult | Stage::Elder) {
        add_species_crown(mesh, colors, species, s, up);
    }
}

fn add_species_crown(mesh: &mut Mesh, colors: &PetColors, species: Species, s: f32, up: f32) {
    let top = 1.92 * s + up;
    match species {
        Species::Spark => {
            mesh.merge(&Mesh::cone(
                Vec3::new(0.0, top, 0.0),
                0.24 * s,
                0.62 * s,
                colors.gold,
                20,
            ));
            for side in [-1.0_f32, 1.0] {
                mesh.merge(&Mesh::cone(
                    Vec3::new(side * 0.28 * s, top - 0.04 * s, 0.0),
                    0.13 * s,
                    0.34 * s,
                    colors.accent,
                    16,
                ));
            }
        }
        Species::Dewdrop => {
            mesh.merge(&Mesh::cylinder(
                Vec3::new(0.0, top + 0.08 * s, 0.0),
                0.045 * s,
                0.22 * s,
                colors.accent,
                12,
            ));
            for side in [-1.0_f32, 1.0] {
                mesh.merge(&Mesh::sphere(
                    Vec3::new(side * 0.20 * s, top + 0.24 * s, 0.0),
                    Vec3::new(0.22 * s, 0.075 * s, 0.06 * s),
                    colors.accent_hi,
                    18,
                    10,
                ));
            }
        }
        _ => {
            for (x, height, color) in [
                (-0.28 * s, 0.34 * s, colors.accent),
                (0.0, 0.54 * s, colors.accent_hi),
                (0.28 * s, 0.34 * s, colors.accent),
            ] {
                mesh.merge(&Mesh::cone(
                    Vec3::new(x, top - 0.04 * s, 0.0),
                    0.13 * s,
                    height,
                    color,
                    16,
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Game;

    #[test]
    fn mesh_builds_for_every_stage_and_adult_species() {
        let mut game = Game::new("Mochi", 1, 9);
        for (stage, species) in [
            (Stage::Egg, Species::None),
            (Stage::Baby, Species::None),
            (Stage::Child, Species::None),
            (Stage::Teen, Species::None),
            (Stage::Adult, Species::Spark),
            (Stage::Adult, Species::Dewdrop),
            (Stage::Adult, Species::Pebble),
            (Stage::Elder, Species::Spark),
        ] {
            game.stage = stage;
            game.species = species;
            let mesh = companion_mesh(&game, 0.0);
            assert!(!mesh.is_empty(), "missing mesh for {stage:?} {species:?}");
            assert!(mesh.triangle_count() > 100);
        }
    }
}
