use crate::game::{Game, Species, Stage};

use super::pixel::Rgb;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Palette {
    pub outline: Rgb,
    pub body: Rgb,
    pub light: Rgb,
    pub shade: Rgb,
    pub belly: Rgb,
    pub cheek: Rgb,
    pub eye: Rgb,
    pub eye_hi: Rgb,
    pub accent: Rgb,
    pub accent_hi: Rgb,
    pub mouth: Rgb,
    pub gold: Rgb,
    pub gem: Rgb,
}

const OUTLINE: Rgb = Rgb::hex(0x5B4666);
const EYE: Rgb = Rgb::hex(0x3E3350);
const EYE_HI: Rgb = Rgb::hex(0xFFFFFF);
const CHEEK: Rgb = Rgb::hex(0xFF8FA8);
const MOUTH: Rgb = Rgb::hex(0xC85C7A);
const GOLD: Rgb = Rgb::hex(0xFFD86B);
const GEM: Rgb = Rgb::hex(0xFF8FB3);

const fn palette(
    body: u32,
    light: u32,
    shade: u32,
    belly: u32,
    accent: u32,
    accent_hi: u32,
) -> Palette {
    Palette {
        outline: OUTLINE,
        body: Rgb::hex(body),
        light: Rgb::hex(light),
        shade: Rgb::hex(shade),
        belly: Rgb::hex(belly),
        cheek: CHEEK,
        eye: EYE,
        eye_hi: EYE_HI,
        accent: Rgb::hex(accent),
        accent_hi: Rgb::hex(accent_hi),
        mouth: MOUTH,
        gold: GOLD,
        gem: GEM,
    }
}

const EGG_PALETTE: Palette = palette(0xFFEED6, 0xFFFAEB, 0xF0C8AA, 0xFFFAEB, 0xFF9EC4, 0xFFD1E3);
const BABY_PALETTE: Palette = palette(0xFFB7D5, 0xFFD7E8, 0xF293B8, 0xFFF6E8, 0x8FE3D1, 0xC8F5EB);
const CHILD_PALETTE: Palette = palette(0xB8A7FF, 0xDAD0FF, 0x9380EC, 0xFFF6E8, 0xFF9EC4, 0xFFD1E3);
const TEEN_PALETTE: Palette = palette(0x8FE3D1, 0xC1F5EA, 0x62C7B5, 0xFFF6E8, 0xFF9EC4, 0xFFD7E8);
const DEWDROP_PALETTE: Palette =
    palette(0xA7E8C0, 0xD2F8DF, 0x74C99B, 0xFFF6E0, 0xFF9EC4, 0xFFE078);
const SPARK_PALETTE: Palette = palette(0xFFE08A, 0xFFF0BE, 0xEFBD5B, 0xFFF8EA, 0xFF9B85, 0xFFD2BE);
const PEBBLE_PALETTE: Palette = palette(0xA8C8FF, 0xD2E2FF, 0x7AA2E8, 0xFFF6E8, 0xFFD86B, 0xFFEBA8);

