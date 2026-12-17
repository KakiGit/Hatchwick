mod battle;
mod canvas;
mod depot;
mod item_art;
mod pixel;
mod scene;
mod sprites;
mod studio;

pub use canvas::{Canvas, Cell};

use std::env;
use std::fmt::Write as _;

use crossterm::style::Color as C;

use crate::app::{App, Mode};
use crate::engine::{EngineGraphics, PixelMode, colors_enabled as engine_colors_enabled};
use crate::game::{DeathCause, Game, MiniGame, Species, Stage, format_age};

pub const MIN_WIDTH: i32 = 50;
pub const MIN_HEIGHT: i32 = 13;

const fn rgb(hex: u32) -> C {
    C::Rgb {
        r: ((hex >> 16) & 0xff) as u8,
        g: ((hex >> 8) & 0xff) as u8,
        b: (hex & 0xff) as u8,
    }
}

const BAR_BG: C = rgb(0x241B38);
const BAR_BG_ALT: C = rgb(0x30244A);
const BAR_INK: C = rgb(0xFFF4E6);
const BAR_MUTED: C = rgb(0xB9AED6);
const BAR_ACCENT: C = rgb(0xFFB7D5);
const BAR_GOLD: C = rgb(0xFFD86B);
const BAR_ALERT: C = rgb(0xFF8FA3);
const PAPER: C = rgb(0xFFF8EB);
const INK: C = rgb(0x4A3B5C);
const EDGE: C = rgb(0xFF8FB3);
const DARK_BG: C = rgb(0x201832);
const DARK_RULE: C = rgb(0x473A6B);

const HELP_ROWS: &[(&str, bool)] = &[
    ("CARE", true),
    (
        " [1] Meal       restores satiety, adds a little weight",
        false,
    ),
    (
        " [2] Treat      boosts happiness, hurts health and weight",
        false,
    ),
    (
        " [3] Play       catching mini-game; needs Child+, energy and health",
        false,
    ),
    (" [4] Clean      restores hygiene", false),
    (
        " [5] Sleep      toggles sleep; energy recovers while asleep",
        false,
    ),
    (
        " [6] Medicine   treats illness; serious illness needs two doses",
        false,
    ),
    (
        " [7] Train      raises discipline; needs Child+, energy, health",
        false,
    ),
    (" [8] Pet        raises bond and a little happiness", false),
    (
        " [B] Battle Delve  [D] Depot  [E] Wear  [V] 3D Studio",
        false,
    ),
    ("LIFE", true),
    (
        " Egg 1m > Baby 10m > Child 1h > Teen 4h > Adult 24h > Elder 48h",
        false,
    ),
    (
        " Neglect causes illness and care mistakes. Training and mistakes",
        false,
    ),
    (
        " choose an adult form: Spark, Dewdrop or Pebble. While away,",
        false,
    ),
    (
        " needs decay at half speed for 8h, then pause; age keeps moving.",
        false,
    ),
    (
        " Neglect cannot kill while away, but old age can still arrive.",
        false,
    ),
    ("SAVES", true),
    (
        " Actions save automatically. [S] saves now. [Q] quits.",
        false,
    ),
];

const COMPACT_HELP_ROWS: &[(&str, bool)] = &[
    ("CARE", true),
    (" 1 Meal  2 Treat  3 Play  4 Clean", false),
    (" 5 Sleep  6 Medicine  7 Train  8 Pet", false),
    (" [B] Battle  [D] Depot  [E] Wear  [V] 3D", false),
    ("LIFE", true),
    (" Egg>Baby>Child>Teen>Adult>Elder (48h)", false),
    (" Neglect causes illness and care mistakes.", false),
    (" Adult forms: Spark, Dewdrop or Pebble.", false),
    ("SAVES", true),
    (" Autosave; [S] saves, [Q] quits.", false),
];

const ACTIONS: [(&str, &str, &str, C); 8] = [
    ("1", "▲", "Meal", rgb(0xFFC9B5)),
    ("2", "★", "Treat", rgb(0xFF9EC4)),
    ("3", "♪", "Play", rgb(0xCDB4F6)),
    ("4", "✿", "Clean", rgb(0xA8E6CF)),
    ("5", "☾", "Sleep", rgb(0xA8C8FF)),
    ("6", "+", "Med", rgb(0x8FE3D1)),
    ("7", "↑", "Train", rgb(0xFFE7A3)),
    ("8", "♥", "Pet", rgb(0xFFD1E3)),
];

