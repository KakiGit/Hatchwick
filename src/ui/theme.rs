//! Shared art direction for Termagotchi's game-like interface.
//!
//! The look is a moonlit meadow scrapbook: twilight plum backdrops, warm
//! cream paper, deep plum ink, and small gold/rose/mint accents. These helpers
//! keep buttons, capsules, key prompts, and rules consistent across screens.

use crossterm::style::Color as C;

use super::Canvas;

pub(crate) const fn rgb(hex: u32) -> C {
    C::Rgb {
        r: ((hex >> 16) & 0xff) as u8,
        g: ((hex >> 8) & 0xff) as u8,
        b: (hex & 0xff) as u8,
    }
}

pub(crate) const TWILIGHT: C = rgb(0x211A3D);
pub(crate) const TWILIGHT_DEEP: C = rgb(0x17122E);
pub(crate) const TWILIGHT_SOFT: C = rgb(0x2D2452);
pub(crate) const TWILIGHT_RULE: C = rgb(0x4A3D76);
pub(crate) const KEYCAP_BG: C = rgb(0x453A70);
pub(crate) const KEYCAP_FG: C = rgb(0xFFE3A3);

pub(crate) const CREAM: C = rgb(0xFFF7E8);
pub(crate) const CREAM_MUTED: C = rgb(0xD8CCEE);
pub(crate) const GOLD: C = rgb(0xFFD36E);
pub(crate) const GOLD_SOFT: C = rgb(0xFFE7B5);
pub(crate) const ROSE: C = rgb(0xFF9EC4);
pub(crate) const ROSE_SOFT: C = rgb(0xFFD7E6);
pub(crate) const MINT: C = rgb(0x96E6C4);
pub(crate) const MINT_SOFT: C = rgb(0xD5F6E8);
pub(crate) const LAVENDER: C = rgb(0xC4B2FF);
pub(crate) const LAVENDER_SOFT: C = rgb(0xE8E0FF);

pub(crate) const PAPER: C = rgb(0xFFF8EB);
pub(crate) const PAPER_RULE: C = rgb(0xE9DDEB);
pub(crate) const PAPER_SHADOW: C = rgb(0x120D27);
pub(crate) const INK: C = rgb(0x40305C);
pub(crate) const INK_SOFT: C = rgb(0x74648F);
pub(crate) const GOLD_INK: C = rgb(0xB57A1F);
pub(crate) const ROSE_INK: C = rgb(0xC5527B);
pub(crate) const MINT_INK: C = rgb(0x2F8E73);
pub(crate) const LAVENDER_INK: C = rgb(0x6A52BD);
pub(crate) const ALERT: C = rgb(0xFF7A8E);

/// A rounded capsule. Returns its total width in cells.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_pill(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    text: &str,
    bg: C,
    fg: C,
    parent_bg: C,
    bold: bool,
) -> i32 {
    let width = pill_width(text);
    canvas.paint(x, y, '▐', bg, parent_bg, false);
    canvas.paint(x + 1, y, ' ', fg, bg, false);
    canvas.text_on(x + 2, y, text, fg, bg, bold);
    canvas.paint(x + width - 2, y, ' ', fg, bg, false);
    canvas.paint(x + width - 1, y, '▌', bg, parent_bg, false);
    width
}

pub(crate) fn pill_width(text: &str) -> i32 {
    text.chars().count() as i32 + 4
}

/// A capsule background without text, for multi-colour HUD contents.
pub(crate) fn fill_capsule(canvas: &mut Canvas, x: i32, y: i32, width: i32, bg: C, parent_bg: C) {
    if width < 4 {
        return;
    }
    canvas.fill_rect(x, y, width, 1, ' ', bg, bg);
    canvas.paint(x, y, '▐', bg, parent_bg, false);
    canvas.paint(x + width - 1, y, '▌', bg, parent_bg, false);
}

/// A small rounded keycap chip, e.g. ` H `.
pub(crate) fn draw_keycap(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    key: &str,
    bg: C,
    fg: C,
    parent_bg: C,
) -> i32 {
    let width = key.chars().count() as i32 + 2;
    canvas.paint(x, y, '▐', bg, parent_bg, false);
    canvas.text_on(x + 1, y, key, fg, bg, true);
    canvas.paint(x + width - 1, y, '▌', bg, parent_bg, false);
    width
}

/// A keycap followed by a text label. Returns the width drawn.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_key_hint(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    key: &str,
    label: &str,
    key_bg: C,
    key_fg: C,
    label_fg: C,
    parent_bg: C,
) -> i32 {
    let key_w = draw_keycap(canvas, x, y, key, key_bg, key_fg, parent_bg);
    canvas.text_on(x + key_w + 1, y, label, label_fg, parent_bg, false);
    key_w + 1 + label.chars().count() as i32
}

/// A diamond-dot meter (filled `◆`, empty `◇`) with a fixed cell count.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_diamond_meter(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    cells: i32,
    fraction: f64,
    filled: C,
    empty: C,
    bg: C,
) {
    let filled_cells = ((fraction.clamp(0.0, 1.0) * f64::from(cells)).round() as i32).min(cells);
    for index in 0..cells {
        let (ch, fg) = if index < filled_cells {
            ('◆', filled)
        } else {
            ('◇', empty)
        };
        canvas.paint(x + index, y, ch, fg, bg, false);
    }
}

/// A horizontal rule with a centered four-point star ornament.
pub(crate) fn draw_ornament_rule(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    width: i32,
    line: C,
    star: C,
    bg: C,
) {
    if width < 3 {
        return;
    }
    canvas.fill_rect(x, y, width, 1, '─', line, bg);
    if width >= 9 {
        let cx = x + width / 2;
        canvas.text_on(cx - 1, y, " ✦ ", star, bg, false);
    }
}

/// A soft one-row paper shadow, drawn before a paper panel.
pub(crate) fn draw_paper_shadow(canvas: &mut Canvas, x: i32, y: i32, width: i32, height: i32) {
    draw_paper_shadow_on(canvas, x, y, width, height, TWILIGHT_DEEP);
}

/// Paper shadow whose empty cells match an arbitrary backdrop.
pub(crate) fn draw_paper_shadow_on(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    parent_bg: C,
) {
    if width <= 1 || height <= 1 {
        return;
    }
    // Right and bottom drop shadow, kept inside the canvas by Canvas clipping.
    canvas.fill_rect(
        x + 1,
        y + height,
        width - 1,
        1,
        '▀',
        PAPER_SHADOW,
        parent_bg,
    );
    canvas.fill_rect(x + width, y + 1, 1, height, '▌', PAPER_SHADOW, parent_bg);
}

/// A horizontal progress track with capsule ends and block fill.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_track_bar(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    width: i32,
    fraction: f64,
    fill: C,
    empty: C,
    bg: C,
) {
    if width < 4 {
        return;
    }
    let inner = width - 2;
    let filled = ((fraction.clamp(0.0, 1.0) * f64::from(inner)).round() as i32).min(inner);
    canvas.paint(x, y, '▐', if filled > 0 { fill } else { empty }, bg, false);
    for index in 0..inner {
        let (ch, fg) = if index < filled {
            ('█', fill)
        } else {
            ('░', empty)
        };
        canvas.paint(x + 1 + index, y, ch, fg, bg, false);
    }
    canvas.paint(
        x + width - 1,
        y,
        '▌',
        if filled >= inner { fill } else { empty },
        bg,
        false,
    );
}
