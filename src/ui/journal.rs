//! The Pocket Journal, staged as a physical moonlit scrapbook: two paper pages
//! on a twilight desk, ribbon-tab navigation, illustrated medallions, and
//! hand-stamped progress.

use crossterm::style::Color as C;

use super::skin::{self, JournalPalette};
use super::{Canvas, clipped, draw_panel, frame, theme};
use crate::app::{App, JournalTab};
use crate::game::journal::{
    BADGES, BadgeCategory, GUIDE_LOOKS, KEEPSAKE_LIMIT, WISH_SLOTS, look_slot, palette_name,
};
use crate::game::{Species, format_age};

const ROW_SELECTED: C = theme::rgb(0xFFF0CC);
const EMPTY_STAR: C = theme::rgb(0xE2D5E8);
const EMPTY_STAR_SELECTED: C = theme::rgb(0xD8C4A4);
const TRACK_EMPTY: C = theme::rgb(0xE9DEEB);
const GUIDE_LOCKED_BG: C = theme::rgb(0xF1E7F3);
const ROSE_EDGE: C = theme::rgb(0xF0B7C8);
const TAB_LABELS: [&str; 4] = ["Badges", "Guide", "Album", "Wishes"];

#[derive(Debug, Clone, Copy)]
struct Area {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

impl Area {
    fn inner(self) -> Area {
        Area {
            x: self.x + 1,
            y: self.y + 1,
            w: (self.w - 2).max(1),
            h: (self.h - 2).max(1),
        }
    }
}

enum SideRow {
    Header { label: &'static str, ink: C },
    Item(usize),
}

// ── Palettes ────────────────────────────────────────────────────────────────

fn badge_palette(category: BadgeCategory) -> (C, C) {
    match category {
        BadgeCategory::Care => (theme::ROSE_SOFT, theme::ROSE_INK),
        BadgeCategory::Play => (theme::GOLD_SOFT, theme::GOLD_INK),
        BadgeCategory::Growth => (theme::MINT_SOFT, theme::MINT_INK),
        BadgeCategory::Legacy => (theme::LAVENDER_SOFT, theme::LAVENDER_INK),
    }
}

fn tab_palette(tab: JournalTab) -> (C, C) {
    match tab {
        JournalTab::Badges => (theme::GOLD_SOFT, theme::GOLD_INK),
        JournalTab::Guide => (theme::MINT_SOFT, theme::MINT_INK),
        JournalTab::Album => (theme::ROSE_SOFT, theme::ROSE_INK),
        JournalTab::Wishes => (theme::LAVENDER_SOFT, theme::LAVENDER_INK),
    }
}

fn tab_bright(tab: JournalTab) -> C {
    match tab {
        JournalTab::Badges => theme::GOLD,
        JournalTab::Guide => theme::MINT,
        JournalTab::Album => theme::ROSE,
        JournalTab::Wishes => theme::LAVENDER,
    }
}

fn species_palette(species: Species) -> (C, C) {
    match species {
        Species::Dewdrop => (theme::MINT_SOFT, theme::MINT_INK),
        Species::Spark => (theme::GOLD_SOFT, theme::GOLD_INK),
        Species::Pebble => (theme::LAVENDER_SOFT, theme::LAVENDER_INK),
        Species::None => (theme::ROSE_SOFT, theme::ROSE_INK),
    }
}

fn look_swatch(species: Species, palette: u8) -> C {
    match palette {
        0 => match species {
            Species::Dewdrop => theme::rgb(0xA7E8C0),
            Species::Spark => theme::rgb(0xFFE08A),
            Species::Pebble => theme::rgb(0xA8C8FF),
            Species::None => theme::ROSE,
        },
        1 => theme::rgb(0xFFBFA8),
        2 => theme::rgb(0x9BE8B8),
        3 => theme::rgb(0xB8A7FF),
        4 => theme::rgb(0xA8D8FF),
        _ => theme::rgb(0xFFA6C8),
    }
}

fn look_label(species: Species, palette: u8) -> String {
    format!("{} {}", palette_name(palette), species.label())
}

// ── Shared page furniture ────────────────────────────────────────────────────

pub(crate) fn draw_journal(canvas: &mut Canvas, app: &App) {
    let (w, h) = (canvas.width(), canvas.height());
    let skin_id = app.frame_skin();
    if let Some(skin) = skin::frame(skin_id) {
        if let Some(inner) = frame::journal_shell(w, h, skin_id) {
            frame::draw_journal_shell(canvas, app, skin_id, skin, inner);
            draw_journal_integrated(canvas, app, inner, skin.journal);
            return;
        }
        if w >= 72 && h >= 20 {
            draw_journal_content(canvas, app, skin.journal, true);
            return;
        }
    }
    draw_journal_content(canvas, app, JournalPalette::classic(), false);
}

/// Width of the four tabs when they sit in the shell header.
pub(crate) fn shell_tabs_width() -> i32 {
    TAB_LABELS
        .iter()
        .map(|label| theme::pill_width(label))
        .sum::<i32>()
        + 2 * (TAB_LABELS.len() as i32 - 1)
}

/// Draw the tabs directly on the shell header band. The active tab is a soft
/// pill and inactive tabs are plain labels, keeping the shell as the only
/// visible window chrome.
pub(crate) fn draw_shell_tabs(
    canvas: &mut Canvas,
    app: &App,
    x: i32,
    y: i32,
    parent_bg: C,
    muted: C,
) {
    let mut cursor = x;
    for (index, label) in TAB_LABELS.iter().enumerate() {
        let tab = JournalTab::ORDER[index];
        let slot = theme::pill_width(label);
        if tab == app.journal_view.tab {
            let (bg, fg) = tab_palette(tab);
            theme::draw_pill(canvas, cursor, y, label, bg, fg, parent_bg, true);
        } else {
            canvas.center_on(cursor, slot, y, label, muted, parent_bg, false);
        }
        cursor += slot + 2;
    }
}

/// Journal content drawn straight into the shell screen: two clean paper
/// pages under a compact toolbar, with no extra inner window or footer.
fn draw_journal_integrated(
    canvas: &mut Canvas,
    app: &App,
    inner: frame::Rect,
    palette: JournalPalette,
) {
    canvas.fill_rect(
        inner.x,
        inner.y,
        inner.w,
        inner.h,
        ' ',
        theme::CREAM,
        palette.bg,
    );
    let hearth = app.journal.hearth();
    let count_parts: [(String, C, bool); 5] = [
        ("★".to_string(), palette.accent, true),
        (
            format!(
                " {}/{}   ",
                app.journal.unlocked_badges(),
                crate::game::Journal::total_badges()
            ),
            theme::CREAM,
            false,
        ),
        ("❖".to_string(), theme::MINT, true),
        (
            format!(" {}/{}   ", app.journal.looks_found(), GUIDE_LOOKS),
            theme::CREAM,
            false,
        ),
        (
            format!("♡ {}/{}", app.journal.keepsakes.len(), KEEPSAKE_LIMIT),
            theme::ROSE,
            false,
        ),
    ];
    let counts_w: i32 = count_parts
        .iter()
        .map(|(text, _, _)| text.chars().count() as i32)
        .sum();
    let counts_x = inner.x + inner.w - 2 - counts_w;
    let mut cursor = counts_x;
    for (text, color, bold) in &count_parts {
        canvas.text_on(cursor, inner.y, text, *color, palette.bg, *bold);
        cursor += text.chars().count() as i32;
    }
    let label = format!("Hearth Lv {} · {}", hearth.level, hearth.title);
    let allowed = (counts_x - (inner.x + 1) - 3).max(12);
    let text = clipped(&label, (allowed - 4).max(3) as usize);
    theme::draw_pill(
        canvas,
        inner.x + 1,
        inner.y,
        &text,
        palette.soft,
        theme::CREAM,
        palette.bg,
        true,
    );
    theme::draw_diamond_meter(
        canvas,
        inner.x + 1,
        inner.y + 1,
        12,
        fraction(hearth.xp_into, hearth.xp_span),
        palette.accent,
        palette.rule,
        palette.bg,
    );
    canvas.text_on(
        inner.x + 15,
        inner.y + 1,
        &format!("{} / {} XP to next title", hearth.xp_into, hearth.xp_span),
        theme::CREAM_MUTED,
        palette.bg,
        false,
    );

    let gap = 2;
    let side_margin = 1;
    let available = inner.w - side_margin * 2 - gap;
    let left_w = ((available * 44) / 100).clamp(30, 44);
    let right_w = available - left_w;
    let page_y = inner.y + 2;
    let page_h = inner.h - 3;
    let left = Area {
        x: inner.x + side_margin,
        y: page_y,
        w: left_w,
        h: page_h,
    };
    let right = Area {
        x: left.x + left_w + gap,
        y: page_y,
        w: right_w,
        h: page_h,
    };
    for page in [left, right] {
        canvas.fill_rect(
            page.x,
            page.y,
            page.w,
            page.h,
            ' ',
            theme::INK,
            theme::PAPER,
        );
    }
    match app.journal_view.tab {
        JournalTab::Badges => {
            draw_badge_list(canvas, app, left.inner());
            draw_badge_page(canvas, app, right.inner());
        }
        JournalTab::Guide => {
            draw_guide_list(canvas, app, left.inner());
            draw_guide_page(canvas, app, right.inner());
        }
        JournalTab::Album => {
            draw_album_list(canvas, app, left.inner());
            draw_album_page(canvas, app, right.inner());
        }
        JournalTab::Wishes => {
            draw_wish_list(canvas, app, left.inner());
            draw_wish_page(canvas, app, right.inner());
        }
    }
}

fn draw_journal_content(canvas: &mut Canvas, app: &App, palette: JournalPalette, decorated: bool) {
    let (w, h) = (canvas.width(), canvas.height());
    let compact = w < 72 || h < 20;
    let palette = if compact {
        JournalPalette::classic()
    } else {
        palette
    };
    canvas.fill_rect(0, 0, w, h, ' ', theme::CREAM, palette.bg);
    draw_backdrop(canvas, palette);
    if compact {
        draw_compact(canvas, app);
    } else {
        draw_full(canvas, app, palette, decorated);
    }
}

fn draw_backdrop(canvas: &mut Canvas, palette: JournalPalette) {
    let (w, h) = (canvas.width(), canvas.height());
    let specks: [(f64, f64, char, C); 12] = [
        (0.006, 0.22, '✦', palette.accent),
        (0.008, 0.42, '·', palette.secondary),
        (0.006, 0.64, '·', theme::CREAM_MUTED),
        (0.008, 0.84, '✦', palette.secondary),
        (0.994, 0.20, '·', theme::CREAM_MUTED),
        (0.992, 0.38, '✦', palette.accent),
        (0.994, 0.60, '·', palette.secondary),
        (0.992, 0.82, '✦', theme::ROSE),
        (0.030, 0.955, '·', palette.secondary),
        (0.965, 0.955, '✦', palette.accent),
        (0.985, 0.94, '·', theme::CREAM_MUTED),
        (0.018, 0.95, '✦', theme::CREAM_MUTED),
    ];
    for (fx, fy, ch, color) in specks {
        let x = (fx * f64::from(w - 1)).round() as i32;
        let y = (fy * f64::from(h - 1)).round() as i32;
        if (0..w).contains(&x) && (0..h).contains(&y) {
            canvas.paint(x, y, ch, color, palette.bg, false);
        }
    }
}

fn draw_compact_header(canvas: &mut Canvas, app: &App) {
    let w = canvas.width();
    canvas.text_on(1, 0, "✦", theme::GOLD, theme::TWILIGHT, true);
    canvas.text_on(3, 0, "JOURNAL", theme::CREAM, theme::TWILIGHT, true);
    let total: i32 = TAB_LABELS
        .iter()
        .map(|label| label.chars().count() as i32)
        .sum::<i32>()
        + 2 * (TAB_LABELS.len() as i32 - 1);
    let mut x = (w - 2 - total).max(14);
    for (index, label) in TAB_LABELS.iter().enumerate() {
        let tab = JournalTab::ORDER[index];
        let active = tab == app.journal_view.tab;
        let fg = if active {
            tab_bright(tab)
        } else {
            theme::CREAM_MUTED
        };
        canvas.text_on(x, 0, label, fg, theme::TWILIGHT, active);
        x += label.chars().count() as i32 + 2;
    }

    let hearth = app.journal.hearth();
    let xp = format!("XP {}/{}", hearth.xp_into, hearth.xp_span);
    let rx = (w - 1 - xp.chars().count() as i32).max(1);
    canvas.text_on(rx, 1, &xp, theme::CREAM_MUTED, theme::TWILIGHT, false);
    let lv = format!("Hearth Lv {}", hearth.level);
    let room = (rx - 4 - 3).max(6) as usize;
    canvas.text_on(1, 1, "✦", theme::GOLD, theme::TWILIGHT, true);
    canvas.text_on(3, 1, &lv, theme::GOLD, theme::TWILIGHT, true);
    let title_x = 3 + lv.chars().count() as i32;
    let title_room = room.saturating_sub(lv.chars().count() + 3);
    if title_room > 0 {
        canvas.text_on(
            title_x,
            1,
            &clipped(&format!(" · {}", hearth.title), title_room),
            theme::CREAM,
            theme::TWILIGHT,
            false,
        );
    }
}

fn draw_full_header(canvas: &mut Canvas, app: &App, palette: JournalPalette) {
    let w = canvas.width();
    canvas.text_on(2, 0, "✦", palette.accent, palette.bg, true);
    canvas.text_on(4, 0, "POCKET JOURNAL", theme::CREAM, palette.bg, true);

    let widths: Vec<i32> = TAB_LABELS
        .iter()
        .map(|label| theme::pill_width(label))
        .collect();
    let total = widths.iter().sum::<i32>() + 2 * (widths.len() as i32 - 1);
    let mut x = (w - 2 - total).max(24);
    for (index, label) in TAB_LABELS.iter().enumerate() {
        let tab = JournalTab::ORDER[index];
        let (bg, fg) = if tab == app.journal_view.tab {
            tab_palette(tab)
        } else {
            (palette.soft, theme::CREAM_MUTED)
        };
        theme::draw_pill(
            canvas,
            x,
            0,
            label,
            bg,
            fg,
            palette.bg,
            tab == app.journal_view.tab,
        );
        x += widths[index] + 2;
    }
    theme::draw_ornament_rule(
        canvas,
        2,
        1,
        w - 4,
        palette.rule,
        palette.accent,
        palette.bg,
    );

    let hearth = app.journal.hearth();
    let count_parts: [(String, C, bool); 5] = [
        ("★".to_string(), palette.accent, true),
        (
            format!(
                " {}/{}   ",
                app.journal.unlocked_badges(),
                crate::game::Journal::total_badges()
            ),
            theme::CREAM,
            false,
        ),
        ("❖".to_string(), theme::MINT, true),
        (
            format!(" {}/{}   ", app.journal.looks_found(), GUIDE_LOOKS),
            theme::CREAM,
            false,
        ),
        (
            format!("♡ {}/{}", app.journal.keepsakes.len(), KEEPSAKE_LIMIT),
            theme::ROSE,
            false,
        ),
    ];
    let counts_w: i32 = count_parts
        .iter()
        .map(|(text, _, _)| text.chars().count() as i32)
        .sum();
    let counts_x = w - 3 - counts_w;
    let mut cx = counts_x;
    for (text, color, bold) in &count_parts {
        canvas.text_on(cx, 2, text, *color, palette.bg, *bold);
        cx += text.chars().count() as i32;
    }

    let label = format!("Hearth Lv {} · {}", hearth.level, hearth.title);
    let allowed = (counts_x - 3 - 2).max(12);
    let text = clipped(&label, (allowed - 4).max(3) as usize);
    theme::draw_pill(
        canvas,
        2,
        2,
        &text,
        palette.soft,
        theme::CREAM,
        palette.bg,
        true,
    );

    theme::draw_diamond_meter(
        canvas,
        2,
        3,
        12,
        fraction(hearth.xp_into, hearth.xp_span),
        palette.accent,
        palette.rule,
        palette.bg,
    );
    canvas.text_on(
        16,
        3,
        &format!("{} / {} XP to next title", hearth.xp_into, hearth.xp_span),
        theme::CREAM_MUTED,
        palette.bg,
        false,
    );
}

fn draw_footer(canvas: &mut Canvas, y: i32) {
    draw_footer_on(canvas, y, JournalPalette::classic());
}

fn draw_footer_on(canvas: &mut Canvas, y: i32, palette: JournalPalette) {
    let w = canvas.width();
    canvas.fill_rect(0, y, w, 1, ' ', theme::CREAM, palette.deep);
    let items = [
        ("↑↓", "Select"),
        ("←→", "Tabs"),
        ("1-4", "Jump"),
        ("Esc", "Close"),
    ];
    let widths: Vec<i32> = items
        .iter()
        .map(|(key, label)| key.chars().count() as i32 + 2 + 1 + label.chars().count() as i32)
        .collect();
    let total = widths.iter().sum::<i32>() + 2 * (items.len() as i32 - 1);
    let mut x = ((w - total) / 2).max(1);
    for (key, label) in items {
        let used = theme::draw_key_hint(
            canvas,
            x,
            y,
            key,
            label,
            theme::KEYCAP_BG,
            theme::KEYCAP_FG,
            theme::CREAM_MUTED,
            palette.deep,
        );
        x += used + 2;
    }
}

/// A themed paper window: coloured corner stitches and small accents along
/// the trim keep the Journal tied to the active shell without touching the
/// writing area.
fn draw_journal_window(canvas: &mut Canvas, area: Area, palette: JournalPalette) {
    let (x, y, w, h) = (area.x, area.y, area.w, area.h);
    if w < 2 || h < 2 {
        return;
    }
    canvas.fill_rect(x, y, w, h, ' ', theme::INK, theme::PAPER);
    let right = x + w - 1;
    let bottom = y + h - 1;
    for col in x + 1..right {
        let top_edge = if (col - x) % 8 == 4 {
            palette.accent
        } else {
            palette.edge
        };
        let bottom_edge = if (col - x) % 8 == 0 {
            palette.secondary
        } else {
            palette.edge
        };
        canvas.paint(col, y, '─', top_edge, theme::PAPER, false);
        canvas.paint(col, bottom, '─', bottom_edge, theme::PAPER, false);
    }
    for row in y + 1..bottom {
        let left_edge = if (row - y) % 6 == 3 {
            palette.accent
        } else {
            palette.edge
        };
        let right_edge = if (row - y) % 6 == 0 {
            palette.secondary
        } else {
            palette.edge
        };
        canvas.paint(x, row, '│', left_edge, theme::PAPER, false);
        canvas.paint(right, row, '│', right_edge, theme::PAPER, false);
    }
    canvas.paint(x, y, '╭', palette.accent, theme::PAPER, false);
    canvas.paint(right, y, '╮', palette.accent, theme::PAPER, false);
    canvas.paint(x, bottom, '╰', palette.edge, theme::PAPER, false);
    canvas.paint(right, bottom, '╯', palette.edge, theme::PAPER, false);
    if w >= 12 {
        canvas.paint(x + w / 2, y, '✦', palette.accent, theme::PAPER, false);
        canvas.paint(
            x + w / 2,
            bottom,
            '·',
            palette.secondary,
            theme::PAPER,
            false,
        );
    }
}

fn draw_full(canvas: &mut Canvas, app: &App, palette: JournalPalette, decorated: bool) {
    let (w, h) = (canvas.width(), canvas.height());
    draw_full_header(canvas, app, palette);

    let gap = 2;
    let available = w - 4 - gap;
    let left_w = ((available * 44) / 100).clamp(30, 44);
    let right_w = available - left_w;
    let page_y = 4;
    let page_h = h - 6;
    let left = Area {
        x: 2,
        y: page_y,
        w: left_w,
        h: page_h,
    };
    let right = Area {
        x: left.x + left_w + gap,
        y: page_y,
        w: right_w,
        h: page_h,
    };
    theme::draw_paper_shadow_on(canvas, left.x, left.y, left.w, left.h, palette.bg);
    theme::draw_paper_shadow_on(canvas, right.x, right.y, right.w, right.h, palette.bg);
    if decorated {
        draw_journal_window(canvas, left, palette);
        draw_journal_window(canvas, right, palette);
    } else {
        draw_panel(
            canvas,
            left.x,
            left.y,
            left.w,
            left.h,
            theme::PAPER,
            ROSE_EDGE,
        );
        draw_panel(
            canvas,
            right.x,
            right.y,
            right.w,
            right.h,
            theme::PAPER,
            ROSE_EDGE,
        );
    }

    match app.journal_view.tab {
        JournalTab::Badges => {
            draw_badge_list(canvas, app, left.inner());
            draw_badge_page(canvas, app, right.inner());
        }
        JournalTab::Guide => {
            draw_guide_list(canvas, app, left.inner());
            draw_guide_page(canvas, app, right.inner());
        }
        JournalTab::Album => {
            draw_album_list(canvas, app, left.inner());
            draw_album_page(canvas, app, right.inner());
        }
        JournalTab::Wishes => {
            draw_wish_list(canvas, app, left.inner());
            draw_wish_page(canvas, app, right.inner());
        }
    }
    draw_footer_on(canvas, h - 1, palette);
}

// ── Sidebars ─────────────────────────────────────────────────────────────────

fn window(count: usize, selected: usize, rows: usize) -> (usize, usize) {
    if count <= rows {
        return (0, count);
    }
    let start = selected
        .saturating_sub(rows / 2)
        .min(count.saturating_sub(rows));
    (start, (start + rows).min(count))
}

fn draw_sidebar_rows(
    canvas: &mut Canvas,
    area: Area,
    rows: &[SideRow],
    selected_pos: usize,
    mut draw_item: impl FnMut(&mut Canvas, usize, i32, bool),
) {
    let content_x = area.x + 1;
    let content_w = (area.w - 2).max(8);
    let view_rows = (area.h - 1).max(1) as usize;
    let (start, end) = window(rows.len(), selected_pos, view_rows);
    for (row_index, row) in rows[start..end].iter().enumerate() {
        let y = area.y + row_index as i32;
        match row {
            SideRow::Header { label, ink } => {
                draw_section_header(canvas, content_x, y, content_w, label, *ink);
            }
            SideRow::Item(index) => draw_item(canvas, *index, y, start + row_index == selected_pos),
        }
    }
    if start > 0 {
        canvas.paint(
            area.x + area.w - 1,
            area.y,
            '▲',
            theme::GOLD_INK,
            theme::PAPER,
            true,
        );
    }
    if end < rows.len() {
        canvas.paint(
            area.x + area.w - 1,
            area.y + view_rows as i32 - 1,
            '▼',
            theme::GOLD_INK,
            theme::PAPER,
            true,
        );
    }
    theme::draw_ornament_rule(
        canvas,
        area.x,
        area.y + area.h - 1,
        area.w,
        theme::PAPER_RULE,
        theme::GOLD_INK,
        theme::PAPER,
    );
}

fn draw_section_header(canvas: &mut Canvas, x: i32, y: i32, width: i32, label: &str, ink: C) {
    canvas.paint(x, y, '◆', ink, theme::PAPER, false);
    canvas.text_on(x + 2, y, label, ink, theme::PAPER, true);
    let line_x = x + 3 + label.chars().count() as i32;
    if line_x < x + width {
        canvas.fill_rect(
            line_x,
            y,
            x + width - line_x,
            1,
            '─',
            theme::PAPER_RULE,
            theme::PAPER,
        );
    }
}

fn row_bg(selected: bool) -> C {
    if selected { ROW_SELECTED } else { theme::PAPER }
}

fn draw_row_highlight(canvas: &mut Canvas, x: i32, y: i32, width: i32, selected: bool) {
    if selected {
        theme::fill_capsule(canvas, x, y, width, ROW_SELECTED, theme::PAPER);
    }
}

fn draw_icon_chip(canvas: &mut Canvas, x: i32, y: i32, icon: &str, soft: C, ink: C, parent_bg: C) {
    let icon = icon.chars().next().unwrap_or(' ');
    canvas.paint(x, y, '▐', soft, parent_bg, false);
    canvas.paint(x + 1, y, icon, ink, soft, true);
    canvas.paint(x + 2, y, '▌', soft, parent_bg, false);
}

fn draw_cursor(canvas: &mut Canvas, x: i32, y: i32, selected: bool, bg: C) {
    if selected {
        canvas.paint(x, y, '✦', theme::GOLD_INK, bg, true);
    }
}

fn draw_list_stars(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    earned: u8,
    total: u8,
    selected: bool,
    bg: C,
) {
    let empty = if selected {
        EMPTY_STAR_SELECTED
    } else {
        EMPTY_STAR
    };
    for index in 0..total {
        let (ch, fg, bold) = if index < earned {
            ('★', theme::GOLD_INK, true)
        } else {
            ('☆', empty, false)
        };
        canvas.paint(x + i32::from(index), y, ch, fg, bg, bold);
    }
}

fn build_badge_rows() -> Vec<SideRow> {
    let mut rows = Vec::new();
    let mut category = None;
    for (index, def) in BADGES.iter().enumerate() {
        if category != Some(def.category) {
            let (_, ink) = badge_palette(def.category);
            rows.push(SideRow::Header {
                label: def.category.label(),
                ink,
            });
            category = Some(def.category);
        }
        rows.push(SideRow::Item(index));
    }
    rows
}

fn draw_badge_list(canvas: &mut Canvas, app: &App, area: Area) {
    let selected = app.journal_view.badge.min(BADGES.len() - 1);
    let rows = build_badge_rows();
    let selected_pos = rows
        .iter()
        .position(|row| matches!(row, SideRow::Item(index) if *index == selected))
        .unwrap_or(0);
    let content_x = area.x + 1;
    let content_w = area.w - 2;
    draw_sidebar_rows(
        canvas,
        area,
        &rows,
        selected_pos,
        |canvas, index, y, active| {
            let def = &BADGES[index];
            let progress = app.journal.badge_progress(def);
            let bg = row_bg(active);
            let (soft, ink) = badge_palette(def.category);
            draw_row_highlight(canvas, content_x, y, content_w, active);
            draw_cursor(canvas, content_x, y, active, bg);
            draw_icon_chip(canvas, content_x + 1, y, def.icon, soft, ink, bg);
            let sx = content_x + content_w - 3;
            let name_room = (sx - (content_x + 5) - 1).max(4) as usize;
            canvas.text_on(
                content_x + 5,
                y,
                &clipped(def.name, name_room),
                theme::INK,
                bg,
                active,
            );
            draw_list_stars(canvas, sx, y, progress.earned, progress.total, active, bg);
        },
    );
}

fn draw_guide_list(canvas: &mut Canvas, app: &App, area: Area) {
    let selected = app.journal_view.guide.min(GUIDE_LOOKS - 1);
    let mut rows = Vec::new();
    for species in crate::game::journal::GUIDE_SPECIES {
        let (_, ink) = species_palette(species);
        rows.push(SideRow::Header {
            label: species.label(),
            ink,
        });
        for palette in 0..crate::game::journal::PALETTE_NAMES.len() {
            let index = crate::game::journal::look_index(species, palette as u8).expect("look");
            rows.push(SideRow::Item(index));
        }
    }
    let selected_pos = rows
        .iter()
        .position(|row| matches!(row, SideRow::Item(index) if *index == selected))
        .unwrap_or(0);
    let content_x = area.x + 1;
    let content_w = area.w - 2;
    draw_sidebar_rows(
        canvas,
        area,
        &rows,
        selected_pos,
        |canvas, index, y, active| {
            let (species, palette) = look_slot(index).expect("look slot");
            let found = app.journal.has_look(species, palette);
            let bg = row_bg(active);
            let (soft, ink) = species_palette(species);
            let chip_bg = if found {
                look_swatch(species, palette)
            } else {
                soft
            };
            let chip_fg = if found { theme::INK } else { ink };
            draw_row_highlight(canvas, content_x, y, content_w, active);
            draw_cursor(canvas, content_x, y, active, bg);
            draw_icon_chip(
                canvas,
                content_x + 1,
                y,
                if found { "◆" } else { "?" },
                chip_bg,
                chip_fg,
                bg,
            );
            let status_x = content_x + content_w - 1;
            let name_room = (status_x - (content_x + 5) - 1).max(4) as usize;
            canvas.text_on(
                content_x + 5,
                y,
                &clipped(&look_label(species, palette), name_room),
                theme::INK,
                bg,
                active,
            );
            let (ch, fg) = if found {
                ('●', theme::GOLD_INK)
            } else {
                ('○', theme::INK_SOFT)
            };
            canvas.paint(status_x, y, ch, fg, bg, false);
        },
    );
}

fn draw_wish_list(canvas: &mut Canvas, app: &App, area: Area) {
    let selected = app.journal_view.wish.min(WISH_SLOTS - 1);
    let views = app.journal.wish_views();
    let mut rows = vec![SideRow::Header {
        label: "LITTLE WISHES",
        ink: theme::LAVENDER_INK,
    }];
    rows.extend((0..WISH_SLOTS).map(SideRow::Item));
    let selected_pos = selected + 1;
    let content_x = area.x + 1;
    let content_w = area.w - 2;
    let mut item_end = 0;
    draw_sidebar_rows(
        canvas,
        area,
        &rows,
        selected_pos,
        |canvas, index, y, active| {
            let view = &views[index];
            let bg = row_bg(active);
            draw_row_highlight(canvas, content_x, y, content_w, active);
            draw_cursor(canvas, content_x, y, active, bg);
            draw_icon_chip(
                canvas,
                content_x + 1,
                y,
                "✧",
                theme::GOLD_SOFT,
                theme::GOLD_INK,
                bg,
            );
            let progress = format!("{}/{}", view.progress, view.amount);
            let right_x = content_x + content_w - progress.chars().count() as i32;
            let name_room = (right_x - (content_x + 5) - 1).max(4) as usize;
            canvas.text_on(
                content_x + 5,
                y,
                &clipped(view.title, name_room),
                theme::INK,
                bg,
                active,
            );
            canvas.text_on(right_x, y, &progress, theme::GOLD_INK, bg, active);
            item_end = y + 1;
        },
    );
    let note_y = item_end + 2;
    if note_y + 2 < area.y + area.h - 1 {
        draw_centered_medallion(
            canvas,
            area.x + area.w / 2,
            note_y + 1,
            theme::LAVENDER_SOFT,
            theme::LAVENDER_INK,
            "✧",
            theme::LAVENDER_INK,
            "·",
        );
        canvas.center_on(
            area.x,
            area.w,
            note_y + 5,
            "No timers, no streaks.",
            theme::INK_SOFT,
            theme::PAPER,
            false,
        );
        canvas.center_on(
            area.x,
            area.w,
            note_y + 6,
            "Wishes wait for you.",
            theme::INK_SOFT,
            theme::PAPER,
            false,
        );
    }
}

fn draw_album_list(canvas: &mut Canvas, app: &App, area: Area) {
    let count = app.journal.keepsakes.len();
    let content_x = area.x + 1;
    if count == 0 {
        let top = area.y + 1;
        draw_centered_medallion(
            canvas,
            area.x + area.w / 2,
            top + 1,
            theme::ROSE_SOFT,
            theme::ROSE_INK,
            "♡",
            theme::ROSE_INK,
            "·",
        );
        canvas.center_on(
            area.x,
            area.w,
            top + 5,
            "No keepsakes yet",
            theme::INK,
            theme::PAPER,
            true,
        );
        for (index, line) in wrap(
            "When a companion's story ends, a card is kept here.",
            (area.w - 6).max(8) as usize,
            2,
        )
        .iter()
        .enumerate()
        {
            canvas.center_on(
                area.x,
                area.w,
                top + 7 + index as i32,
                line,
                theme::INK_SOFT,
                theme::PAPER,
                false,
            );
        }
        theme::draw_ornament_rule(
            canvas,
            area.x,
            area.y + area.h - 1,
            area.w,
            theme::PAPER_RULE,
            theme::GOLD_INK,
            theme::PAPER,
        );
        return;
    }

    let selected = app.journal_view.album.min(count - 1);
    let mut rows = vec![SideRow::Header {
        label: "REMEMBERED",
        ink: theme::ROSE_INK,
    }];
    rows.extend((0..count).map(SideRow::Item));
    let content_w = area.w - 2;
    draw_sidebar_rows(
        canvas,
        area,
        &rows,
        selected + 1,
        |canvas, index, y, active| {
            let kept = &app.journal.keepsakes[index];
            let bg = row_bg(active);
            let (soft, ink) = species_palette(kept.species);
            draw_row_highlight(canvas, content_x, y, content_w, active);
            draw_cursor(canvas, content_x, y, active, bg);
            draw_icon_chip(canvas, content_x + 1, y, "♡", soft, ink, bg);
            let generation = format!("G{}", kept.generation);
            let right_x = content_x + content_w - generation.chars().count() as i32;
            let name_room = (right_x - (content_x + 5) - 1).max(4) as usize;
            canvas.text_on(
                content_x + 5,
                y,
                &clipped(&kept.name, name_room),
                theme::INK,
                bg,
                active,
            );
            canvas.text_on(right_x, y, &generation, theme::INK_SOFT, bg, false);
        },
    );
}

// ── Full detail pages ────────────────────────────────────────────────────────

fn fraction(value: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        (value as f64 / total as f64).clamp(0.0, 1.0)
    }
}

fn draw_page_pill(canvas: &mut Canvas, area: Area, y: i32, text: &str, bg: C, fg: C) {
    let text = clipped(text, (area.w - 8).max(4) as usize);
    let width = theme::pill_width(&text);
    let x = area.x + ((area.w - width) / 2).max(0);
    theme::draw_pill(canvas, x, y, &text, bg, fg, theme::PAPER, true);
}

#[allow(clippy::too_many_arguments)]
fn draw_centered_medallion(
    canvas: &mut Canvas,
    center_x: i32,
    y: i32,
    bg: C,
    border: C,
    icon: &str,
    icon_fg: C,
    ornament: &str,
) {
    let x = center_x - 4;
    let icon = icon.chars().next().unwrap_or(' ');
    let ornament = ornament.chars().next().unwrap_or(' ');
    draw_panel(canvas, x, y, 9, 3, bg, border);
    canvas.paint(x + 2, y + 1, ornament, border, bg, false);
    canvas.paint(x + 4, y + 1, icon, icon_fg, bg, true);
    canvas.paint(x + 6, y + 1, ornament, border, bg, false);
}

fn draw_centered_track(
    canvas: &mut Canvas,
    area: Area,
    y: i32,
    desired: i32,
    fraction: f64,
    fill: C,
) {
    let width = desired.min((area.w - 10).max(12));
    let x = area.x + (area.w - width) / 2;
    theme::draw_track_bar(
        canvas,
        x,
        y,
        width,
        fraction,
        fill,
        TRACK_EMPTY,
        theme::PAPER,
    );
}

fn draw_detail_stars(canvas: &mut Canvas, area: Area, y: i32, earned: u8, total: u8, count: &str) {
    let stars_w = i32::from(total) * 2 - 1;
    let count_w = count.chars().count() as i32;
    let total_w = stars_w + 2 + count_w;
    let start = area.x + ((area.w - total_w) / 2).max(0);
    for index in 0..total {
        let (ch, fg) = if index < earned {
            ('★', theme::GOLD_INK)
        } else {
            ('☆', EMPTY_STAR)
        };
        canvas.paint(
            start + i32::from(index) * 2,
            y,
            ch,
            fg,
            theme::PAPER,
            index < earned,
        );
    }
    canvas.text_on(
        start + stars_w + 2,
        y,
        count,
        theme::INK,
        theme::PAPER,
        false,
    );
}

fn draw_page_rule(canvas: &mut Canvas, area: Area) {
    theme::draw_ornament_rule(
        canvas,
        area.x + 2,
        area.y + area.h - 1,
        area.w - 4,
        theme::PAPER_RULE,
        theme::GOLD_INK,
        theme::PAPER,
    );
}

fn draw_badge_page(canvas: &mut Canvas, app: &App, area: Area) {
    let index = app.journal_view.badge.min(BADGES.len() - 1);
    let def = &BADGES[index];
    let progress = app.journal.badge_progress(def);
    let (soft, ink) = badge_palette(def.category);
    let roomy = area.h >= 16;
    let content_w = (area.w - 8).max(8) as usize;

    let label = if progress.complete {
        format!("{} · ALL TIERS EARNED", def.category.label())
    } else {
        format!(
            "{} · {} OF {} EARNED",
            def.category.label(),
            progress.earned,
            progress.total
        )
    };
    draw_page_pill(canvas, area, area.y, &label, soft, ink);

    let med_y = area.y + if roomy { 2 } else { 1 };
    draw_centered_medallion(
        canvas,
        area.x + area.w / 2,
        med_y,
        soft,
        ink,
        def.icon,
        ink,
        "·",
    );
    let name_y = med_y + 4;
    canvas.center_on(
        area.x,
        area.w,
        name_y,
        def.name,
        theme::INK,
        theme::PAPER,
        true,
    );
    let count = if progress.complete {
        format!("{} earned", progress.value)
    } else {
        format!("{} / {}", progress.value, progress.target)
    };
    draw_detail_stars(
        canvas,
        area,
        name_y + 1,
        progress.earned,
        progress.total,
        &count,
    );

    for (line_index, line) in wrap(def.description, content_w, 2).iter().enumerate() {
        canvas.center_on(
            area.x,
            area.w,
            name_y + 3 + line_index as i32,
            line,
            theme::INK,
            theme::PAPER,
            false,
        );
    }

    let bar_y = if roomy {
        area.y + area.h - 5
    } else {
        area.y + 10
    };
    let bar_fraction = if progress.complete {
        1.0
    } else {
        fraction(u64::from(progress.value), u64::from(progress.target))
    };
    draw_centered_track(canvas, area, bar_y, 22, bar_fraction, ink);
    let hint = if progress.complete {
        "Every tier earned — beautifully done.".to_string()
    } else {
        format!(
            "Next ★ at {} · {} to go",
            progress.target,
            progress.target.saturating_sub(progress.value)
        )
    };
    canvas.center_on(
        area.x,
        area.w,
        bar_y + 1,
        &clipped(&hint, (area.w - 6).max(8) as usize),
        theme::INK_SOFT,
        theme::PAPER,
        false,
    );
    if roomy {
        for (line_index, line) in wrap(def.flavor, content_w, 2).iter().enumerate() {
            canvas.center_on(
                area.x,
                area.w,
                bar_y + 2 + line_index as i32,
                line,
                theme::INK_SOFT,
                theme::PAPER,
                false,
            );
        }
        draw_page_rule(canvas, area);
    }
}

fn draw_guide_page(canvas: &mut Canvas, app: &App, area: Area) {
    let index = app.journal_view.guide.min(GUIDE_LOOKS - 1);
    let (species, palette) = look_slot(index).expect("guide slot");
    let found = app.journal.has_look(species, palette);
    let (soft, ink) = species_palette(species);
    let roomy = area.h >= 16;
    let content_w = (area.w - 8).max(8) as usize;

    draw_page_pill(
        canvas,
        area,
        area.y,
        &format!("FIELD GUIDE · LOOK {:02} OF {GUIDE_LOOKS}", index + 1),
        soft,
        ink,
    );
    let med_y = area.y + if roomy { 2 } else { 1 };
    let (med_bg, med_fg) = if found {
        (look_swatch(species, palette), theme::INK)
    } else {
        (GUIDE_LOCKED_BG, theme::INK_SOFT)
    };
    draw_centered_medallion(
        canvas,
        area.x + area.w / 2,
        med_y,
        med_bg,
        ink,
        if found { "◆" } else { "?" },
        med_fg,
        if found { "✦" } else { "·" },
    );
    let name_y = med_y + 4;
    let label = look_label(species, palette);
    canvas.center_on(
        area.x,
        area.w,
        name_y,
        &label,
        theme::INK,
        theme::PAPER,
        true,
    );
    let status = if found {
        "Discovered"
    } else {
        "Not yet discovered"
    };
    canvas.center_on(
        area.x,
        area.w,
        name_y + 1,
        status,
        if found {
            theme::GOLD_INK
        } else {
            theme::INK_SOFT
        },
        theme::PAPER,
        found,
    );

    let hint = if found {
        "A lovely look for your album."
    } else {
        "Raise this companion form to Adult to discover the look."
    };
    for (line_index, line) in wrap(hint, content_w, 2).iter().enumerate() {
        canvas.center_on(
            area.x,
            area.w,
            name_y + 3 + line_index as i32,
            line,
            theme::INK,
            theme::PAPER,
            false,
        );
    }

    let bar_y = if roomy {
        area.y + area.h - 5
    } else {
        area.y + 10
    };
    draw_centered_track(
        canvas,
        area,
        bar_y,
        22,
        fraction(u64::from(app.journal.looks_found()), GUIDE_LOOKS as u64),
        ink,
    );
    let found_count = app.journal.looks_found();
    canvas.center_on(
        area.x,
        area.w,
        bar_y + 1,
        &format!(
            "Look {} of {GUIDE_LOOKS} · {found_count}/{GUIDE_LOOKS} found",
            index + 1
        ),
        theme::INK_SOFT,
        theme::PAPER,
        false,
    );
    if roomy {
        let flavor = if found {
            "Every companion wears the meadow a little differently."
        } else {
            "Every companion rolls one of six meadow tints."
        };
        for (line_index, line) in wrap(flavor, content_w, 2).iter().enumerate() {
            canvas.center_on(
                area.x,
                area.w,
                bar_y + 2 + line_index as i32,
                line,
                theme::INK_SOFT,
                theme::PAPER,
                false,
            );
        }
        draw_page_rule(canvas, area);
    }
}

fn draw_wish_page(canvas: &mut Canvas, app: &App, area: Area) {
    let index = app.journal_view.wish.min(WISH_SLOTS - 1);
    let view = app.journal.wish_views()[index];
    let def = view.kind.def();
    let roomy = area.h >= 16;
    let content_w = (area.w - 8).max(8) as usize;

    draw_page_pill(
        canvas,
        area,
        area.y,
        &format!(
            "LITTLE WISHES · {} COMPLETED",
            app.journal.stats.wishes_done
        ),
        theme::LAVENDER_SOFT,
        theme::LAVENDER_INK,
    );
    let med_y = area.y + if roomy { 2 } else { 1 };
    draw_centered_medallion(
        canvas,
        area.x + area.w / 2,
        med_y,
        theme::GOLD_SOFT,
        theme::GOLD_INK,
        "✧",
        theme::GOLD_INK,
        "·",
    );
    let name_y = med_y + 4;
    canvas.center_on(
        area.x,
        area.w,
        name_y,
        def.title,
        theme::INK,
        theme::PAPER,
        true,
    );
    canvas.center_on(
        area.x,
        area.w,
        name_y + 1,
        &format!("+{} XP when complete", view.xp),
        theme::GOLD_INK,
        theme::PAPER,
        true,
    );
    for (line_index, line) in wrap(def.hint, content_w, 2).iter().enumerate() {
        canvas.center_on(
            area.x,
            area.w,
            name_y + 3 + line_index as i32,
            line,
            theme::INK,
            theme::PAPER,
            false,
        );
    }

    let bar_y = if roomy {
        area.y + area.h - 5
    } else {
        area.y + 10
    };
    draw_centered_track(
        canvas,
        area,
        bar_y,
        22,
        fraction(u64::from(view.progress), u64::from(view.amount)),
        theme::GOLD_INK,
    );
    canvas.center_on(
        area.x,
        area.w,
        bar_y + 1,
        &format!(
            "Wish {} of {WISH_SLOTS} · {}/{}",
            index + 1,
            view.progress,
            view.amount
        ),
        theme::INK_SOFT,
        theme::PAPER,
        false,
    );
    if roomy {
        for (line_index, line) in wrap("No timers, no streaks. Wishes wait for you.", content_w, 2)
            .iter()
            .enumerate()
        {
            canvas.center_on(
                area.x,
                area.w,
                bar_y + 2 + line_index as i32,
                line,
                theme::INK_SOFT,
                theme::PAPER,
                false,
            );
        }
        draw_page_rule(canvas, area);
    }
}

fn draw_album_page(canvas: &mut Canvas, app: &App, area: Area) {
    let roomy = area.h >= 16;
    let content_w = (area.w - 8).max(8) as usize;
    let count = app.journal.keepsakes.len();
    let med_y = area.y + if roomy { 2 } else { 1 };

    if count == 0 {
        draw_page_pill(
            canvas,
            area,
            area.y,
            "KEEPSAKE ALBUM",
            theme::ROSE_SOFT,
            theme::ROSE_INK,
        );
        draw_centered_medallion(
            canvas,
            area.x + area.w / 2,
            med_y,
            theme::ROSE_SOFT,
            theme::ROSE_INK,
            "♡",
            theme::ROSE_INK,
            "·",
        );
        let name_y = med_y + 4;
        canvas.center_on(
            area.x,
            area.w,
            name_y,
            "No keepsakes yet",
            theme::INK,
            theme::PAPER,
            true,
        );
        for (line_index, line) in wrap(
            "When a companion's story ends, their card is kept here.",
            content_w,
            2,
        )
        .iter()
        .enumerate()
        {
            canvas.center_on(
                area.x,
                area.w,
                name_y + 3 + line_index as i32,
                line,
                theme::INK,
                theme::PAPER,
                false,
            );
        }
        if roomy {
            canvas.center_on(
                area.x,
                area.w,
                area.y + area.h - 3,
                "A little light stays with you.",
                theme::INK_SOFT,
                theme::PAPER,
                false,
            );
            draw_page_rule(canvas, area);
        }
        return;
    }

    let index = app.journal_view.album.min(count - 1);
    let kept = &app.journal.keepsakes[index];
    draw_page_pill(
        canvas,
        area,
        area.y,
        &format!("KEEPSAKE ALBUM · {} OF {count}", index + 1),
        theme::ROSE_SOFT,
        theme::ROSE_INK,
    );
    draw_centered_medallion(
        canvas,
        area.x + area.w / 2,
        med_y,
        look_swatch(kept.species, kept.palette),
        theme::INK,
        "♡",
        theme::ROSE_INK,
        "·",
    );
    let name_y = med_y + 4;
    canvas.center_on(
        area.x,
        area.w,
        name_y,
        &kept.name,
        theme::INK,
        theme::PAPER,
        true,
    );
    let tagline = format!(
        "Gen {} · {} {}",
        kept.generation,
        kept.palette_name(),
        kept.species.label()
    );
    canvas.center_on(
        area.x,
        area.w,
        name_y + 1,
        &clipped(&tagline, content_w),
        theme::INK_SOFT,
        theme::PAPER,
        false,
    );
    let lived = format!(
        "Lived {} and reached the {} stage.",
        format_age(kept.age_secs as f64),
        kept.stage.label()
    );
    for (line_index, line) in wrap(&lived, content_w, 2).iter().enumerate() {
        canvas.center_on(
            area.x,
            area.w,
            name_y + 3 + line_index as i32,
            line,
            theme::INK,
            theme::PAPER,
            false,
        );
    }
    let cause_y = if roomy { name_y + 6 } else { area.y + 10 };
    canvas.center_on(
        area.x,
        area.w,
        cause_y,
        &format!("Cause: {}", kept.death.label()),
        theme::INK_SOFT,
        theme::PAPER,
        false,
    );
    if roomy {
        canvas.center_on(
            area.x,
            area.w,
            area.y + area.h - 3,
            "A little light stays with you.",
            theme::INK_SOFT,
            theme::PAPER,
            false,
        );
        draw_page_rule(canvas, area);
    }
}

// ── Compact single-page cards (50 x 13 and similar) ──────────────────────────

fn draw_compact(canvas: &mut Canvas, app: &App) {
    let (w, h) = (canvas.width(), canvas.height());
    draw_compact_header(canvas, app);
    let page_x = 1;
    let page_y = 2;
    let page_w = w - 2;
    let page_h = h - 3;
    draw_panel(
        canvas,
        page_x,
        page_y,
        page_w,
        page_h,
        theme::PAPER,
        ROSE_EDGE,
    );
    let area = Area {
        x: page_x + 1,
        y: page_y + 1,
        w: page_w - 2,
        h: page_h - 2,
    };
    match app.journal_view.tab {
        JournalTab::Badges => compact_badges(canvas, app, area),
        JournalTab::Guide => compact_guide(canvas, app, area),
        JournalTab::Album => compact_album(canvas, app, area),
        JournalTab::Wishes => compact_wishes(canvas, app, area),
    }
    draw_footer(canvas, h - 1);
}

fn compact_header_row(canvas: &mut Canvas, area: Area, pill: &str, bg: C, fg: C, right: &str) {
    let right_w = right.chars().count() as i32;
    let room = (area.w - right_w - 2 - 4).max(6) as usize;
    let text = clipped(pill, room);
    theme::draw_pill(
        canvas,
        area.x + 2,
        area.y,
        &text,
        bg,
        fg,
        theme::PAPER,
        true,
    );
    if !right.is_empty() {
        canvas.text_on(
            area.x + area.w - 2 - right_w,
            area.y,
            right,
            theme::INK_SOFT,
            theme::PAPER,
            false,
        );
    }
}

fn compact_rule(canvas: &mut Canvas, area: Area, y: i32) {
    theme::draw_ornament_rule(
        canvas,
        area.x + 2,
        y,
        area.w - 4,
        theme::PAPER_RULE,
        theme::GOLD_INK,
        theme::PAPER,
    );
}

fn compact_neighbors(
    canvas: &mut Canvas,
    area: Area,
    y: i32,
    prev: Option<&str>,
    next: Option<&str>,
) {
    let width = (area.w - 4).max(8) as usize;
    if let Some(prev) = prev {
        let text = clipped(&format!("▲ {prev}"), width);
        canvas.text_on(area.x + 2, y, &text, theme::INK_SOFT, theme::PAPER, false);
    }
    if let Some(next) = next {
        let text = clipped(&format!("{next} ▼"), width);
        let x = area.x + area.w - 2 - text.chars().count() as i32;
        canvas.text_on(x, y + 1, &text, theme::INK_SOFT, theme::PAPER, false);
    }
}

fn compact_badges(canvas: &mut Canvas, app: &App, area: Area) {
    let index = app.journal_view.badge.min(BADGES.len() - 1);
    let def = &BADGES[index];
    let progress = app.journal.badge_progress(def);
    let (soft, ink) = badge_palette(def.category);
    let title = if progress.complete {
        format!("{} · ALL TIERS", def.category.label())
    } else {
        format!(
            "{} · {}/{} TIERS",
            def.category.label(),
            progress.earned,
            progress.total
        )
    };
    compact_header_row(
        canvas,
        area,
        &title,
        soft,
        ink,
        &format!("{:02}/{}", index + 1, BADGES.len()),
    );

    let y = area.y + 1;
    let x = area.x + 2;
    let content_w = area.w - 4;
    theme::draw_pill(canvas, x, y, def.icon, soft, ink, theme::PAPER, true);
    let sx = x + content_w - i32::from(progress.total);
    let name_room = (sx - (x + 6) - 1).max(4) as usize;
    canvas.text_on(
        x + 6,
        y,
        &clipped(def.name, name_room),
        theme::INK,
        theme::PAPER,
        true,
    );
    draw_list_stars(
        canvas,
        sx,
        y,
        progress.earned,
        progress.total,
        false,
        theme::PAPER,
    );

    canvas.text_on(
        x,
        area.y + 2,
        &clipped(def.description, content_w.max(4) as usize),
        theme::INK_SOFT,
        theme::PAPER,
        false,
    );
    let bar_fraction = if progress.complete {
        1.0
    } else {
        fraction(u64::from(progress.value), u64::from(progress.target))
    };
    theme::draw_track_bar(
        canvas,
        x,
        area.y + 3,
        18,
        bar_fraction,
        ink,
        TRACK_EMPTY,
        theme::PAPER,
    );
    let count = if progress.complete {
        format!("{} earned", progress.value)
    } else {
        format!("{} / {}", progress.value, progress.target)
    };
    canvas.text_on(x + 20, area.y + 3, &count, theme::INK, theme::PAPER, true);
    let hint = if progress.complete {
        "Every tier earned — beautifully done.".to_string()
    } else {
        format!(
            "Next ★ at {} · {} to go",
            progress.target,
            progress.target.saturating_sub(progress.value)
        )
    };
    canvas.text_on(
        x,
        area.y + 4,
        &clipped(&hint, content_w.max(4) as usize),
        theme::INK_SOFT,
        theme::PAPER,
        false,
    );
    compact_rule(canvas, area, area.y + 5);
    let prev = &BADGES[(index + BADGES.len() - 1) % BADGES.len()].name;
    let next = &BADGES[(index + 1) % BADGES.len()].name;
    compact_neighbors(canvas, area, area.y + 6, Some(prev), Some(next));
}

fn compact_guide(canvas: &mut Canvas, app: &App, area: Area) {
    let index = app.journal_view.guide.min(GUIDE_LOOKS - 1);
    let (species, palette) = look_slot(index).expect("guide slot");
    let found = app.journal.has_look(species, palette);
    let (soft, ink) = species_palette(species);
    let found_count = app.journal.looks_found();
    compact_header_row(
        canvas,
        area,
        &format!("FIELD GUIDE · LOOK {:02} OF {GUIDE_LOOKS}", index + 1),
        soft,
        ink,
        &format!("{found_count}/{GUIDE_LOOKS}"),
    );

    let y = area.y + 1;
    let x = area.x + 2;
    let content_w = area.w - 4;
    let (chip_bg, chip_fg) = if found {
        (look_swatch(species, palette), theme::INK)
    } else {
        (GUIDE_LOCKED_BG, theme::INK_SOFT)
    };
    theme::draw_pill(
        canvas,
        x,
        y,
        if found { "◆" } else { "?" },
        chip_bg,
        chip_fg,
        theme::PAPER,
        true,
    );
    let status = if found { "Found" } else { "Locked" };
    let status_x = x + content_w - status.chars().count() as i32;
    let name_room = (status_x - (x + 6) - 1).max(4) as usize;
    canvas.text_on(
        x + 6,
        y,
        &clipped(&look_label(species, palette), name_room),
        theme::INK,
        theme::PAPER,
        true,
    );
    canvas.text_on(
        status_x,
        y,
        status,
        if found {
            theme::GOLD_INK
        } else {
            theme::INK_SOFT
        },
        theme::PAPER,
        found,
    );

    let hint = if found {
        "A lovely look for your album."
    } else {
        "Reach Adult to discover this look."
    };
    canvas.text_on(
        x,
        area.y + 2,
        &clipped(hint, content_w.max(4) as usize),
        theme::INK_SOFT,
        theme::PAPER,
        false,
    );
    theme::draw_track_bar(
        canvas,
        x,
        area.y + 3,
        18,
        fraction(u64::from(found_count), GUIDE_LOOKS as u64),
        ink,
        TRACK_EMPTY,
        theme::PAPER,
    );
    canvas.text_on(
        x + 20,
        area.y + 3,
        &format!("{found_count}/{GUIDE_LOOKS} found"),
        theme::INK,
        theme::PAPER,
        true,
    );
    canvas.text_on(
        x,
        area.y + 4,
        &clipped(
            &format!("{} form · {} tint", species.label(), palette_name(palette)),
            content_w.max(4) as usize,
        ),
        theme::INK_SOFT,
        theme::PAPER,
        false,
    );
    compact_rule(canvas, area, area.y + 5);
    let prev = look_slot((index + GUIDE_LOOKS - 1) % GUIDE_LOOKS).expect("prev look");
    let next = look_slot((index + 1) % GUIDE_LOOKS).expect("next look");
    let prev_label = look_label(prev.0, prev.1);
    let next_label = look_label(next.0, next.1);
    compact_neighbors(
        canvas,
        area,
        area.y + 6,
        Some(&prev_label),
        Some(&next_label),
    );
}

fn compact_wishes(canvas: &mut Canvas, app: &App, area: Area) {
    let index = app.journal_view.wish.min(WISH_SLOTS - 1);
    let views = app.journal.wish_views();
    let view = views[index];
    compact_header_row(
        canvas,
        area,
        &format!("LITTLE WISHES · {} DONE", app.journal.stats.wishes_done),
        theme::LAVENDER_SOFT,
        theme::LAVENDER_INK,
        &format!("Wish {}/{}", index + 1, WISH_SLOTS),
    );

    let y = area.y + 1;
    let x = area.x + 2;
    let content_w = area.w - 4;
    theme::draw_pill(
        canvas,
        x,
        y,
        "✧",
        theme::GOLD_SOFT,
        theme::GOLD_INK,
        theme::PAPER,
        true,
    );
    let progress = format!("{}/{}", view.progress, view.amount);
    let progress_x = x + content_w - progress.chars().count() as i32;
    let name_room = (progress_x - (x + 6) - 1).max(4) as usize;
    canvas.text_on(
        x + 6,
        y,
        &clipped(view.title, name_room),
        theme::INK,
        theme::PAPER,
        true,
    );
    canvas.text_on(
        progress_x,
        y,
        &progress,
        theme::GOLD_INK,
        theme::PAPER,
        true,
    );

    canvas.text_on(
        x,
        area.y + 2,
        &clipped(view.kind.def().hint, content_w.max(4) as usize),
        theme::INK_SOFT,
        theme::PAPER,
        false,
    );
    theme::draw_track_bar(
        canvas,
        x,
        area.y + 3,
        18,
        fraction(u64::from(view.progress), u64::from(view.amount)),
        theme::GOLD_INK,
        TRACK_EMPTY,
        theme::PAPER,
    );
    canvas.text_on(
        x + 20,
        area.y + 3,
        &format!("+{} XP", view.xp),
        theme::GOLD_INK,
        theme::PAPER,
        true,
    );
    canvas.text_on(
        x,
        area.y + 4,
        "No timers. Wishes wait for you.",
        theme::INK_SOFT,
        theme::PAPER,
        false,
    );
    compact_rule(canvas, area, area.y + 5);
    let prev = views[(index + WISH_SLOTS - 1) % WISH_SLOTS].title;
    let next = views[(index + 1) % WISH_SLOTS].title;
    compact_neighbors(canvas, area, area.y + 6, Some(prev), Some(next));
}

fn compact_album(canvas: &mut Canvas, app: &App, area: Area) {
    let count = app.journal.keepsakes.len();
    let y = area.y + 1;
    let x = area.x + 2;
    let content_w = area.w - 4;
    if count == 0 {
        compact_header_row(
            canvas,
            area,
            "KEEPSAKE ALBUM",
            theme::ROSE_SOFT,
            theme::ROSE_INK,
            &format!("0/{KEEPSAKE_LIMIT}"),
        );
        theme::draw_pill(
            canvas,
            x,
            y,
            "♡",
            theme::ROSE_SOFT,
            theme::ROSE_INK,
            theme::PAPER,
            true,
        );
        canvas.text_on(x + 6, y, "No keepsakes yet", theme::INK, theme::PAPER, true);
        canvas.text_on(
            x,
            area.y + 2,
            "Every remembered companion is kept here.",
            theme::INK_SOFT,
            theme::PAPER,
            false,
        );
        theme::draw_track_bar(
            canvas,
            x,
            area.y + 3,
            18,
            0.0,
            theme::ROSE_INK,
            TRACK_EMPTY,
            theme::PAPER,
        );
        canvas.text_on(
            x + 20,
            area.y + 3,
            &format!("0/{KEEPSAKE_LIMIT}"),
            theme::INK,
            theme::PAPER,
            true,
        );
        canvas.text_on(
            x,
            area.y + 4,
            "A little light stays with you.",
            theme::INK_SOFT,
            theme::PAPER,
            false,
        );
        compact_rule(canvas, area, area.y + 5);
        return;
    }

    let index = app.journal_view.album.min(count - 1);
    let kept = &app.journal.keepsakes[index];
    let soft = look_swatch(kept.species, kept.palette);
    compact_header_row(
        canvas,
        area,
        &format!("KEEPSAKE ALBUM · {} OF {count}", index + 1),
        theme::ROSE_SOFT,
        theme::ROSE_INK,
        &format!("G{}", kept.generation),
    );
    theme::draw_pill(canvas, x, y, "♡", soft, theme::INK, theme::PAPER, true);
    canvas.text_on(
        x + 6,
        y,
        &clipped(&kept.name, (content_w - 6).max(4) as usize),
        theme::INK,
        theme::PAPER,
        true,
    );
    canvas.text_on(
        x,
        area.y + 2,
        &clipped(
            &format!(
                "{} {} · {}",
                kept.palette_name(),
                kept.species.label(),
                kept.stage.label()
            ),
            content_w.max(4) as usize,
        ),
        theme::INK,
        theme::PAPER,
        false,
    );
    canvas.text_on(
        x,
        area.y + 3,
        &clipped(
            &format!(
                "Lived {} · {}",
                format_age(kept.age_secs as f64),
                kept.death.label()
            ),
            content_w.max(4) as usize,
        ),
        theme::INK_SOFT,
        theme::PAPER,
        false,
    );
    canvas.text_on(
        x,
        area.y + 4,
        "A little light stays with you.",
        theme::INK_SOFT,
        theme::PAPER,
        false,
    );
    compact_rule(canvas, area, area.y + 5);
    if count > 1 {
        let prev = &app.journal.keepsakes[(index + count - 1) % count].name;
        let next = &app.journal.keepsakes[(index + 1) % count].name;
        compact_neighbors(canvas, area, area.y + 6, Some(prev), Some(next));
    }
}

/// Word-wrap text into at most `max_lines` lines of `width` characters.
fn wrap(text: &str, width: usize, max_lines: usize) -> Vec<String> {
    let width = width.max(4);
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut truncated = false;
    for word in text.split_whitespace() {
        let extra = usize::from(!current.is_empty());
        if !current.is_empty() && current.chars().count() + extra + word.chars().count() > width {
            lines.push(std::mem::take(&mut current));
            if lines.len() == max_lines {
                truncated = true;
                break;
            }
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !truncated && !current.is_empty() && lines.len() < max_lines {
        lines.push(current);
    }
    if truncated && let Some(last) = lines.last_mut() {
        let keep = width.saturating_sub(3);
        if last.chars().count() > keep {
            *last = last.chars().take(keep).collect();
        }
        last.push_str("...");
    }
    lines
}
