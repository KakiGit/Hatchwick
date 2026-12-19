//! The Catch the Stars result card: a warm postcard laid over the frozen
//! night meadow, using the same scrapbook language as the Pocket Journal.

use crossterm::style::Color as C;

use super::scene;
use super::theme;
use super::{Canvas, clipped, draw_panel, reduced_motion};
use crate::app::{App, ResultView};
use crate::game::star_bar;
use termforge::EngineGraphics;

pub(crate) fn draw_result(
    canvas: &mut Canvas,
    app: &App,
    color: bool,
    graphics: &mut EngineGraphics,
) {
    let w = canvas.width();
    let h = canvas.height();
    canvas.fill_rect(0, 0, w, h, ' ', theme::CREAM, theme::TWILIGHT_DEEP);
    let Some(view) = app.mini_result.as_ref() else {
        return;
    };
    scene::draw_minigame_scene(
        canvas,
        graphics,
        0,
        h,
        &view.field,
        app.anim_time,
        color,
        reduced_motion(),
    );
    if w < 72 || h < 20 {
        draw_compact(canvas, app, view);
    } else {
        draw_full(canvas, app, view);
    }
    draw_footer(canvas, h - 1);
}

fn rating_phrase(rating: u32) -> &'static str {
    match rating {
        0 => "A gentle start",
        1 => "A lovely round!",
        2 => "Wonderful catching!",
        _ => "Meadow legend!",
    }
}

fn draw_full(canvas: &mut Canvas, app: &App, view: &ResultView) {
    let (w, h) = (canvas.width(), canvas.height());
    let panel_w = (w - 10).clamp(58, 72);
    let panel_h = (h - 7).clamp(14, 16);
    let x = (w - panel_w) / 2;
    let y = (h - panel_h) / 2;
    theme::draw_paper_shadow(canvas, x, y, panel_w, panel_h);
    draw_panel(
        canvas,
        x,
        y,
        panel_w,
        panel_h,
        theme::PAPER,
        theme::rgb(0xF0B7C8),
    );
    let ix = x + 3;
    let iw = panel_w - 6;
    let iy = y + 1;

    center_pill(
        canvas,
        ix,
        iw,
        iy,
        "TIME'S UP",
        theme::ROSE_SOFT,
        theme::ROSE_INK,
    );
    canvas.center_on(
        ix,
        iw,
        iy + 1,
        rating_phrase(view.rating),
        theme::INK,
        theme::PAPER,
        false,
    );
    draw_headline(canvas, ix, iw, iy + 3, view, false);
    if view.new_best {
        center_pill(
            canvas,
            ix,
            iw,
            iy + 4,
            "NEW BEST",
            theme::GOLD_SOFT,
            theme::GOLD_INK,
        );
    }

    let stats = clipped(
        &format!(
            "Fruit {}   ·   Stars {}   ·   Gold {}   ·   Rocks {}",
            view.summary.fruit, view.summary.stars, view.summary.golden, view.summary.rocks
        ),
        iw.max(1) as usize,
    );
    canvas.center_on(ix, iw, iy + 6, &stats, theme::INK, theme::PAPER, false);
    let best = clipped(
        &format!(
            "Best combo x{}   ·   Personal best {}",
            view.summary.best_combo,
            app.journal.best_score()
        ),
        iw.max(1) as usize,
    );
    canvas.center_on(ix, iw, iy + 7, &best, theme::INK_SOFT, theme::PAPER, false);

    theme::draw_ornament_rule(
        canvas,
        ix,
        iy + 9,
        iw,
        theme::PAPER_RULE,
        theme::GOLD_INK,
        theme::PAPER,
    );
    let available = (panel_h - 12).max(0) as usize;
    draw_notes(
        canvas,
        view,
        ix,
        iw,
        iy + 10,
        available,
        "A little starlight for the Journal.",
    );
}

fn draw_compact(canvas: &mut Canvas, app: &App, view: &ResultView) {
    let (w, h) = (canvas.width(), canvas.height());
    let x = 2;
    let y = 1;
    let panel_w = w - 4;
    let panel_h = h - 3;
    draw_panel(
        canvas,
        x,
        y,
        panel_w,
        panel_h,
        theme::PAPER,
        theme::rgb(0xF0B7C8),
    );
    let ix = x + 2;
    let iw = panel_w - 4;
    let iy = y + 1;
    let max_w = iw.max(1) as usize;

    center_pill(
        canvas,
        ix,
        iw,
        iy,
        "TIME'S UP",
        theme::ROSE_SOFT,
        theme::ROSE_INK,
    );
    draw_headline(canvas, ix, iw, iy + 1, view, true);

    let stats = clipped(
        &format!(
            "Fruit {}  ·  Stars {}  ·  Gold {}  ·  Rocks {}",
            view.summary.fruit, view.summary.stars, view.summary.golden, view.summary.rocks
        ),
        max_w,
    );
    canvas.center_on(ix, iw, iy + 2, &stats, theme::INK, theme::PAPER, false);
    let mut summary = String::new();
    if view.new_best {
        summary.push_str("NEW BEST  ·  ");
    }
    summary.push_str(&format!(
        "Combo x{}  ·  Best {}",
        view.summary.best_combo,
        app.journal.best_score()
    ));
    let summary_color = if view.new_best {
        theme::GOLD_INK
    } else {
        theme::INK_SOFT
    };
    canvas.center_on(
        ix,
        iw,
        iy + 3,
        &clipped(&summary, max_w),
        summary_color,
        theme::PAPER,
        view.new_best,
    );

    let available = (panel_h - 7).max(0) as usize;
    draw_notes(
        canvas,
        view,
        ix,
        iw,
        iy + 5,
        available,
        "A little starlight for the Journal.",
    );
}

