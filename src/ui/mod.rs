mod canvas;
mod pixel;
mod scene;
mod sprites;

pub use canvas::{Canvas, Cell};

use std::env;
use std::fmt::Write as _;

use crossterm::style::Color as C;

use crate::app::{App, Mode};
use crate::game::{DeathCause, Game, MiniGame, Species, Stage, format_age};

pub const MIN_WIDTH: i32 = 76;
pub const MIN_HEIGHT: i32 = 23;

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
    ("", false),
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
    ("", false),
    ("SAVES", true),
    (
        " Actions save automatically. [S] saves now. [Q] quits.",
        false,
    ),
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
    let mut canvas = Canvas::new(width, height);
    if !colors_enabled() {
        canvas = canvas.without_color();
    }
    if canvas.width() < MIN_WIDTH || canvas.height() < MIN_HEIGHT {
        draw_too_small(&mut canvas);
        return canvas;
    }
    let color = colors_enabled();

    match app.mode() {
        Mode::NameEntry => draw_name_entry(&mut canvas, app, color),
        Mode::Active => draw_main(&mut canvas, app, color),
        Mode::Help => draw_help(&mut canvas),
        Mode::ConfirmQuit => {
            draw_below_confirm(&mut canvas, app, color);
            draw_confirm(&mut canvas, app);
        }
        Mode::MiniGame => draw_mini(&mut canvas, app, color),
        Mode::Recover => draw_recover(&mut canvas, app),
        Mode::Dead => draw_dead(&mut canvas, app, color),
    }
    canvas
}

fn colors_enabled() -> bool {
    env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
}

fn reduced_motion() -> bool {
    ["POCKET_PET_REDUCED_MOTION", "NO_MOTION"]
        .iter()
        .any(|name| env::var_os(name).is_some_and(|value| !value.is_empty()))
}

fn scene_area(canvas: &Canvas) -> (i32, i32) {
    (1, (canvas.height() - 3).max(1))
}