pub fn render(app: &App, width: u16, height: u16) -> Canvas {
    render_with_mode(app, width, height, PixelMode::Quadrant)
}

/// Deterministic software-rendered preview (used by tests and capture tools).
pub fn render_with_mode(app: &App, width: u16, height: u16, mode: PixelMode) -> Canvas {
    let mut canvas = Canvas::new(width, height);
    if !colors_enabled() {
        canvas = canvas.without_color();
    }
    let mut graphics = EngineGraphics::headless(mode);
    render_into(app, &mut canvas, &mut graphics);
    canvas
}

/// Draw the game into an engine-owned canvas using the engine's shared
/// backend and resolution mode.
pub fn render_into(app: &App, canvas: &mut Canvas, graphics: &mut EngineGraphics) {
    if canvas.width() < MIN_WIDTH || canvas.height() < MIN_HEIGHT {
        draw_too_small(canvas);
        return;
    }
    let color = colors_enabled();

    match app.mode() {
        Mode::NameEntry => draw_name_entry(canvas, app, color, graphics),
        Mode::Active => draw_main(canvas, app, color, graphics),
        Mode::Help => draw_help(canvas),
        Mode::ConfirmQuit => {
            draw_below_confirm(canvas, app, color, graphics);
            draw_confirm(canvas, app);
        }
        Mode::MiniGame => draw_mini(canvas, app, color, graphics),
        Mode::ConfirmBattle => {
            draw_main(canvas, app, color, graphics);
            draw_battle_confirm(canvas);
        }
        Mode::Depot => depot::draw_depot(canvas, app, graphics.mode()),
        Mode::Battle => battle::draw_battle(canvas, app, color, graphics),
        Mode::Recover => draw_recover(canvas, app),
        Mode::Dead => draw_dead(canvas, app, color, graphics),
        Mode::Studio => studio::draw_studio(canvas, app, color, graphics),
    }
}

fn colors_enabled() -> bool {
    engine_colors_enabled()
}

fn reduced_motion() -> bool {
    [
        "HATCHWICK_REDUCED_MOTION",
        "POCKET_PET_REDUCED_MOTION",
        "NO_MOTION",
    ]
    .iter()
    .any(|name| env::var_os(name).is_some_and(|value| !value.is_empty()))
}

fn compact_layout(canvas: &Canvas) -> bool {
    canvas.width() < 64 || canvas.height() < 15
}

fn draw_below_confirm(canvas: &mut Canvas, app: &App, color: bool, graphics: &mut EngineGraphics) {
    match app.confirm_return {
        Mode::NameEntry => draw_name_entry(canvas, app, color, graphics),
        Mode::Dead => draw_dead(canvas, app, color, graphics),
        Mode::Recover => draw_recover(canvas, app),
        Mode::Help => draw_help(canvas),
        Mode::ConfirmBattle => draw_main(canvas, app, color, graphics),
        Mode::Studio => studio::draw_studio(canvas, app, color, graphics),
        _ => draw_main(canvas, app, color, graphics),
    }
}

fn draw_too_small(canvas: &mut Canvas) {
    let (w, h) = (canvas.width(), canvas.height());
    let y = (h / 2).saturating_sub(2);
    canvas.center(0, w, y, "Terminal too small", C::Yellow, true);
    canvas.center(
        0,
        w,
        y + 2,
        &format!("Need at least {MIN_WIDTH} x {MIN_HEIGHT} cells."),
        C::Reset,
        false,
    );
    canvas.center(
        0,
        w,
        y + 3,
        &format!("Current: {w} x {h}."),
        C::DarkGrey,
        false,
    );
}

fn stage_index(stage: Stage) -> usize {
    match stage {
        Stage::Egg => 0,
        Stage::Baby => 1,
        Stage::Child => 2,
        Stage::Teen => 3,
        Stage::Adult => 4,
        Stage::Elder => 5,
    }
}

fn header_stage(game: &Game) -> String {
    let adult = matches!(game.stage, Stage::Adult | Stage::Elder);
    if adult && game.species != Species::None {
        format!("{} {}", game.species.label(), game.stage.label())
    } else {
        game.stage.label().to_string()
    }
}

fn needs_attention(game: &Game) -> bool {
    game.alive
        && !game.asleep
        && (game.sick
            || game.satiety < 20.0
            || game.happiness < 20.0
            || game.energy < 20.0
            || game.hygiene < 20.0
            || game.health < 25.0)
}

