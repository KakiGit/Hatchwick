//! Tiny pixel-art stickers for the shell panels.
//!
//! Sprites are authored as square logical pixels and painted with half-block
//! cells (`▀` / `▄`), so every sticker has real multi-colour pixel-art detail
//! while still living in ordinary terminal cells. The panel's diagonal pattern
//! shows through transparent pixels.

use crossterm::style::Color as C;

use super::skin::{self, FrameSkin};
use super::{Canvas, theme};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArtId {
    Heart,
    Star,
    Egg,
    Bunny,
    Chick,
    Dino,
    Rocket,
    Planet,
    Car,
    Candy,
    Flower,
    Mushroom,
    Sun,
    Moon,
}

#[cfg(test)]
pub(crate) const ALL: [ArtId; 14] = [
    ArtId::Heart,
    ArtId::Star,
    ArtId::Egg,
    ArtId::Bunny,
    ArtId::Chick,
    ArtId::Dino,
    ArtId::Rocket,
    ArtId::Planet,
    ArtId::Car,
    ArtId::Candy,
    ArtId::Flower,
    ArtId::Mushroom,
    ArtId::Sun,
    ArtId::Moon,
];

#[derive(Clone, Copy)]
pub(crate) struct Sprite {
    pub rows: &'static [&'static str],
}

impl Sprite {
    pub fn width(&self) -> i32 {
        self.rows
            .first()
            .map_or(0, |row| row.chars().count() as i32)
    }

    pub fn cells_high(&self) -> i32 {
        (self.rows.len() as i32 + 1) / 2
    }
}

pub(crate) fn sprite(id: ArtId) -> Sprite {
    let rows: &'static [&'static str] = match id {
        ArtId::Heart => &[".oo.oo", "owaaao", "oaaaao", ".oaao.", "..oo..", "......"],
        ArtId::Star => &["..D..", ".DYD.", "DYYYD", ".DYD.", ".D.D.", "....."],
        ArtId::Egg => &[
            "..o..", ".oWo.", "oWwWo", "oWWWo", "oaWao", "oWaWo", ".oWo.", "..o..",
        ],
        ArtId::Bunny => &[
            ".o.o.", "oaoao", "oaaao", "owwwo", "okwko", "orkro", ".owo.", ".....",
        ],
        ArtId::Chick => &[
            ".o.o.", "oyyyo", "oyYyo", "okoko", "orkro", "oyyyo", ".ooo.", ".....",
        ],
        ArtId::Dino => &[
            "..gg..", ".gGGg.", "gGGGGo", "gGGkGo", "gGGGro", "oGWWWo", ".oWWo.", "..oo..",
        ],
        ArtId::Rocket => &[
            "..oo..", ".oWWo.", "oWWWWo", "oWaaWo", "rWaaWr", "rWWWWr", ".oyYo.", "..yy..",
        ],
        ArtId::Planet => &[".oooo.", "oaWpao", "yaaaay", "oaaaao", ".oooo.", "......"],
        ArtId::Car => &["..oo..", ".oWWo.", "oaaaao", "oaYYao", "oo..oo", "......"],
        ArtId::Candy => &["a...a", ".aAa.", "aaYaa", "aaYaa", ".aAa.", "a...a"],
        ArtId::Flower => &[".a.a.", "aayaa", ".a.a.", "..g..", ".gg..", "....."],
        ArtId::Mushroom => &[".ooo.", "orWro", "orWro", ".owo.", ".owo.", ".ooo."],
        ArtId::Sun => &["..yy..", ".yYYy.", "yYWYYy", "yYYYYy", ".yYYy.", "..yy.."],
        ArtId::Moon => &["..oo.", ".oYYo", "oYYo.", "oYYo.", ".oYYo", "..oo."],
    };
    Sprite { rows }
}

fn pixel(skin: &FrameSkin, ch: char) -> Option<C> {
    let color = match ch {
        '.' | ' ' => return None,
        'o' | 'k' => skin.border,
        'W' => theme::CREAM,
        'w' => theme::rgb(0xDCD9EE),
        'a' => skin.art_primary,
        'A' => skin.art_shade,
        'p' => skin.art_light,
        'y' => theme::GOLD,
        'Y' => theme::GOLD_SOFT,
        'D' => theme::rgb(0xC58A24),
        'g' => theme::rgb(0x2F8B5B),
        'G' => theme::rgb(0x7FD69A),
        'r' => theme::rgb(0xF26D7D),
        _ => return None,
    };
    Some(color)
}

/// Paint a sticker with its top-left cell at `(x, y)`.
pub(crate) fn draw_sticker(canvas: &mut Canvas, skin: &FrameSkin, id: ArtId, x: i32, y: i32) {
    let sprite = sprite(id);
    for (pair_index, pair) in sprite.rows.chunks(2).enumerate() {
        let top_row = pair[0].chars().collect::<Vec<_>>();
        let bottom_row = pair
            .get(1)
            .map(|row| row.chars().collect::<Vec<_>>())
            .unwrap_or_default();
        for col in 0..sprite.width() {
            let cell_x = x + col;
            let cell_y = y + pair_index as i32;
            let top = top_row.get(col as usize).and_then(|&ch| pixel(skin, ch));
            let bottom = bottom_row.get(col as usize).and_then(|&ch| pixel(skin, ch));
            let backdrop = skin::pattern_color(skin, cell_x, cell_y);
            match (top, bottom) {
                (Some(top), Some(bottom)) => {
                    canvas.paint(cell_x, cell_y, '▀', top, bottom, false);
                }
                (Some(top), None) => {
                    canvas.paint(cell_x, cell_y, '▀', top, backdrop, false);
                }
                (None, Some(bottom)) => {
                    canvas.paint(cell_x, cell_y, '▄', bottom, backdrop, false);
                }
                (None, None) => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sprites_fit_the_shell_panels_and_use_whole_pixel_pairs() {
        for id in ALL {
            let sprite = sprite(id);
            assert!(sprite.width() <= 6, "{id:?} is too wide");
            assert_eq!(sprite.rows.len() % 2, 0, "{id:?} needs paired pixel rows");
            assert!(sprite.cells_high() >= 3);
            for row in sprite.rows {
                assert_eq!(row.chars().count() as i32, sprite.width(), "{id:?}: {row}");
            }
        }
    }
}