fn center_pill(canvas: &mut Canvas, x: i32, width: i32, y: i32, text: &str, bg: C, fg: C) {
    let pill_w = theme::pill_width(text);
    let px = x + ((width - pill_w) / 2).max(0);
    theme::draw_pill(canvas, px, y, text, bg, fg, theme::PAPER, true);
}

fn draw_stars(canvas: &mut Canvas, x: i32, y: i32, rating: u32, spaced: bool) -> i32 {
    let stars = star_bar(rating);
    let mut cursor = x;
    for (index, ch) in stars.chars().enumerate() {
        let (fg, bold) = if index < rating as usize {
            (theme::GOLD_INK, true)
        } else {
            (theme::rgb(0xE2D5E8), false)
        };
        canvas.paint(cursor, y, ch, fg, theme::PAPER, bold);
        cursor += 1;
        if spaced && index + 1 < stars.chars().count() {
            cursor += 1;
        }
    }
    cursor - x
}

fn draw_headline(
    canvas: &mut Canvas,
    x: i32,
    width: i32,
    y: i32,
    view: &ResultView,
    compact: bool,
) {
    let stars_w = 5;
    let score = format!("{} points", view.summary.score.max(0));
    let phrase = if compact {
        format!("  ·  {}", rating_phrase(view.rating))
    } else {
        String::new()
    };
    let total = stars_w + 2 + score.chars().count() as i32 + phrase.chars().count() as i32;
    let sx = x + ((width - total) / 2).max(0);
    let used = draw_stars(canvas, sx, y, view.rating, true);
    let score_x = sx + used + 2;
    canvas.text_on(score_x, y, &score, theme::INK, theme::PAPER, true);
    if !phrase.is_empty() {
        let room = (x + width - (score_x + score.chars().count() as i32)).max(0) as usize;
        if room > 0 {
            canvas.text_on(
                score_x + score.chars().count() as i32,
                y,
                &clipped(&phrase, room),
                theme::INK_SOFT,
                theme::PAPER,
                false,
            );
        }
    }
}

fn draw_notes(
    canvas: &mut Canvas,
    view: &ResultView,
    x: i32,
    width: i32,
    y: i32,
    available: usize,
    empty_line: &str,
) {
    if available == 0 {
        return;
    }
    if view.notes.is_empty() {
        canvas.center_on(
            x,
            width,
            y,
            &clipped(empty_line, width.max(1) as usize),
            theme::INK_SOFT,
            theme::PAPER,
            false,
        );
        return;
    }
    let max_w = width.max(1) as usize;
    if view.notes.len() <= available {
        for (index, note) in view.notes.iter().enumerate() {
            let line = clipped(&note.line(), max_w);
            canvas.center_on(
                x,
                width,
                y + index as i32,
                &line,
                theme::ROSE_INK,
                theme::PAPER,
                false,
            );
        }
        return;
    }
    let shown = available.saturating_sub(1);
    for (index, note) in view.notes.iter().take(shown).enumerate() {
        let line = clipped(&note.line(), max_w);
        canvas.center_on(
            x,
            width,
            y + index as i32,
            &line,
            theme::ROSE_INK,
            theme::PAPER,
            false,
        );
    }
    let remaining = view.notes.len() - shown;
    let more = clipped(&format!("+{remaining} more in the Journal"), max_w);
    canvas.center_on(
        x,
        width,
        y + shown as i32,
        &more,
        theme::GOLD_INK,
        theme::PAPER,
        true,
    );
}

fn draw_footer(canvas: &mut Canvas, y: i32) {
    let w = canvas.width();
    let bg = theme::TWILIGHT_DEEP;
    canvas.fill_rect(0, y, w, 1, ' ', theme::CREAM, bg);
    let items = [("Enter", "Continue"), ("Q", "Quit")];
    let widths: Vec<i32> = items
        .iter()
        .map(|(key, label)| key.chars().count() as i32 + 2 + 1 + label.chars().count() as i32)
        .collect();
    let total = widths.iter().sum::<i32>() + 3 * (items.len() as i32 - 1);
    let mut x = ((w - total) / 2).max(1);
    for (key, label) in items {
        x += theme::draw_key_hint(
            canvas,
            x,
            y,
            key,
            label,
            theme::KEYCAP_BG,
            theme::KEYCAP_FG,
            theme::CREAM_MUTED,
            bg,
        ) + 3;
    }
}