fn overlay_color(bg: C) -> C {
    match bg {
        C::Rgb { r, g, b } => {
            let luminance =
                (0.2126 * f64::from(r) + 0.7152 * f64::from(g) + 0.0722 * f64::from(b)) / 255.0;
            if luminance > 0.56 { INK } else { BAR_INK }
        }
        _ => C::Reset,
    }
}

/// Write text directly over a scene row, keeping each cell's background so the
/// sky/pet pixel underneath still shows around the glyphs.
fn draw_overlay_text(canvas: &mut Canvas, x: i32, y: i32, text: &str, bold: bool) {
    for (index, ch) in text.chars().enumerate() {
        let cx = x + index as i32;
        let Some(cell) = canvas.get(cx, y) else {
            continue;
        };
        let bg = cell.bg;
        let fg = overlay_color(bg);
        canvas.paint(cx, y, ch, fg, bg, bold);
    }
}

fn draw_overlay_center(canvas: &mut Canvas, y: i32, text: &str, bold: bool) {
    let x = ((canvas.width() - text.chars().count() as i32) / 2).max(1);
    draw_overlay_text(canvas, x, y, text, bold);
}

fn draw_status_overlay(canvas: &mut Canvas, app: &App, compact: bool) {
    let w = canvas.width();
    if compact && let Some(message) = app.recent_message() {
        let text = clipped(message, (w - 2).max(1) as usize);
        draw_overlay_center(canvas, 1, &text, true);
        return;
    }

    let game = app.game();
    let spaced = w >= 64;
    let pips: Vec<&str> = (0..6)
        .map(|index| {
            if index <= stage_index(game.stage) {
                "●"
            } else {
                "○"
            }
        })
        .collect();
    let hearts_count = (game.bond / 20.0).round().clamp(0.0, 5.0) as usize;
    let hearts: Vec<&str> = (0..5)
        .map(|index| if index < hearts_count { "♥" } else { "♡" })
        .collect();
    let pips = pips.join(if spaced { " " } else { "" });
    let hearts = hearts.join("");
    let center = format!("{pips} {hearts}");
    let center_w = center.chars().count() as i32;
    let center_x = ((w - center_w) / 2).max(1);

    let stage = header_stage(game);
    let left = format!("✦ {} · {}", game.name, stage);
    let left_max = (center_x - 4).max(8) as usize;
    let left = clipped(&left, left_max);
    draw_overlay_text(canvas, 1, 1, &left, true);

    let day = if app.night > 0.5 || !game.alive {
        "☾"
    } else {
        "☀"
    };
    let right = if w >= 60 {
        format!("{day} Gen {}", game.generation)
    } else {
        format!("{day} G{}", game.generation)
    };
    let right_w = right.chars().count() as i32;
    let right_x = (w - 1 - right_w).max(1);
    draw_overlay_text(canvas, right_x, 1, &right, true);
    draw_overlay_text(canvas, center_x, 1, &center, false);
    if needs_attention(game) {
        draw_overlay_text(canvas, center_x - 2, 1, "!", true);
    }
}

fn draw_action_row(canvas: &mut Canvas, y: i32, actions: &[(&str, &str, &str, C)]) {
    let w = canvas.width();
    let count = actions.len() as i32;
    for (index, (key, icon, label, color)) in actions.iter().enumerate() {
        let x0 = index as i32 * w / count;
        let x1 = (index as i32 + 1) * w / count;
        let width = (x1 - x0).max(1);
        canvas.fill_rect(x0, y, width, 1, ' ', INK, *color);
        let text = clipped(&format!("{key} {icon} {label}"), width as usize);
        let tx = x0 + ((width - text.chars().count() as i32) / 2).max(0);
        canvas.text_on(tx, y, &text, INK, *color, true);
    }
}

fn draw_hint_bar(canvas: &mut Canvas, y: i32, left: &str, message: &str) {
    let w = canvas.width();
    canvas.fill_rect(0, y, w, 1, ' ', BAR_INK, BAR_BG_ALT);
    let left_w = left.chars().count() as i32;
    canvas.text_on(1, y, left, BAR_MUTED, BAR_BG_ALT, false);
    let msg_x = 1 + left_w + 3;
    let available = (w - 1 - msg_x).max(0) as usize;
    if available >= 4 && !message.is_empty() {
        let text = clipped(message, available);
        canvas.text_on(msg_x, y, &text, BAR_INK, BAR_BG_ALT, false);
    }
}

