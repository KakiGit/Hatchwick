use crossterm::style::Color as C;

use crate::app::App;
use crate::game::items::{
    DEPOT_COLS, DEPOT_ROWS, Depot, EffectiveItem, Item, ItemKind, Rarity, Stats,
};

use super::item_art;
use super::pixel::{PixelCanvas, Rgb};
use crate::engine::PixelMode;

use super::{
    BAR_BG, BAR_GOLD, BAR_INK, BAR_MUTED, Canvas, EDGE, INK, PAPER, colors_enabled, draw_panel,
};

const SLOT_BG: Rgb = Rgb::hex(0x403060);
const SLOT_WORN: Rgb = Rgb::hex(0x5D4C2F);
const SLOT_CURSOR: Rgb = Rgb::hex(0x7055A0);
const SLOT_HELD: Rgb = Rgb::hex(0x8F6A3F);
const SLOT_EMPTY: Rgb = Rgb::hex(0x33264E);

pub(crate) fn draw_depot(canvas: &mut Canvas, app: &App, mode: PixelMode) {
    let w = canvas.width();
    let h = canvas.height();
    let color = colors_enabled();
    canvas.fill_rect(0, 0, w, h, ' ', BAR_INK, BAR_BG);
    draw_header(canvas, app);

    let main_rows = (h - 2).max(1);
    let compact = w < 68 || h < 15;
    let slot_w = if w >= 100 {
        12
    } else if w >= 68 {
        10
    } else {
        7
    };
    let slot_h = ((main_rows - 2).max(3) / DEPOT_ROWS as i32).clamp(3, 6);
    let grid_x = 1;
    let grid_y = 1;
    let gap = if compact { 0 } else { 1 };
    let grid_w = slot_w * DEPOT_COLS as i32 + (DEPOT_COLS as i32 - 1) * gap;
    let grid_h = slot_h * DEPOT_ROWS as i32 + (DEPOT_ROWS as i32 - 1) * gap;
    let detail_x = grid_x + grid_w + 1;
    let detail_w = (w - detail_x - 1).max(8);

    draw_grid(
        canvas, app, grid_x, grid_y, slot_w, slot_h, gap, color, mode,
    );
    draw_details(canvas, app, detail_x, 1, detail_w, main_rows, compact, mode);

    // A small tip below the grid when there is spare vertical room.
    let tip_y = grid_y + grid_h;
    if tip_y <= h - 2 {
        let tip = if app.depot_held.is_some() {
            "Pick a cubby to place or swap."
        } else {
            "Adjacent gear shares its aura bonus."
        };
        canvas.text_on(
            1,
            tip_y,
            &super::clipped(tip, (grid_w.max(1) - 1) as usize),
            BAR_MUTED,
            BAR_BG,
            false,
        );
    }

    let footer = if compact {
        "WASD Move Enter Pick/Swap E Wear X Drop Esc"
    } else {
        "WASD/Arrows Move  Enter Pick/Place  E Wear  X Drop  Esc Back"
    };
    super::draw_footer_line(canvas, h - 1, footer, BAR_MUTED, false);
}

fn draw_header(canvas: &mut Canvas, app: &App) {
    let w = canvas.width();
    canvas.fill_rect(0, 0, w, 1, ' ', BAR_INK, BAR_BG);
    let title = if w >= 64 {
        format!("✦ DEPOT · {}", app.game.character().trait_kind.label())
    } else {
        "✦ DEPOT".to_string()
    };
    canvas.text_on(1, 0, &title, BAR_GOLD, BAR_BG, true);
    let stats = app.game().battle_stats();
    let summary = if w >= 86 {
        format!(
            "ATK {}  DEF {}  HP {}  SPD {}  CRIT {}  HASTE {}",
            stats.attack, stats.defense, stats.health, stats.speed, stats.crit, stats.haste
        )
    } else if w >= 64 {
        format!(
            "ATK {} DEF {} HP {} SPD {}",
            stats.attack, stats.defense, stats.health, stats.speed
        )
    } else {
        format!(
            "ATK{} DEF{} HP{}",
            stats.attack, stats.defense, stats.health
        )
    };
    let sx = (w - 1 - summary.chars().count() as i32).max(18);
    canvas.text_on(sx, 0, &summary, BAR_INK, BAR_BG, true);
}

