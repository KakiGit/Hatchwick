//! Procedural pixel-art appearance for generated weapons and decor.
//!
//! Every item has a 9x9 hand-shaped sprite whose colors, patterns, and small
//! motifs come from its generated appearance data. Compact layouts sample the
//! same art down to 5x5 so even a 50x13 terminal shows different item shapes.

use crate::game::items::{Appearance, ItemKind, Rarity};

use super::pixel::{PixelCanvas, Rgb};

pub const ART_SIZE: i32 = 9;
pub const ITEM_PALETTE: [[u8; 3]; 16] = [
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
    [255, 122, 122], // coral
    [122, 224, 224], // aqua
    [214, 170, 255], // lilac
    [255, 189, 89],  // tangerine
    [127, 211, 147], // fern
    [255, 158, 214], // bubblegum
];

const OUTLINE: Rgb = Rgb::hex(0x4A3B5C);
const HIGHLIGHT: Rgb = Rgb::hex(0xFFFDF8);

pub fn rarity_color(rarity: Rarity) -> Rgb {
    match rarity {
        Rarity::Common => Rgb::hex(0xFFB7D5),
        Rarity::Rare => Rgb::hex(0x8FD8FF),
        Rarity::Epic => Rgb::hex(0xC59BFF),
        Rarity::Legendary => Rgb::hex(0xFFD86B),
    }
}

pub fn color(index: u8) -> Rgb {
    let c = ITEM_PALETTE[index as usize % ITEM_PALETTE.len()];
    Rgb::new(c[0], c[1], c[2])
}

fn art_rows(kind: ItemKind, shape: u8) -> [&'static str; 9] {
    match kind {
        ItemKind::Weapon => match shape % 8 {
            0 => [
                "....o....",
                "...opo...",
                "...opo...",
                "...opo...",
                "...opo...",
                "..sopos..",
                "...sps...",
                "...o.o...",
                "..o...o..",
            ],
            1 => [
                "..o...o..",
                ".o.p.o.o.",
                "o..p..o..",
                "o..p..o..",
                "o..s..o..",
                "o..p..o..",
                ".o.p.o.o.",
                "..o...o..",
                "....o....",
            ],
            2 => [
                "....a....",
                "...aaa...",
                "..aapaa..",
                "...aaa...",
                "....a....",
                "....p....",
                "....p....",
                "....s....",
                "....o....",
            ],
            3 => [
                "..oooo...",
                ".oppppo..",
                ".opppppo.",
                "..oppppo.",
                "...osso..",
                "....po...",
                "....po...",
                "....so...",
                "....o....",
            ],
            4 => [
                "....o....",
                "....p....",
                "....p....",
                "...apa...",
                "....p....",
                "....p....",
                "....p....",
                "....s....",
                "....o....",
            ],
            5 => [
                "..aaaaa..",
                ".aapppaa.",
                "..aapaa..",
                "...apa...",
                "....p....",
                "....p....",
                "....s....",
                "....o....",
                "....o....",
            ],
            6 => [
                "....o....",
                "...opo...",
                "...opo...",
                "...opo...",
                "..sopos..",
                "...sps...",
                "...o.o...",
                "....o....",
                ".........",
            ],
            _ => [
                "..oooo...",
                ".oppppo..",
                ".oppppo..",
                "..oooo...",
                "....p....",
                "....p....",
                "....s....",
                "....o....",
                "....o....",
            ],
        },
        ItemKind::Decor => match shape % 8 {
            0 => [
                "...ooo...",
                "..o...o..",
                ".oaaaaao.",
                ".oapppao.",
                ".oapwpao.",
                ".oapppao.",
                ".oaaaaao.",
                "..o...o..",
                "...ooo...",
            ],
            1 => [
                ".........",
                ".ooooooo.",
                ".ossssso.",
                ".opapapo.",
                ".ossssso.",
                ".opapapo.",
                ".ossssso.",
                ".ooooooo.",
                ".........",
            ],
            2 => [
                "...o.o.o.",
                "....ooo..",
                "....apa..",
                "....p.p..",
                "...s...s.",
                "...p...p.",
                "...a...a.",
                "...o...o.",
                ".........",
            ],
            3 => [
                "..o...o..",
                "..o...o..",
                "..opppo..",
                "..opapo..",
                "..opppo..",
                "..osspo..",
                "...opo...",
                "....o....",
                "....o....",
            ],
            4 => [
                "....a....",
                "...apa...",
                "..a.p.a..",
                "....p....",
                "...sps...",
                "..ooooo..",
                "..opppo..",
                "..opppo..",
                "...ooo...",
            ],
            5 => [
                "...ooo...",
                "..o...o..",
                "..opppo..",
                ".oopapoo.",
                ".opppppo.",
                ".opwpppo.",
                ".opppppo.",
                "..opppo..",
                "...ooo...",
            ],
            6 => [
                ".........",
                "..ooooo..",
                ".opppppo.",
                "opppaappo",
                "opppapppo",
                "opppaappo",
                ".opppppo.",
                "..ooooo..",
                ".........",
            ],
            _ => [
                "....a....",
                "...aaa...",
                "..aapaa..",
                ".aapppaa.",
                ".apppppa.",
                "..apppa..",
                "..opppo..",
                "...ooo...",
                ".........",
            ],
        },
    }
}