fn draw_footer_line(canvas: &mut Canvas, y: i32, text: &str, fg: C, bold: bool) {
    let w = canvas.width();
    canvas.fill_rect(0, y, w, 1, ' ', fg, BAR_BG_ALT);
    canvas.center_on(0, w, y, text, fg, BAR_BG_ALT, bold);
}

fn draw_panel(canvas: &mut Canvas, x: i32, y: i32, width: i32, height: i32, bg: C, edge: C) {
    if width < 2 || height < 2 {
        return;
    }
    canvas.fill_rect(x, y, width, height, ' ', INK, bg);
    let right = x + width - 1;
    let bottom = y + height - 1;
    for col in x + 1..right {
        canvas.paint(col, y, '─', edge, bg, false);
        canvas.paint(col, bottom, '─', edge, bg, false);
    }
    for row in y + 1..bottom {
        canvas.paint(x, row, '│', edge, bg, false);
        canvas.paint(right, row, '│', edge, bg, false);
    }
    for (col, row, ch) in [
        (x, y, '╭'),
        (right, y, '╮'),
        (x, bottom, '╰'),
        (right, bottom, '╯'),
    ] {
        canvas.paint(col, row, ch, edge, bg, false);
    }
}

fn draw_main(canvas: &mut Canvas, app: &App, color: bool, graphics: &mut EngineGraphics) {
    let compact = compact_layout(canvas);
    let height = canvas.height();
    let (scene_rows, bottom_row, hint_row) = if compact {
        (height - 2, height - 1, None)
    } else {
        (height - 3, height - 2, Some(height - 1))
    };
    let game = app.game();
    let bubble = scene::default_bubble(game);
    scene::draw_scene(
        canvas,
        graphics,
        1,
        scene_rows,
        game,
        app.anim_time,
        app.night,
        app.effect,
        Some(&bubble),
        color,
        reduced_motion(),
    );
    draw_status_overlay(canvas, app, compact);
    draw_action_row(canvas, 0, &ACTIONS[..4]);
    draw_action_row(canvas, bottom_row, &ACTIONS[4..]);
    if let Some(y) = hint_row {
        let message = app
            .messages()
            .back()
            .map(String::as_str)
            .unwrap_or_else(|| context_hint(game));
        draw_hint_bar(
            canvas,
            y,
            "[H] Help [B] Battle [D] Depot [V] 3D [S] Save [Q] Quit",
            message,
        );
    }
}

fn context_hint(game: &Game) -> &'static str {
    if !game.alive {
        "This pet has passed on."
    } else if game.stage == Stage::Egg {
        "Your egg is warming. Hatches soon!"
    } else if game.asleep {
        "Asleep. Press [5] to wake."
    } else if game.sick {
        "Sick. Press [6] for medicine."
    } else if game.energy < 20.0 {
        "Tired. Press [5] to let it sleep."
    } else if game.satiety < 20.0 {
        "Hungry. Press [1] for a meal."
    } else if game.hygiene < 20.0 {
        "Dirty. Press [4] to clean up."
    } else {
        "Actions explain themselves if blocked."
    }
}

fn draw_name_entry(canvas: &mut Canvas, app: &App, color: bool, graphics: &mut EngineGraphics) {
    let compact = canvas.width() < 72 || canvas.height() < 20;
    if compact {
        draw_name_entry_compact(canvas, app, color, graphics);
    } else {
        draw_name_entry_full(canvas, app, color, graphics);
    }
}

fn draw_name_entry_full(
    canvas: &mut Canvas,
    app: &App,
    color: bool,
    graphics: &mut EngineGraphics,
) {
    let w = canvas.width();
    let height = canvas.height();
    scene::draw_scene(
        canvas,
        graphics,
        1,
        height - 2,
        &app.game,
        app.anim_time,
        0.0,
        None,
        None,
        color,
        reduced_motion(),
    );
    canvas.fill_rect(0, 0, w, 1, ' ', BAR_GOLD, BAR_BG);
    canvas.text_on(1, 0, "✦ HATCHWICK", BAR_GOLD, BAR_BG, true);
    canvas.center_on(
        0,
        w,
        0,
        "A little friend is on the way",
        BAR_ACCENT,
        BAR_BG,
        false,
    );

    let box_width = (w - 12).clamp(48, 68);
    let x = (w - box_width) / 2;
    let y = 2;
    draw_panel(canvas, x, y, box_width, 7, PAPER, EDGE);
    draw_name_fields(canvas, app, x + 1, box_width - 2, y, false);
    draw_footer_line(
        canvas,
        height - 1,
        "A cozy pixel friend is waiting to hatch",
        BAR_MUTED,
        false,
    );
}