#[allow(clippy::too_many_arguments)]
fn draw_grid(
    canvas: &mut Canvas,
    app: &App,
    grid_x: i32,
    grid_y: i32,
    slot_w: i32,
    slot_h: i32,
    gap: i32,
    color: bool,
    mode: PixelMode,
) {
    let depot = app.game().depot();
    let cursor = app.depot_cursor;
    let held = app.depot_held;
    for row in 0..DEPOT_ROWS as i32 {
        for col in 0..DEPOT_COLS as i32 {
            let slot = (row * DEPOT_COLS as i32 + col) as usize;
            let x = grid_x + col * (slot_w + gap);
            let y = grid_y + row * (slot_h + gap);
            let worn = depot.worn_slot_of(slot).is_some();
            let bg_rgb = if held == Some(slot) {
                SLOT_HELD
            } else if cursor == slot {
                SLOT_CURSOR
            } else if worn {
                SLOT_WORN
            } else if depot.get(slot).is_some() {
                SLOT_BG
            } else {
                SLOT_EMPTY
            };
            let bg = to_color(bg_rgb);
            canvas.fill_rect(x, y, slot_w, slot_h, ' ', INK, bg);
            if let Some(item) = depot.get(slot) {
                draw_slot_item(canvas, x, y, slot_w, slot_h, item, bg_rgb, color, mode);
                let (glyph, ink) = rarity_badge(item.rarity);
                if !glyph.is_empty() {
                    canvas.text_on(x + slot_w - 1, y, glyph, ink, bg, true);
                }
                if worn {
                    canvas.text_on(x + slot_w - 1, y + slot_h - 1, "♥", BAR_GOLD, bg, true);
                }
            }
            if cursor == slot {
                // Corner markers make the selected cubby clear even when the
                // slot is full of pixel art.
                let marker = if held.is_some() { "◆" } else { "▸" };
                canvas.text_on(x, y, marker, BAR_GOLD, bg, true);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_slot_item(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    slot_w: i32,
    slot_h: i32,
    item: &Item,
    bg_rgb: Rgb,
    color: bool,
    mode: PixelMode,
) {
    if !color {
        let glyph = match item.kind {
            ItemKind::Weapon => "W",
            ItemKind::Decor => "D",
        };
        let cx = x + (slot_w - 1) / 2;
        let cy = y + (slot_h - 1) / 2;
        canvas.text_on(cx, cy, glyph, BAR_INK, to_color(bg_rgb), true);
        return;
    }
    let target = if slot_w >= 9 && slot_h * 2 >= 9 { 9 } else { 5 };
    let left = (slot_w - target) / 2;
    let top = ((slot_h * 2) - target) / 2;
    let mut pixels = PixelCanvas::for_cells(mode, slot_w, slot_h, bg_rgb);
    item_art::draw_icon_at(&mut pixels, &item.appearance, item.kind, left, top, target);
    pixels.blit_mode(canvas, x, y, mode);
}

#[allow(clippy::too_many_arguments)]
fn draw_details(
    canvas: &mut Canvas,
    app: &App,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    compact: bool,
    mode: PixelMode,
) {
    if width < 6 || height < 3 {
        return;
    }
    let edge = match app
        .game()
        .depot()
        .get(app.depot_cursor)
        .map(|item| item.rarity)
    {
        Some(Rarity::Rare) => rgb_blue(),
        Some(Rarity::Epic) => rgb_purple(),
        Some(Rarity::Legendary) => rgb_gold(),
        _ => EDGE,
    };
    draw_panel(canvas, x, y, width, height, PAPER, edge);
    let inner_x = x + 2;
    let inner_w = (width - 4).max(1) as usize;
    let bottom = y + height - 1;

    let preview_size = if compact { 7 } else { 9 };
    let preview_rows = (preview_size + 1) / 2;
    let preview_ready = y + 1 + preview_rows < bottom;
    if preview_ready {
        draw_preview(
            canvas,
            app,
            inner_x,
            y + 1,
            inner_w,
            preview_rows,
            preview_size,
            mode,
        );
    }
    let mut row = y + 1 + if preview_ready { preview_rows } else { 0 };

    if compact {
        draw_compact_details(canvas, app, &mut row, bottom, inner_x, inner_w);
        return;
    }

    if let Some(source) = app.depot_held {
        push_lines(
            canvas,
            &mut row,
            bottom,
            inner_x,
            inner_w,
            &format!("Picked up cubby {} — choose where to put it.", source + 1),
            true,
            rgb_pink(),
        );
        if row < bottom {
            row += 1;
        }
    }
    if let Some(item) = app.game().depot().get(app.depot_cursor) {
        let effective = app.game().depot().effective(app.depot_cursor);
        push_lines(
            canvas, &mut row, bottom, inner_x, inner_w, &item.name, true, INK,
        );
        push_lines(
            canvas,
            &mut row,
            bottom,
            inner_x,
            inner_w,
            &format!(
                "{} {}  ·  cubby {}",
                rarity_label(item.rarity),
                item.kind.label(),
                app.depot_cursor + 1
            ),
            false,
            rarity_ink(item.rarity),
        );
        if let Some(wears) = app.game().depot().worn_slot_of(app.depot_cursor) {
            push_lines(
                canvas,
                &mut row,
                bottom,
                inner_x,
                inner_w,
                &format!("♥ Worn as {}", Depot::wear_name(wears)),
                true,
                rgb_gold(),
            );
        } else {
            push_lines(
                canvas,
                &mut row,
                bottom,
                inner_x,
                inner_w,
                "Not worn · press E to wear",
                false,
                rgb_pink(),
            );
        }
        if let Some(effective) = effective {
            draw_item_stats(
                canvas, &mut row, bottom, inner_x, inner_w, &effective, compact,
            );
        }
        push_lines(
            canvas,
            &mut row,
            bottom,
            inner_x,
            inner_w,
            &format!("Aura: {}", item.synergy.describe()),
            false,
            INK,
        );
    } else {
        push_lines(
            canvas,
            &mut row,
            bottom,
            inner_x,
            inner_w,
            "Empty cubby.",
            true,
            INK,
        );
        push_lines(
            canvas,
            &mut row,
            bottom,
            inner_x,
            inner_w,
            "Place gear next to each other to share aura bonuses.",
            false,
            INK,
        );
    }
    if !app.depot_message.is_empty() && row + 1 < bottom {
        push_lines(
            canvas,
            &mut row,
            bottom,
            inner_x,
            inner_w,
            &format!("· {}", app.depot_message),
            false,
            rgb_pink(),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_preview(
    canvas: &mut Canvas,
    app: &App,
    x: i32,
    y: i32,
    inner_w: usize,
    rows: i32,
    icon_size: i32,
    mode: PixelMode,
) {
    let box_w = (inner_w as i32).max(icon_size + 2).min(15);
    let bx = x + (inner_w as i32 - box_w).max(0) / 2;
    let bg_rgb = Rgb::hex(0xEFE4FA);
    let bg = to_color(bg_rgb);
    canvas.fill_rect(bx, y, box_w, rows, ' ', INK, bg);
    let Some(item) = app.game().depot().get(app.depot_cursor) else {
        canvas.text_on(bx + box_w / 2, y + rows / 2, "·", INK, bg, true);
        return;
    };
    if !colors_enabled() {
        let glyph = match item.kind {
            ItemKind::Weapon => "W",
            ItemKind::Decor => "D",
        };
        canvas.text_on(bx + box_w / 2, y + rows / 2, glyph, INK, bg, true);
        return;
    }
    let mut pixels = PixelCanvas::for_cells(mode, box_w, rows, bg_rgb);
    let left = (box_w - icon_size) / 2;
    let top = (rows * 2 - icon_size) / 2;
    item_art::draw_icon_at(
        &mut pixels,
        &item.appearance,
        item.kind,
        left,
        top,
        icon_size,
    );
    pixels.blit_mode(canvas, bx, y, mode);
    let (glyph, ink) = rarity_badge(item.rarity);
    if !glyph.is_empty() {
        canvas.text_on(bx + box_w - 1, y, glyph, ink, bg, true);
    }
    if app.game().depot().worn_slot_of(app.depot_cursor).is_some() {
        canvas.text_on(bx, y, "♥", rgb_gold(), bg, true);
    }
    if matches!(item.rarity, Rarity::Epic | Rarity::Legendary) && (app.anim_time * 4.0).sin() > 0.0
    {
        let glyph = if item.rarity == Rarity::Legendary {
            "✦"
        } else {
            "★"
        };
        canvas.text_on(bx, y + rows - 1, glyph, rarity_ink(item.rarity), bg, true);
    }
}

fn draw_compact_details(
    canvas: &mut Canvas,
    app: &App,
    row: &mut i32,
    bottom: i32,
    x: i32,
    width: usize,
) {
    if let Some(item) = app.game().depot().get(app.depot_cursor) {
        let effective = app.game().depot().effective(app.depot_cursor);
        push_lines(canvas, row, bottom, x, width, &item.name, true, INK);
        let worn = app.game().depot().worn_slot_of(app.depot_cursor);
        let subline = match worn {
            Some(_) => format!("{} {} ♥", item.rarity.label(), item.kind.label()),
            None => format!(
                "{} {} #{}",
                item.rarity.label(),
                item.kind.label(),
                app.depot_cursor + 1
            ),
        };
        push_lines(
            canvas,
            row,
            bottom,
            x,
            width,
            &subline,
            false,
            rarity_ink(item.rarity),
        );
        if let Some(effective) = effective {
            push_lines(
                canvas,
                row,
                bottom,
                x,
                width,
                &stats_line(&effective.effective, item.kind, false),
                false,
                INK,
            );
        }
        push_lines(
            canvas,
            row,
            bottom,
            x,
            width,
            &format!("Aura {}", item.synergy.short_describe()),
            false,
            INK,
        );
        if !app.depot_message.is_empty() && *row < bottom {
            push_lines(
                canvas,
                row,
                bottom,
                x,
                width,
                &app.depot_message,
                false,
                rgb_pink(),
            );
        }
    } else {
        push_lines(canvas, row, bottom, x, width, "Empty cubby.", true, INK);
        push_lines(
            canvas,
            row,
            bottom,
            x,
            width,
            "Adjacency shares aura bonuses.",
            false,
            INK,
        );
    }
    if let Some(source) = app.depot_held {
        push_lines(
            canvas,
            row,
            bottom,
            x,
            width,
            &format!("Holding #{}", source + 1),
            false,
            rgb_pink(),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn push_lines(
    canvas: &mut Canvas,
    row: &mut i32,
    bottom: i32,
    x: i32,
    width: usize,
    text: &str,
    bold: bool,
    fg: C,
) {
    for line in wrap_words(text, width) {
        if *row >= bottom {
            return;
        }
        let clipped_line = super::clipped(&line, width);
        canvas.text_on(x, *row, &clipped_line, fg, PAPER, bold);
        *row += 1;
    }
}

fn draw_item_stats(
    canvas: &mut Canvas,
    row: &mut i32,
    bottom: i32,
    x: i32,
    width: usize,
    effective: &EffectiveItem,
    compact: bool,
) {
    let base = stats_line(&effective.base, effective.item.kind, true);
    let bonus = stats_line(&effective.bonus, effective.item.kind, true);
    let total = stats_line(&effective.effective, effective.item.kind, true);
    let mut lines = Vec::new();
    if compact {
        lines.push(format!("Now: {total}"));
        if !bonus.is_empty() {
            lines.push(format!("Bonus: {bonus}"));
        }
    } else {
        lines.push(format!("Base: {base}"));
        if !bonus.is_empty() {
            lines.push(format!("Bonus: {bonus}"));
        }
        lines.push(format!("Total: {total}"));
    }
    for line in lines {
        for wrapped in wrap_words(&line, width) {
            if *row >= bottom {
                return;
            }
            canvas.text_on(x, *row, &super::clipped(&wrapped, width), INK, PAPER, false);
            *row += 1;
        }
    }
}

fn stats_line(stats: &Stats, kind: ItemKind, signed: bool) -> String {
    let mut parts = Vec::new();
    for (value, label) in [
        (stats.attack, "ATK"),
        (stats.defense, "DEF"),
        (stats.health, "HP"),
        (stats.speed, "SPD"),
        (stats.crit, "CRIT"),
        (stats.haste, "HASTE"),
    ] {
        if value != 0 {
            if signed {
                parts.push(format!("{label} {value:+}"));
            } else {
                parts.push(format!("{label}{value:+}"));
            }
        }
    }
    if kind == ItemKind::Weapon && stats == &Stats::default() {
        parts.push("no base stats".to_string());
    }
    if parts.is_empty() {
        "—".to_string()
    } else {
        parts.join(" ")
    }
}

fn rarity_badge(rarity: Rarity) -> (&'static str, C) {
    match rarity {
        Rarity::Common => ("", INK),
        Rarity::Rare => ("◆", rgb_blue()),
        Rarity::Epic => ("★", rgb_purple()),
        Rarity::Legendary => ("✦", rgb_gold()),
    }
}

fn rarity_label(rarity: Rarity) -> &'static str {
    rarity.label()
}

fn rarity_ink(rarity: Rarity) -> C {
    match rarity {
        Rarity::Common => INK,
        Rarity::Rare => rgb_blue(),
        Rarity::Epic => rgb_purple(),
        Rarity::Legendary => rgb_gold(),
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

fn to_color(rgb: Rgb) -> C {
    C::Rgb {
        r: rgb.r,
        g: rgb.g,
        b: rgb.b,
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
