//! Debug-console overlay drawn above the main screen.

use super::{Canvas, clipped, theme};
use crate::debug_console::{self, DebugConsole};
use crate::game::Game;

pub(crate) fn draw_debug_console(canvas: &mut Canvas, debug: &DebugConsole, game: &Game) {
    let width = canvas.width();
    let height = canvas.height();
    let box_w = (width - 4).clamp(34, 78);
    let box_h = 14.min((height - 1).max(8));
    let x = (width - box_w) / 2;
    let y = (height - box_h) / 2;
    let log_rows = (box_h - 6).max(1) as usize;
    let bg = theme::TWILIGHT_DEEP;
    let border = theme::GOLD;
    let ink = theme::CREAM;
    let muted = theme::CREAM_MUTED;

    canvas.fill_rect(x, y, box_w, box_h, ' ', ink, bg);
    let right = x + box_w - 1;
    let bottom = y + box_h - 1;
    canvas.paint(x, y, '╭', border, bg, true);
    canvas.paint(right, y, '╮', border, bg, true);
    canvas.paint(x, bottom, '╰', border, bg, true);
    canvas.paint(right, bottom, '╯', border, bg, true);
    for col in x + 1..right {
        canvas.paint(col, y, '─', border, bg, true);
        canvas.paint(col, bottom, '─', border, bg, true);
    }
    for row in y + 1..bottom {
        canvas.paint(x, row, '│', border, bg, true);
        canvas.paint(right, row, '│', border, bg, true);
    }

    let inner = (box_w - 4).max(1) as usize;
    canvas.text_on(
        x + 2,
        y + 1,
        &clipped("✦ DEBUG CONSOLE  [F2/Esc close]", inner),
        border,
        bg,
        true,
    );
    let status = debug_console::status_line(game);
    canvas.text_on(x + 2, y + 2, &clipped(&status, inner), muted, bg, false);

    let mut wrapped: Vec<String> = Vec::new();
    for entry in debug.recent_log(MAX_WRAP_ENTRIES) {
        wrapped.extend(wrap_text(entry, inner));
    }
    let start = wrapped.len().saturating_sub(log_rows);
    for (row, line) in (y + 3..).zip(wrapped[start..].iter()) {
        canvas.text_on(x + 2, row, &clipped(line, inner), ink, bg, false);
    }
    let input_y = y + 3 + log_rows as i32;
    let input = format!("> {}_", debug.input());
    canvas.text_on(
        x + 2,
        input_y,
        &clipped(&input, inner),
        theme::ROSE,
        bg,
        true,
    );
    canvas.text_on(
        x + 2,
        input_y + 1,
        &clipped(
            "help · model · stage · species · <stat> <value> · fill · newgen · tab",
            inner,
        ),
        muted,
        bg,
        false,
    );
}

const MAX_WRAP_ENTRIES: usize = 10;

fn wrap_text(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut lines = Vec::new();
    for source in text.split('\n') {
        let chars: Vec<char> = source.chars().collect();
        if chars.is_empty() {
            lines.push(String::new());
            continue;
        }
        for chunk in chars.chunks(width) {
            lines.push(chunk.iter().collect());
        }
    }
    lines
}
