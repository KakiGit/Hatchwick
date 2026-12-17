use crate::game::items::{Appearance, ItemKind};

use super::pixel::{PixelCanvas, Rgb};

pub const ITEM_PALETTE: [[u8; 3]; 10] = [
    [255, 143, 168], // blush pink
    [255, 216, 107], // butter gold
    [168, 230, 207], // mint
    [184, 167, 255], // lavender
    [143, 216, 255], // sky
    [255, 179, 138], // peach
    [232, 160, 255], // orchid
    [155, 232, 184], // leaf
    [255, 231, 163], // cream
    [176, 196, 255], // periwinkle
];

const OUTLINE: Rgb = Rgb::hex(0x4A3B5C);

pub fn color(index: u8) -> Rgb {
    let c = ITEM_PALETTE[index as usize % ITEM_PALETTE.len()];
    Rgb::new(c[0], c[1], c[2])
}

pub fn mask(kind: ItemKind, shape: u8) -> [&'static str; 5] {
    match kind {
        ItemKind::Weapon => match shape % 6 {
            0 => ["..o..", ".opo.", ".opo.", ".oppo", "..s.."],
            1 => ["o...o", "o.p.o", "o.s.o", ".o.o.", "..a.."],
            2 => ["..a..", "..p..", "..p..", ".osp.", "..o.."],
            3 => ["oo...", "oppo.", ".oppo", "..p..", "..s.."],
            4 => ["..o..", "..p..", "..p..", "..s..", ".oao."],
            _ => [".aa..", ".o...", ".p...", ".p...", ".o..."],
        },
        ItemKind::Decor => match shape % 6 {
            0 => ["..o..", ".opo.", "..p..", ".sps.", "..s.."],
            1 => [".....", "ooooo", "opppo", "osspo", ".ooo."],
            2 => ["o.o.o", ".o.o.", ".p.p.", "..s..", "..a.."],
            3 => ["ooooo", "opppo", "opppo", "osspo", "..o.."],
            4 => ["..a..", ".apa.", "..s..", ".osp.", "..o.."],
            _ => ["..o..", ".opo.", ".opo.", ".opo.", "..o.."],
        },
    }
}

/// Draw an item's procedurally generated appearance centered in a pixel canvas.
pub fn draw_icon(
    pixels: &mut PixelCanvas,
    appearance: &Appearance,
    kind: ItemKind,
    cx: i32,
    cy: i32,
    scale: i32,
) {
    let primary = color(appearance.primary);
    let secondary = color(appearance.secondary);
    let accent = color(appearance.accent);
    let (primary, secondary) = if appearance.pattern == 2 {
        (secondary, primary)
    } else {
        (primary, secondary)
    };
    let art = mask(kind, appearance.shape);
    let left = cx - 2 * scale;
    let top = cy - 2 * scale;
    for (row, line) in art.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            let color = match ch {
                'o' => OUTLINE,
                'p' => primary,
                's' => secondary,
                'a' => accent,
                _ => continue,
            };
            pixels.fill_rect(
                left + col as i32 * scale,
                top + row as i32 * scale,
                scale,
                scale,
                color,
            );
        }
    }
    if appearance.pattern == 1 || appearance.pattern == 3 {
        pixels.fill_rect(left + 2 * scale, top + 2 * scale, scale, scale, accent);
    }
}