#[derive(Debug, Clone)]
pub(crate) struct PetSprite {
    pub rows: Vec<&'static str>,
    pub width: i32,
    pub height: i32,
    pub palette: Palette,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Eye {
    pub min_x: i32,
    pub max_x: i32,
    pub min_y: i32,
    pub max_y: i32,
}

pub(crate) fn sprite_for(game: &Game) -> PetSprite {
    let (art, palette) = match game.stage {
        Stage::Egg => (EGG, EGG_PALETTE),
        Stage::Baby => (BABY, BABY_PALETTE),
        Stage::Child => (CHILD, CHILD_PALETTE),
        Stage::Teen => (TEEN, TEEN_PALETTE),
        Stage::Adult | Stage::Elder => match game.species {
            Species::Spark => (ADULT_SPARK, SPARK_PALETTE),
            Species::Pebble => (ADULT_PEBBLE, PEBBLE_PALETTE),
            _ => (ADULT_DEWDROP, DEWDROP_PALETTE),
        },
    };
    let mut sprite = new_sprite(art, palette);
    apply_character_look(&mut sprite.palette, game.character.palette);
    sprite
}

fn apply_character_look(palette: &mut Palette, look: u8) {
    const TINTS: [Option<u32>; 6] = [
        None,
        Some(0xFFBFA8),
        Some(0x9BE8B8),
        Some(0xB8A7FF),
        Some(0xA8D8FF),
        Some(0xFFA6C8),
    ];
    let Some(tint) = TINTS.get(look as usize).copied().flatten() else {
        return;
    };
    let tint = Rgb::hex(tint);
    let amount = 0.26;
    palette.body = palette.body.lerp(tint, amount);
    palette.light = palette.light.lerp(tint, amount * 0.7);
    palette.shade = palette.shade.lerp(tint, amount);
    palette.accent = palette.accent.lerp(tint, amount * 0.5);
    palette.accent_hi = palette.accent_hi.lerp(tint, amount * 0.4);
}

fn new_sprite(art: &'static str, palette: Palette) -> PetSprite {
    let rows: Vec<&'static str> = art.trim_matches('\n').lines().collect();
    let width = rows.first().map_or(0, |row| row.chars().count() as i32);
    let height = rows.len() as i32;
    PetSprite {
        rows,
        width,
        height,
        palette,
    }
}

impl PetSprite {
    pub fn eye_clusters(&self) -> Vec<Eye> {
        let mut groups: Vec<Vec<(i32, i32)>> = Vec::new();
        for (y, line) in self.rows.iter().enumerate() {
            for (x, ch) in line.chars().enumerate() {
                if ch != 'e' && ch != 'w' {
                    continue;
                }
                let point = (x as i32, y as i32);
                let group = groups.iter_mut().find(|group| {
                    group
                        .iter()
                        .any(|&(gx, gy)| (gx - point.0).abs() <= 2 && (gy - point.1).abs() <= 2)
                });
                if let Some(group) = group {
                    group.push(point);
                } else {
                    groups.push(vec![point]);
                }
            }
        }

        let mut eyes: Vec<Eye> = groups
            .into_iter()
            .map(|group| Eye {
                min_x: group.iter().map(|p| p.0).min().unwrap_or(0),
                max_x: group.iter().map(|p| p.0).max().unwrap_or(0),
                min_y: group.iter().map(|p| p.1).min().unwrap_or(0),
                max_y: group.iter().map(|p| p.1).max().unwrap_or(0),
            })
            .collect();
        eyes.sort_by_key(|eye| eye.min_x);
        eyes
    }
}

const EGG: &str = r#"
....ooboo....
...obbbbbo...
..obbbbbbbo..
.obllbbbbbbo.
.obllbbbabbo.
.oblllbaaabo.
.obblbbbabbo.
obbbbbbbbbbbo
.obbbbbbbbbo.
.obbablbabbo.
.oballlllabo.
.oblllllllbo.
..oblllllbo..
...obblbbo...
....ooboo....
"#;

const BABY: &str = r#"
.......aa......
....ooaaaao....
..oobbbbbbboo..
.obbbbbbbbbbbo.
.obllbbbbbbbbo.
.ollllbbbbbbbo.
oblllllpbbbbbbo
.obbeepppeebbo.
.obpewpppwepbo.
..ocpppppppco..
...oppmmmppo...
....ooopooo....
.......o.......
"#;

const CHILD: &str = r#"
....o.......o....
...obo..o..obo...
..obhbooboobhbo..
..obbbbbbbbbbbo..
...ollbbbbbbbo...
..ollllbbbbbbbo..
..olllllbbbbbbo..
.obbbeebbbeebbbo.
..obbewbbbwebbo..
..occbbbbbbbcco..
..obbbbmmmbbbbo..
.obbbaaaaaaabbbo.
obbbbbbpppbaabbbo
.obbbbppappbabbo.
..obobbaaabbobo..
...o.obbabbo.o...
......ooboo......
"#;

const TEEN: &str = r#"
...obo...o...obo...
..obhbooobooobhbo..
..obbhbbbbbbbhbbo..
...obllbbbbbbbbo...
..obllllbbbbbbbbo..
..oblllllbbbbbbbo..
.obbbeebbbbbeebbbo.
..obbewbbbbbwebbo..
..occbbbbbbbbbcco..
...obbbbmmmbbbbo...
...obbbbbbbbbbbo...
..obbaaaaaaaaabbo..
.obbbbbbpppbaabbbo.
..obbbbpppppbabbo..
...obobbpapbbobo...
....oobbaaabboo....
....obbbbabbbbo....
.....ooboboboo.....
.......o.o.o.......
"#;

const ADULT_DEWDROP: &str = r#"
.........hah.........
.......ooaaaao.......
.....oobbbbbbboo.....
....ollbbbbbbbbbh....
...ollllbbbbbbbbhh...
...olllllbbbbbbbbo...
...ollllbbbbbbbbbo...
..obbbbbbbbbbbbbbbo..
...obbbeebbbeebbbo...
...obbbewbpbwebbbo...
...occbpppppppccbo...
..obbbpppmmmpppbbbo..
.obbbbbpppppppbbbbbo.
..obbbbbbbpbbbbbbbo..
...obbbbpppppbbbbo...
....oobpppppppboo....
.....obbpppppbbo.....
.....obbbbpbbbbo.....
......obbbbbbbo......
.......ooobooo.......
"#;

const ADULT_SPARK: &str = r#"
...obo....o....obo...
..obhbooooboooobhbo..
..obbhbbbbbbbbbhbbo..
...oollbbbbbbbbboo...
...ollllbbbbbbbbbo...
...olllllbbbbbbbao...
...ollllbbbbbbbaha...
..obbbbbbbbbbbbbabo..
...obbeebbbbeebbbo...
...obbewbbpbwebbbo...
...ocbbpppppppccbo...
..obbbpppmmmpppbbbo..
.obbbbapppppppabbbbo.
..obbbbbbbpbbbbbbbo..
...obbbbpppppbbbbo...
....oobpppppppboo....
.....obbpppppbbo.....
.....obbbbpbbbbo.....
......obbbbbbbo......
.......ooobooo.......
"#;

const ADULT_PEBBLE: &str = r#"
....o.....o.....o....
...obo.ooobooo.obo...
..obhbobbbbbbbobhbo..
.obbbllbbbbbbbbhbbbo.
..obllllbdddbbbbbbo..
...olllllbdbbbbbbo...
...ollllbbbbbbbbbo...
..obbbbbbbbbbbbbbbo..
...obbaeebbbeebbbo...
...obbaewbpbwebbbo...
...occbpappappccbo...
..obbbpppmmmpppbbbo..
.obbbbbpppppppbbbbbo.
..obbbbbbbpbbbbbbbo..
...obbbbpppppbbbbo...
....oobpppppppboo....
.....obbpppppbbo.....
.....obbbbpbbbbo.....
......obbbbbbbo......
.......ooobooo.......
"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn all_sprites() -> Vec<PetSprite> {
        let mut sprites = Vec::new();
        for stage in [
            Stage::Egg,
            Stage::Baby,
            Stage::Child,
            Stage::Teen,
            Stage::Adult,
            Stage::Elder,
        ] {
            for species in [
                Species::None,
                Species::Dewdrop,
                Species::Spark,
                Species::Pebble,
            ] {
                let mut game = Game::new("Mochi", 1, 1);
                game.stage = stage;
                game.species = species;
                sprites.push(sprite_for(&game));
            }
        }
        sprites
    }

    #[test]
    fn every_map_has_rectangular_rows_and_fits_the_scene() {
        for sprite in all_sprites() {
            assert!(!sprite.rows.is_empty());
            assert!(sprite.height <= 20);
            assert!(sprite.width <= 21);
            for row in &sprite.rows {
                assert_eq!(row.chars().count() as i32, sprite.width, "row: {row}");
            }
        }
    }

    #[test]
    fn all_animated_pets_have_two_detectable_eyes() {
        for sprite in all_sprites() {
            if sprite.rows.iter().any(|row| row.contains('a')) && sprite.height <= 15 {
                // Egg art uses accents instead of eyes.
                if sprite.eye_clusters().is_empty() {
                    continue;
                }
            }
            assert_eq!(sprite.eye_clusters().len(), 2);
        }
    }

    #[test]
    fn adult_forms_have_distinct_palettes() {
        let mut game = Game::new("Mochi", 1, 1);
        game.stage = Stage::Adult;
        game.species = Species::Dewdrop;
        let dewdrop = sprite_for(&game).palette.body;
        game.species = Species::Spark;
        let spark = sprite_for(&game).palette.body;
        game.species = Species::Pebble;
        let pebble = sprite_for(&game).palette.body;
        assert_ne!(dewdrop, spark);
        assert_ne!(spark, pebble);
    }
}