fn sample_char(rows: &[&str; 9], sx: i32, sy: i32) -> char {
    let mut x = sx.clamp(0, ART_SIZE - 1);
    let mut y = sy.clamp(0, ART_SIZE - 1);
    for radius in 0..2 {
        if radius > 0 {
            x = (x + 1).min(ART_SIZE - 1);
            y = (y + 1).min(ART_SIZE - 1);
        }
        if let Some(ch) = rows[y as usize].chars().nth(x as usize)
            && ch != '.'
        {
            return ch;
        }
    }
    '.'
}

#[allow(clippy::manual_is_multiple_of)]
fn pattern_color(ch: char, x: i32, y: i32, appearance: &Appearance) -> Option<Rgb> {
    let primary = color(appearance.primary);
    let secondary = color(appearance.secondary);
    let accent = color(appearance.accent);
    let pattern = appearance.pattern % 8;
    let mapped = match ch {
        'o' => Some(OUTLINE),
        'w' => Some(HIGHLIGHT),
        'a' => Some(accent),
        'p' => {
            let variant = match pattern {
                2 => secondary,
                3 if y % 2 == 0 => secondary,
                4 if (x + y) % 3 == 0 => accent,
                5 if (x + y) % 2 == 0 => secondary,
                7 if x < 4 => secondary,
                _ => primary,
            };
            Some(variant)
        }
        's' => {
            let variant = match pattern {
                2 => primary,
                5 if (x + y) % 2 == 0 => primary,
                7 if x >= 4 => primary,
                _ => secondary,
            };
            Some(variant)
        }
        _ => None,
    }?;
    if mapped == OUTLINE {
        return Some(mapped);
    }
    if pattern == 1 && x == 4 && y == 4 {
        return Some(accent);
    }
    if pattern == 6 && ((x == 4 && y == 4) || (x == 4 && y == 3) || (x == 4 && y == 5)) {
        return Some(accent);
    }
    let mut result = mapped;
    if pattern == 4 && x == 4 && y == 4 {
        result = HIGHLIGHT;
    }
    Some(result)
}

/// Render an item's generated appearance as a `size x size` RGB bitmap
/// (`size <= 9`). Smaller sizes sample the 9x9 art down for compact terminals.
pub fn bitmap(appearance: &Appearance, kind: ItemKind, size: i32) -> Vec<Option<Rgb>> {
    let size = size.clamp(3, ART_SIZE);
    let rows = art_rows(kind, appearance.shape);
    let mut out = Vec::with_capacity((size * size) as usize);
    for y in 0..size {
        for x in 0..size {
            let sx = (x * ART_SIZE + size / 2) / size;
            let sy = (y * ART_SIZE + size / 2) / size;
            let ch = sample_char(&rows, sx, sy);
            out.push(pattern_color(ch, sx, sy, appearance));
        }
    }
    out
}

/// Draw the icon into a 1x scale BMP-like area of `pixels` with top-left at
/// `(left, top)`. `size` is the pixel width/height (3..=9).
pub fn draw_icon_at(
    pixels: &mut PixelCanvas,
    appearance: &Appearance,
    kind: ItemKind,
    left: i32,
    top: i32,
    size: i32,
) {
    let size = size.clamp(3, ART_SIZE);
    let art = bitmap(appearance, kind, size);
    let hscale = pixels.horizontal_scale();
    let left = left * hscale;
    for (index, pixel) in art.into_iter().enumerate() {
        let Some(color) = pixel else {
            continue;
        };
        let x = left + (index as i32 % size) * hscale;
        let y = top + index as i32 / size;
        pixels.fill_rect(x, y, hscale, 1, color);
    }
}