fn draw_below_confirm(canvas: &mut Canvas, app: &App, color: bool) {
    match app.confirm_return {
        Mode::NameEntry => draw_name_entry(canvas, app, color),
        Mode::Dead => draw_dead(canvas, app, color),
        Mode::Recover => draw_recover(canvas, app),
        Mode::Help => draw_help(canvas),
        _ => draw_main(canvas, app, color),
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

fn draw_top_bar(canvas: &mut Canvas, app: &App) {
    let w = canvas.width();
    let game = app.game();
    canvas.fill_rect(0, 0, w, 1, ' ', BAR_INK, BAR_BG);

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
    let center = format!("{}   {}", pips.join(" "), hearts.join(""));
    let center_w = center.chars().count() as i32;
    let center_x = ((w - center_w) / 2).max(1);

    let stage = header_stage(game);
    let left = format!("✦ {} · {}", game.name, stage);
    let left_max = (center_x - 4).max(8) as usize;
    canvas.text_on(1, 0, &clipped(&left, left_max), BAR_INK, BAR_BG, true);
    canvas.center_on(0, w, 0, &center, BAR_ACCENT, BAR_BG, false);
    if needs_attention(game) {
        canvas.text_on(center_x - 2, 0, "!", BAR_ALERT, BAR_BG, true);
    }

    let day = if app.night > 0.5 || !game.alive {
        "☾"
    } else {
        "☀"
    };
    let right = format!("{} Gen {}", day, game.generation);
    let rx = (w - 1 - right.chars().count() as i32).max(1);
    canvas.text_on(rx, 0, &right, BAR_GOLD, BAR_BG, true);
}

fn draw_action_bar(canvas: &mut Canvas) {
    let w = canvas.width();
    let y = canvas.height() - 2;
    let count = ACTIONS.len() as i32;
    for (index, (key, icon, label, color)) in ACTIONS.iter().enumerate() {
        let x0 = index as i32 * w / count;
        let x1 = (index as i32 + 1) * w / count;
        let width = (x1 - x0).max(1);
        canvas.fill_rect(x0, y, width, 1, ' ', INK, *color);
        let text = clipped(&format!("{key} {icon} {label}"), width as usize);
        let tx = x0 + ((width - text.chars().count() as i32) / 2).max(0);
        canvas.text_on(tx, y, &text, INK, *color, true);
    }
}

fn draw_hint_bar(canvas: &mut Canvas, left: &str, message: &str) {
    let w = canvas.width();
    let y = canvas.height() - 1;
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

fn draw_main(canvas: &mut Canvas, app: &App, color: bool) {
    let game = app.game();
    let (top, rows) = scene_area(canvas);
    let bubble = scene::default_bubble(game);
    scene::draw_scene(
        canvas,
        top,
        rows,
        game,
        app.anim_time,
        app.night,
        app.effect,
        Some(&bubble),
        color,
        reduced_motion(),
    );
    draw_top_bar(canvas, app);
    draw_action_bar(canvas);
    let message = app
        .messages()
        .back()
        .map(String::as_str)
        .unwrap_or_else(|| context_hint(game));
    draw_hint_bar(canvas, "[H] Help  [S] Save  [Q] Quit", message);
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

fn draw_name_entry(canvas: &mut Canvas, app: &App, color: bool) {
    let w = canvas.width();
    let (top, rows) = scene_area(canvas);
    scene::draw_scene(
        canvas,
        top,
        rows,
        &app.game,
        app.anim_time,
        0.0,
        None,
        None,
        color,
        reduced_motion(),
    );
    canvas.fill_rect(0, 0, w, 1, ' ', BAR_GOLD, BAR_BG);
    canvas.text_on(1, 0, "✦ POCKET PET", BAR_GOLD, BAR_BG, true);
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
    let generation = if app.has_game {
        format!("Generation {} - a new beginning.", app.name_generation)
    } else {
        format!("Generation {} - your first egg.", app.name_generation)
    };
    canvas.center_on(x + 1, box_width - 2, y + 1, &generation, INK, PAPER, false);
    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 2,
        "Name your pet (Enter for Mochi):",
        INK,
        PAPER,
        true,
    );
    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 3,
        &format!("{}_", app.name_input),
        rgb(0xC85C7A),
        PAPER,
        true,
    );
    let hint = if app.has_game {
        "Enter to begin   Esc to go back   Ctrl-C to quit"
    } else {
        "Type a name up to 12 letters   Enter to begin   Ctrl-C to quit"
    };
    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 5,
        hint,
        rgb(0x7A6A91),
        PAPER,
        false,
    );

    canvas.fill_rect(0, canvas.height() - 1, w, 1, ' ', BAR_INK, BAR_BG_ALT);
    canvas.center_on(
        0,
        w,
        canvas.height() - 1,
        "A cozy pixel friend is waiting to hatch",
        BAR_MUTED,
        BAR_BG_ALT,
        false,
    );
}

fn draw_help(canvas: &mut Canvas) {
    let (w, h) = (canvas.width(), canvas.height());
    canvas.fill_rect(0, 0, w, h, ' ', BAR_INK, DARK_BG);
    canvas.text_on(2, 0, "✦ POCKET PET", BAR_GOLD, DARK_BG, true);
    canvas.text_on(16, 0, "/ HOW TO PLAY", BAR_INK, DARK_BG, false);
    canvas.fill_rect(1, 1, w - 2, 1, '─', DARK_RULE, DARK_BG);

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

fn draw_mini(canvas: &mut Canvas, app: &App, color: bool) {
    let Some(mini) = app.mini() else {
        draw_main(canvas, app, color);
        return;
    };
    let (top, rows) = scene_area(canvas);
    scene::draw_minigame_scene(
        canvas,
        top,
        rows,
        mini,
        app.anim_time,
        color,
        reduced_motion(),
    );
    draw_mini_top(canvas, mini);
    draw_mini_legend(canvas);
    let hint = "A / D or arrow keys to move     Esc to stop";
    canvas.fill_rect(
        0,
        canvas.height() - 1,
        canvas.width(),
        1,
        ' ',
        BAR_INK,
        BAR_BG_ALT,
    );
    canvas.center_on(
        0,
        canvas.width(),
        canvas.height() - 1,
        hint,
        BAR_INK,
        BAR_BG_ALT,
        false,
    );
}

fn draw_mini_top(canvas: &mut Canvas, mini: &MiniGame) {
    let w = canvas.width();
    canvas.fill_rect(0, 0, w, 1, ' ', BAR_INK, BAR_BG);
    canvas.text_on(1, 0, "✦ CATCH THE STARS", BAR_GOLD, BAR_BG, true);
    let status = format!("Time {:>4.1}s   Score {}", mini.time_left(), mini.score);
    let sx = (w - 1 - status.chars().count() as i32).max(18);
    canvas.text_on(sx, 0, &status, BAR_INK, BAR_BG, true);
    if mini.time_left() < 4.0 {
        canvas.text_on(sx - 2, 0, "!", BAR_ALERT, BAR_BG, true);
    }
}

fn draw_mini_legend(canvas: &mut Canvas) {
    let w = canvas.width();
    let y = canvas.height() - 2;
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

fn draw_dead(canvas: &mut Canvas, app: &App, color: bool) {
    let game = app.game();
    let (top, rows) = scene_area(canvas);
    scene::draw_scene(
        canvas,
        top,
        rows,
        game,
        app.anim_time,
        1.0,
        app.effect,
        None,
        color,
        reduced_motion(),
    );
    draw_top_bar(canvas, app);

    let w = canvas.width();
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
    draw_hint_bar(canvas, &left, "A little light stays in your pocket.");
}

fn draw_recover(canvas: &mut Canvas, app: &App) {
    let (w, h) = (canvas.width(), canvas.height());
    let max_chars = (w - 8).max(0) as usize;
    canvas.fill_rect(0, 0, w, h, ' ', BAR_INK, DARK_BG);
    canvas.text_on(2, 0, "✦ POCKET PET", BAR_GOLD, DARK_BG, true);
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

fn draw_confirm(canvas: &mut Canvas, app: &App) {
    let (w, h) = (canvas.width(), canvas.height());
    let box_width = 54;
    let box_height = 7;
    let x = (w - box_width) / 2;
    let y = (h - box_height) / 2;
    draw_panel(canvas, x, y, box_width, box_height, PAPER, EDGE);

    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 1,
        "Quit Pocket Pet?",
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
