//! Infinite procedural biomes with smooth Voronoi-blended transitions.
//!
//! The world is an endless lattice of jittered biome sites, hashed from cell
//! coordinates and the run seed. Any pixel samples the 3x3 cells around it and
//! blends their palettes with inverse-distance weights, so there are no map
//! borders and walking across a biome boundary fades smoothly.

use crate::rng::Rng;

pub const BIOME_COUNT: usize = 8;
pub const CELL_W: f64 = 34.0;
pub const CELL_H: f64 = 30.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Biome {
    Meadow,
    Forest,
    Beach,
    Desert,
    Snow,
    Autumn,
    Swamp,
    Crystal,
}

impl Biome {
    pub const ALL: [Biome; BIOME_COUNT] = [
        Biome::Meadow,
        Biome::Forest,
        Biome::Beach,
        Biome::Desert,
        Biome::Snow,
        Biome::Autumn,
        Biome::Swamp,
        Biome::Crystal,
    ];

    pub fn index(self) -> usize {
        match self {
            Self::Meadow => 0,
            Self::Forest => 1,
            Self::Beach => 2,
            Self::Desert => 3,
            Self::Snow => 4,
            Self::Autumn => 5,
            Self::Swamp => 6,
            Self::Crystal => 7,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Meadow => "Meadow",
            Self::Forest => "Forest",
            Self::Beach => "Beach",
            Self::Desert => "Desert",
            Self::Snow => "Snowfield",
            Self::Autumn => "Autumn",
            Self::Swamp => "Swamp",
            Self::Crystal => "Crystal",
        }
    }