/// Draw the icon centered at `(cx, cy)` in a `PixelCanvas`, scaling it up by
/// an integer factor when there is room.
pub fn draw_icon_centered(
    pixels: &mut PixelCanvas,
    appearance: &Appearance,
    kind: ItemKind,
    cx: i32,
    cy: i32,
    size: i32,
    scale: i32,
) {
    let size = size.clamp(3, ART_SIZE);
    let hscale = pixels.horizontal_scale();
    let width = size * scale * hscale;
    let height = size * scale;
    let left = cx - width / 2;
    let top = cy - height / 2;
    let art = bitmap(appearance, kind, size);
    for (index, pixel) in art.into_iter().enumerate() {
        let Some(color) = pixel else {
            continue;
        };
        let x = left + (index as i32 % size) * scale * hscale;
        let y = top + (index as i32 / size) * scale;
        pixels.fill_rect(x, y, scale * hscale, scale, color);
    }
}

/// Convenience for tests: the set of distinct 9x9 icon hashes.
#[cfg(test)]
pub fn unique_bitmap_count(appearances: &[(Appearance, ItemKind)]) -> usize {
    use std::collections::HashSet;
    let mut seen = HashSet::new();
    for (appearance, kind) in appearances {
        let pixels: Vec<Option<[u8; 3]>> = bitmap(appearance, *kind, ART_SIZE)
            .into_iter()
            .map(|color| color.map(|c| [c.r, c.g, c.b]))
            .collect();
        seen.insert(pixels);
    }
    seen.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::items::{Item, Rarity};
    use crate::rng::Rng;
    use std::collections::HashSet;

    #[test]
    fn generated_items_have_visibly_different_icons() {
        let mut rng = Rng::from_seed(4242);
        let mut samples = Vec::new();
        for index in 0..80 {
            let kind = if index % 2 == 0 {
                ItemKind::Weapon
            } else {
                ItemKind::Decor
            };
            let item = Item::random(&mut rng, kind, Rarity::Common);
            samples.push((item.appearance, item.kind));
        }
        let unique = unique_bitmap_count(&samples);
        assert!(unique >= 70, "only {unique}/80 unique item icons");

        // Every shape archetype is distinct for both kinds.
        for kind in [ItemKind::Weapon, ItemKind::Decor] {
            let mut shape_hashes = HashSet::new();
            for shape in 0..8 {
                let appearance = Appearance {
                    shape,
                    pattern: 0,
                    primary: 2,
                    secondary: 4,
                    accent: 1,
                };
                let pixels: Vec<Option<[u8; 3]>> = bitmap(&appearance, kind, ART_SIZE)
                    .into_iter()
                    .map(|color| color.map(|c| [c.r, c.g, c.b]))
                    .collect();
                shape_hashes.insert(pixels);
            }
            assert_eq!(shape_hashes.len(), 8, "{kind:?} shapes should be distinct");
        }
    }

    #[test]
    fn palette_and_pattern_both_change_the_pixels() {
        let base = Appearance {
            shape: 0,
            pattern: 0,
            primary: 2,
            secondary: 4,
            accent: 1,
        };
        let recolored = Appearance {
            primary: 9,
            secondary: 14,
            ..base
        };
        let patterned = Appearance { pattern: 3, ..base };
        let other_shape = Appearance { shape: 5, ..base };
        let a = bitmap(&base, ItemKind::Weapon, ART_SIZE);
        assert_ne!(a, bitmap(&recolored, ItemKind::Weapon, ART_SIZE));
        assert_ne!(a, bitmap(&patterned, ItemKind::Weapon, ART_SIZE));
        assert_ne!(a, bitmap(&other_shape, ItemKind::Weapon, ART_SIZE));
        // Compact 5x5 sampling still distinguishes items.
        let mut compact = HashSet::new();
        for shape in 0..8 {
            let appearance = Appearance { shape, ..base };
            compact.insert(
                bitmap(&appearance, ItemKind::Decor, 5)
                    .into_iter()
                    .map(|c| c.map(|c| [c.r, c.g, c.b]))
                    .collect::<Vec<_>>(),
            );
        }
        assert_eq!(compact.len(), 8);
    }
}