fn draw_name_entry_compact(
    canvas: &mut Canvas,
    app: &App,
    color: bool,
    graphics: &mut EngineGraphics,
) {
    let w = canvas.width();
    let height = canvas.height();

    canvas.fill_rect(0, 0, w, 1, ' ', BAR_GOLD, BAR_BG);
    canvas.text_on(1, 0, "✦ HATCHWICK", BAR_GOLD, BAR_BG, true);
    let right = "New friend";
    let rx = (w - 1 - right.chars().count() as i32).max(1);
    canvas.text_on(rx, 0, right, BAR_MUTED, BAR_BG, false);

    canvas.fill_rect(0, 1, w, 3, ' ', INK, PAPER);
    draw_name_fields(canvas, app, 0, w, 1, true);

    let scene_rows = height - 5;
    scene::draw_scene(
        canvas,
        graphics,
        4,
        scene_rows,
        &app.game,
        app.anim_time,
        0.0,
        None,
        None,
        color,
        reduced_motion(),
    );
    let hint = if app.has_game {
        "Enter to begin   Esc to go back   Ctrl-C to quit"
    } else {
        "Type a name (12 max)  Enter to begin  Ctrl-C quit"
    };
    draw_footer_line(
        canvas,
        height - 1,
        &clipped(hint, w as usize),
        BAR_MUTED,
        false,
    );
}

fn draw_name_fields(canvas: &mut Canvas, app: &App, x: i32, width: i32, y: i32, compact: bool) {
    let generation = if app.has_game {
        format!("Generation {} - a new beginning.", app.name_generation)
    } else {
        format!("Generation {} - your first egg.", app.name_generation)
    };
    let title_y = if compact { y } else { y + 1 };
    let prompt_y = if compact { y + 1 } else { y + 2 };
    let input_y = if compact { y + 2 } else { y + 3 };
    canvas.center_on(x, width, title_y, &generation, INK, PAPER, false);
    canvas.center_on(
        x,
        width,
        prompt_y,
        "Name your pet (Enter for Mochi):",
        INK,
        PAPER,
        true,
    );
    canvas.center_on(
        x,
        width,
        input_y,
        &format!("{}_", app.name_input),
        rgb(0xC85C7A),
        PAPER,
        true,
    );
    if !compact {
        let hint = if app.has_game {
            "Enter to begin   Esc to go back   Ctrl-C to quit"
        } else {
            "Type a name up to 12 letters   Enter to begin   Ctrl-C to quit"
        };
        canvas.center_on(x, width, y + 5, hint, rgb(0x7A6A91), PAPER, false);
    }
}

fn draw_help(canvas: &mut Canvas) {
    let (w, h) = (canvas.width(), canvas.height());
    let full = w >= 72 && h >= 23;
    canvas.fill_rect(0, 0, w, h, ' ', BAR_INK, DARK_BG);
    canvas.text_on(2, 0, "✦ HATCHWICK", BAR_GOLD, DARK_BG, true);
    canvas.text_on(16, 0, "/ HOW TO PLAY", BAR_INK, DARK_BG, false);
    canvas.fill_rect(1, 1, w - 2, 1, '─', DARK_RULE, DARK_BG);

    if full {
        for (index, (text, header)) in HELP_ROWS.iter().enumerate() {
            if text.is_empty() {
                continue;
            }
            let y = 3 + index as i32;
            if *header {
                canvas.text_on(2, y, text, BAR_GOLD, DARK_BG, true);
            } else {
                canvas.text_on(2, y, text, BAR_INK, DARK_BG, false);
            }
        }
    } else {
        for (index, (text, header)) in COMPACT_HELP_ROWS.iter().enumerate() {
            let y = 2 + index as i32;
            if y >= h - 1 {
                break;
            }
            let text = clipped(text, (w - 2).max(1) as usize);
            if *header {
                canvas.text_on(2, y, &text, BAR_GOLD, DARK_BG, true);
            } else {
                canvas.text_on(2, y, &text, BAR_INK, DARK_BG, false);
            }
        }
    }
    canvas.center_on(
        0,
        w,
        h - 1,
        "Press H, Esc or Enter to return.",
        BAR_MUTED,
        DARK_BG,
        false,
    );
}