    /// Main ground color, shadow color, and accent decor color.
    pub fn palette(self) -> ([u8; 3], [u8; 3], [u8; 3]) {
        match self {
            Self::Meadow => ([168, 230, 184], [127, 203, 154], [255, 158, 196]),
            Self::Forest => ([111, 191, 143], [78, 150, 110], [255, 231, 163]),
            Self::Beach => ([255, 231, 176], [242, 210, 143], [255, 158, 196]),
            Self::Desert => ([246, 201, 138], [224, 169, 109], [255, 143, 168]),
            Self::Snow => ([232, 246, 255], [207, 230, 245], [184, 167, 255]),
            Self::Autumn => ([242, 179, 107], [217, 138, 76], [255, 231, 163]),
            Self::Swamp => ([127, 169, 143], [95, 135, 120], [227, 255, 156]),
            Self::Crystal => ([199, 184, 245], [165, 139, 232], [143, 227, 209]),
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Site {
    x: f64,
    y: f64,
    biome: Biome,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BiomeMap {
    pub seed: u64,
}

impl BiomeMap {
    pub fn generate(seed: u64) -> Self {
        let _ = Rng::from_seed(seed ^ 0xB10E_5EED_1234_5678);
        Self { seed }
    }

    fn site(&self, cx: i32, cy: i32) -> Site {
        let h = hash_cell(cx, cy, self.seed);
        let fx = (h & 0xffff) as f64 / 65535.0;
        let fy = ((h >> 16) & 0xffff) as f64 / 65535.0;
        let biome = Biome::ALL[((h >> 32) % BIOME_COUNT as u64) as usize];
        Site {
            x: (f64::from(cx) + 0.16 + 0.68 * fx) * CELL_W,
            y: (f64::from(cy) + 0.16 + 0.68 * fy) * CELL_H,
            biome,
        }
    }

    pub fn color_at(&self, x: i32, y: i32) -> [u8; 3] {
        self.blend_at(f64::from(x), f64::from(y))
    }

    fn blend_at(&self, x: f64, y: f64) -> [u8; 3] {
        let cx = (x / CELL_W).floor() as i32;
        let cy = (y / CELL_H).floor() as i32;
        let mut total = 0.0;
        let mut red = 0.0;
        let mut green = 0.0;
        let mut blue = 0.0;
        for oy in -1..=1 {
            for ox in -1..=1 {
                let site = self.site(cx + ox, cy + oy);
                let dx = x - site.x;
                let dy = (y - site.y) * 1.15;
                let d2 = dx * dx + dy * dy + 18.0;
                let weight = 1.0 / (d2 * d2);
                let (base, _, _) = site.biome.palette();
                red += f64::from(base[0]) * weight;
                green += f64::from(base[1]) * weight;
                blue += f64::from(base[2]) * weight;
                total += weight;
            }
        }
        let inv = 1.0 / total.max(f64::EPSILON);
        [
            (red * inv).round().clamp(0.0, 255.0) as u8,
            (green * inv).round().clamp(0.0, 255.0) as u8,
            (blue * inv).round().clamp(0.0, 255.0) as u8,
        ]
    }

    /// Nearest biome site for a world position (used for the battle HUD).
    pub fn biome_at(&self, x: f64, y: f64) -> Biome {
        let cx = (x / CELL_W).floor() as i32;
        let cy = (y / CELL_H).floor() as i32;
        let mut best: Option<(f64, Biome)> = None;
        for oy in -1..=1 {
            for ox in -1..=1 {
                let site = self.site(cx + ox, cy + oy);
                let dx = x - site.x;
                let dy = (y - site.y) * 1.15;
                let dist2 = dx * dx + dy * dy;
                if best.is_none_or(|(best_dist, _)| dist2 < best_dist) {
                    best = Some((dist2, site.biome));
                }
            }
        }
        best.map_or(Biome::Meadow, |(_, biome)| biome)
    }

    pub fn dominant_at(&self, x: i32, y: i32) -> Biome {
        self.biome_at(f64::from(x), f64::from(y))
    }
}

fn hash_cell(cx: i32, cy: i32, seed: u64) -> u64 {
    let mut value = seed
        ^ (cx as i64 as u64).wrapping_mul(0x9E37_79B1_85EB_CA87)
        ^ (cy as i64 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    value ^= value >> 30;
    value = value.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value ^= value >> 27;
    value = value.wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generation_is_deterministic_far_from_origin() {
        let a = BiomeMap::generate(77);
        let b = BiomeMap::generate(77);
        let c = BiomeMap::generate(78);
        for (x, y) in [(0, 0), (512, -301), (-900, 777), (40_000, -30_000)] {
            assert_eq!(a.color_at(x, y), b.color_at(x, y));
            assert_eq!(
                a.biome_at(f64::from(x), f64::from(y)),
                b.biome_at(f64::from(x), f64::from(y))
            );
        }
        assert_ne!(a.color_at(120, -80), c.color_at(120, -80));
    }

    #[test]
    fn every_biome_is_present_in_the_endless_world() {
        let map = BiomeMap::generate(123);
        let mut seen = [false; BIOME_COUNT];
        for cy in -20..20 {
            for cx in -20..20 {
                let x = f64::from(cx) * CELL_W + 11.0;
                let y = f64::from(cy) * CELL_H + 7.0;
                seen[map.biome_at(x, y).index()] = true;
            }
        }
        assert!(
            seen.iter().all(|present| *present),
            "missing biomes: {seen:?}"
        );
    }

    #[test]
    fn adjacent_pixels_blend_smoothly_everywhere() {
        let map = BiomeMap::generate(1234);
        for (origin_x, origin_y) in [(0, 0), (500, -300), (-800, 700), (30_000, 25_000)] {
            let mut max_delta = 0;
            let mut total_delta = 0_u64;
            let mut samples = 0_u64;
            for y in origin_y..origin_y + 90 {
                for x in origin_x..origin_x + 90 {
                    let a = map.color_at(x, y);
                    let b = map.color_at(x + 1, y);
                    let delta = (i32::from(a[0]) - i32::from(b[0]))
                        .abs()
                        .max((i32::from(a[1]) - i32::from(b[1])).abs())
                        .max((i32::from(a[2]) - i32::from(b[2])).abs());
                    max_delta = max_delta.max(delta);
                    total_delta += delta as u64;
                    samples += 1;
                }
            }
            let average = total_delta as f64 / samples as f64;
            assert!(
                average < 9.0,
                "average neighbor delta {average} near {origin_x},{origin_y}"
            );
            assert!(
                max_delta < 40,
                "abrupt transition {max_delta} near {origin_x},{origin_y}"
            );
        }
    }

    #[test]
    fn biome_names_cover_distinct_regions() {
        let names: std::collections::HashSet<&str> =
            Biome::ALL.iter().map(|biome| biome.name()).collect();
        assert_eq!(names.len(), BIOME_COUNT);
    }
}