fn draw_mini(canvas: &mut Canvas, app: &App, color: bool, graphics: &mut EngineGraphics) {
    let Some(mini) = app.mini() else {
        draw_main(canvas, app, color, graphics);
        return;
    };
    let compact = compact_layout(canvas);
    let height = canvas.height();
    let (scene_rows, legend_y, hint_y) = if compact {
        (height - 2, None, Some(height - 1))
    } else {
        (height - 3, Some(height - 2), Some(height - 1))
    };
    scene::draw_minigame_scene(
        canvas,
        graphics,
        1,
        scene_rows,
        mini,
        app.anim_time,
        color,
        reduced_motion(),
    );
    draw_mini_top(canvas, mini);
    if let Some(y) = legend_y {
        draw_mini_legend(canvas, y);
    }
    if let Some(y) = hint_y {
        if compact {
            draw_footer_line(
                canvas,
                y,
                "Fruit +2  Star +4  Rock -3   A/D Move  Esc Stop",
                BAR_INK,
                false,
            );
        } else {
            draw_footer_line(
                canvas,
                y,
                "A / D or arrow keys to move     Esc to stop",
                BAR_INK,
                false,
            );
        }
    }
}

fn draw_mini_top(canvas: &mut Canvas, mini: &MiniGame) {
    let w = canvas.width();
    canvas.fill_rect(0, 0, w, 1, ' ', BAR_INK, BAR_BG);
    canvas.text_on(1, 0, "✦ CATCH THE STARS", BAR_GOLD, BAR_BG, true);
    let status = if w >= 64 {
        format!("Time {:>4.1}s   Score {}", mini.time_left(), mini.score)
    } else {
        format!("{:>4.1}s  Score {}", mini.time_left(), mini.score)
    };
    let sx = (w - 1 - status.chars().count() as i32).max(18);
    canvas.text_on(sx, 0, &status, BAR_INK, BAR_BG, true);
    if mini.time_left() < 4.0 {
        canvas.text_on(sx - 2, 0, "!", BAR_ALERT, BAR_BG, true);
    }
}

fn draw_mini_legend(canvas: &mut Canvas, y: i32) {
    let w = canvas.width();
    canvas.fill_rect(0, y, w, 1, ' ', BAR_INK, BAR_BG);
    let parts = [
        ("● Fruit +2", rgb(0xFF9EC4)),
        ("★ Star +4", BAR_GOLD),
        ("▲ Rock -3", BAR_ALERT),
    ];
    let gap = 5;
    let total: i32 = parts
        .iter()
        .map(|(text, _)| text.chars().count() as i32)
        .sum::<i32>()
        + gap * (parts.len() as i32 - 1);
    let mut x = ((w - total) / 2).max(1);
    for (text, color) in parts {
        canvas.text_on(x, y, text, color, BAR_BG, true);
        x += text.chars().count() as i32 + gap;
    }
}

fn draw_dead(canvas: &mut Canvas, app: &App, color: bool, graphics: &mut EngineGraphics) {
    let full = canvas.width() >= 72 && canvas.height() >= 22;
    if full {
        draw_dead_full(canvas, app, color, graphics);
    } else {
        draw_dead_compact(canvas, app, color, graphics);
    }
}

fn draw_dead_full(canvas: &mut Canvas, app: &App, color: bool, graphics: &mut EngineGraphics) {
    let game = app.game();
    let w = canvas.width();
    let height = canvas.height();
    scene::draw_scene(
        canvas,
        graphics,
        1,
        height - 2,
        game,
        app.anim_time,
        1.0,
        app.effect,
        None,
        color,
        reduced_motion(),
    );
    canvas.fill_rect(0, 0, w, 1, ' ', BAR_GOLD, BAR_BG);
    canvas.text_on(1, 0, "✦ HATCHWICK", BAR_GOLD, BAR_BG, true);
    canvas.center_on(
        0,
        w,
        0,
        &format!("Remembering {}", game.name),
        BAR_ACCENT,
        BAR_BG,
        true,
    );

    let box_width = (w - 12).clamp(52, 72);
    let x = (w - box_width) / 2;
    let y = 2;
    draw_panel(canvas, x, y, box_width, 6, PAPER, EDGE);
    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 1,
        &format!("Remembering {}", game.name),
        rgb(0xC85C7A),
        PAPER,
        true,
    );
    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 2,
        &format!(
            "{} lived {} and reached the {} stage.",
            game.name,
            format_age(game.age),
            game.stage.label()
        ),
        INK,
        PAPER,
        false,
    );
    let cause = game.death.map_or("Unknown", DeathCause::label);
    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 3,
        &format!(
            "Cause: {cause}    Care mistakes: {}    Generation: {}",
            game.care_mistakes, game.generation
        ),
        INK,
        PAPER,
        false,
    );
    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 4,
        "A new egg is ready when you are.",
        INK,
        PAPER,
        false,
    );

    let next_generation = game.generation.saturating_add(1);
    let left = format!("[N] Hatch generation {next_generation}     [Q] Quit");
    draw_hint_bar(
        canvas,
        height - 1,
        &left,
        "A little light stays in your pocket.",
    );
}

fn draw_dead_compact(canvas: &mut Canvas, app: &App, color: bool, graphics: &mut EngineGraphics) {
    let game = app.game();
    let w = canvas.width();
    let height = canvas.height();
    canvas.fill_rect(0, 0, w, 1, ' ', BAR_GOLD, BAR_BG);
    canvas.center_on(
        0,
        w,
        0,
        &clipped(
            &format!("Remembering {}", game.name),
            (w - 2).max(1) as usize,
        ),
        BAR_ACCENT,
        BAR_BG,
        true,
    );

    canvas.fill_rect(0, 1, w, 2, ' ', INK, PAPER);
    let lived = format!(
        "{} lived {} and reached the {} stage.",
        game.name,
        format_age(game.age),
        game.stage.label()
    );
    canvas.center_on(
        0,
        w,
        1,
        &clipped(&lived, (w - 2).max(1) as usize),
        INK,
        PAPER,
        false,
    );
    let cause = game.death.map_or("Unknown", DeathCause::label);
    let details = format!(
        "Cause: {cause}  Care mistakes: {}  Gen: {}",
        game.care_mistakes, game.generation
    );
    canvas.center_on(
        0,
        w,
        2,
        &clipped(&details, (w - 2).max(1) as usize),
        INK,
        PAPER,
        false,
    );

    let scene_rows = height - 4;
    scene::draw_scene(
        canvas,
        graphics,
        3,
        scene_rows,
        game,
        app.anim_time,
        1.0,
        app.effect,
        None,
        color,
        reduced_motion(),
    );
    let next_generation = game.generation.saturating_add(1);
    draw_footer_line(
        canvas,
        height - 1,
        &format!("[N] Hatch generation {next_generation}   [Q] Quit"),
        BAR_GOLD,
        true,
    );
}

fn draw_recover(canvas: &mut Canvas, app: &App) {
    let full = canvas.width() >= 72 && canvas.height() >= 20;
    if full {
        draw_recover_full(canvas, app);
    } else {
        draw_recover_compact(canvas, app);
    }
}

fn draw_recover_full(canvas: &mut Canvas, app: &App) {
    let (w, h) = (canvas.width(), canvas.height());
    let max_chars = (w - 8).max(0) as usize;
    canvas.fill_rect(0, 0, w, h, ' ', BAR_INK, DARK_BG);
    canvas.text_on(2, 0, "✦ HATCHWICK", BAR_GOLD, DARK_BG, true);
    canvas.fill_rect(1, 1, w - 2, 1, '─', DARK_RULE, DARK_BG);
    canvas.center_on(
        0,
        w,
        4,
        "The save file could not be read.",
        BAR_GOLD,
        DARK_BG,
        true,
    );
    canvas.center_on(
        0,
        w,
        6,
        &format!("({})", clipped(&app.recovery_message, max_chars)),
        BAR_MUTED,
        DARK_BG,
        false,
    );
    canvas.center_on(
        0,
        w,
        8,
        &format!(
            "Save: {}",
            clipped(&app.store_path().display().to_string(), max_chars)
        ),
        BAR_MUTED,
        DARK_BG,
        false,
    );

    let has_backup = app.recovery_backup.is_some();
    if has_backup {
        canvas.center_on(
            0,
            w,
            11,
            "A valid backup from the previous save is available.",
            rgb(0xA8E6CF),
            DARK_BG,
            false,
        );
        canvas.center_on(
            0,
            w,
            14,
            "[B] Restore backup     [N] Start a new pet     [Q] Quit",
            BAR_GOLD,
            DARK_BG,
            true,
        );
    } else {
        canvas.center_on(
            0,
            w,
            11,
            "No valid backup is available.",
            BAR_ALERT,
            DARK_BG,
            false,
        );
        canvas.center_on(
            0,
            w,
            14,
            "[N] Start a new pet     [Q] Quit",
            BAR_GOLD,
            DARK_BG,
            true,
        );
    }
    canvas.center_on(
        0,
        w,
        17,
        "The unreadable file stays on disk until you start a new pet.",
        BAR_INK,
        DARK_BG,
        false,
    );
    canvas.center_on(
        0,
        w,
        18,
        "Starting a new pet or restoring writes the save again.",
        BAR_INK,
        DARK_BG,
        false,
    );
    canvas.center_on(
        0,
        w,
        h - 1,
        "Q or Esc quits without writing anything.",
        BAR_MUTED,
        DARK_BG,
        false,
    );
}

fn draw_recover_compact(canvas: &mut Canvas, app: &App) {
    let (w, h) = (canvas.width(), canvas.height());
    let max_chars = (w - 4).max(0) as usize;
    canvas.fill_rect(0, 0, w, h, ' ', BAR_INK, DARK_BG);
    canvas.text_on(2, 0, "✦ HATCHWICK", BAR_GOLD, DARK_BG, true);
    canvas.fill_rect(1, 1, w - 2, 1, '─', DARK_RULE, DARK_BG);
    canvas.center_on(
        0,
        w,
        2,
        "The save file could not be read.",
        BAR_GOLD,
        DARK_BG,
        true,
    );
    canvas.center_on(
        0,
        w,
        3,
        &format!("({})", clipped(&app.recovery_message, max_chars)),
        BAR_MUTED,
        DARK_BG,
        false,
    );
    canvas.center_on(
        0,
        w,
        4,
        &format!(
            "Save: {}",
            clipped(&app.store_path().display().to_string(), max_chars)
        ),
        BAR_MUTED,
        DARK_BG,
        false,
    );

    let has_backup = app.recovery_backup.is_some();
    if has_backup {
        canvas.center_on(
            0,
            w,
            6,
            "A valid backup is available.",
            rgb(0xA8E6CF),
            DARK_BG,
            false,
        );
        canvas.center_on(
            0,
            w,
            8,
            "[B] Restore backup  [N] New pet  [Q] Quit",
            BAR_GOLD,
            DARK_BG,
            true,
        );
    } else {
        canvas.center_on(
            0,
            w,
            6,
            "No valid backup is available.",
            BAR_ALERT,
            DARK_BG,
            false,
        );
        canvas.center_on(
            0,
            w,
            8,
            "[N] Start a new pet  [Q] Quit",
            BAR_GOLD,
            DARK_BG,
            true,
        );
    }
    let note = if h >= 14 {
        "Starting new or restoring rewrites the save."
    } else {
        "Starting fresh rewrites the save."
    };
    canvas.center_on(0, w, h - 3, note, BAR_INK, DARK_BG, false);
    canvas.center_on(
        0,
        w,
        h - 1,
        "Q or Esc quits without writing anything.",
        BAR_MUTED,
        DARK_BG,
        false,
    );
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
    let _ = write!(out, "...");
    out
}

fn draw_battle_confirm(canvas: &mut Canvas) {
    let (w, h) = (canvas.width(), canvas.height());
    let box_width = 54.min(w - 4);
    let box_height = 7;
    let x = (w - box_width) / 2;
    let y = (h - box_height) / 2;
    draw_panel(canvas, x, y, box_width, box_height, PAPER, EDGE);
    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 1,
        "Enter the Delve?",
        rgb(0xC85C7A),
        PAPER,
        true,
    );
    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 2,
        "Waves await. Bring your depot gear.",
        INK,
        PAPER,
        false,
    );
    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 4,
        "[Y] Start battle      [N] Back",
        INK,
        PAPER,
        true,
    );
}

fn draw_confirm(canvas: &mut Canvas, app: &App) {
    let (w, h) = (canvas.width(), canvas.height());
    let box_width = 54.min(w - 4);
    let box_height = 7;
    let x = (w - box_width) / 2;
    let y = (h - box_height) / 2;
    draw_panel(canvas, x, y, box_width, box_height, PAPER, EDGE);

    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 1,
        "Quit Hatchwick?",
        rgb(0xC85C7A),
        PAPER,
        true,
    );
    let subtitle = if app.has_game {
        "Your progress will be saved."
    } else {
        "No pet has been created yet."
    };
    canvas.center_on(x + 1, box_width - 2, y + 2, subtitle, INK, PAPER, false);

    let actions = if app.has_game {
        "[Y] Save and quit      [N] Keep playing"
    } else {
        "[Y] Quit      [N] Go back"
    };
    canvas.center_on(x + 1, box_width - 2, y + 4, actions, INK, PAPER, true);
}

#[cfg(test)]
mod tests;
