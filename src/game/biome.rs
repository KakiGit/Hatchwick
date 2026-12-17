//! Procedural world biomes with smooth, blended transitions.
//!
//! The battle map uses a deterministic jittered grid of biome sites. Every
//! pixel blends all nearby site palettes with inverse-distance weights, so
//! walking from one biome into another passes through a soft gradient instead
//! of a hard tile edge.

use crate::rng::Rng;

pub const WORLD_WIDTH: i32 = 192;
pub const WORLD_HEIGHT: i32 = 120;
pub const BIOME_COUNT: usize = 8;
pub const SITE_COLS: i32 = 5;
pub const SITE_ROWS: i32 = 4;
const SITE_COUNT: usize = (SITE_COLS * SITE_ROWS) as usize;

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

#[derive(Debug, Clone, Copy, PartialEq)]
struct Site {
    x: f64,
    y: f64,
    biome: Biome,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BiomeMap {
    pub seed: u64,
    width: i32,
    height: i32,
    sites: Vec<Site>,
    colors: Vec<[u8; 3]>,
    phase: f64,
}

impl BiomeMap {
    pub fn generate(seed: u64) -> Self {
        let mut rng = Rng::from_seed(seed ^ 0xB10E_5EED_1234_5678);
        let sites = build_sites(&mut rng);
        let phase = (rng.range(1000) as f64 / 1000.0) * std::f64::consts::TAU;
        let width = WORLD_WIDTH;
        let height = WORLD_HEIGHT;
        let mut colors = Vec::with_capacity((width * height) as usize);
        for y in 0..height {
            for x in 0..width {
                colors.push(blend_color(&sites, x, y, phase));
            }
        }
        Self {
            seed,
            width,
            height,
            sites,
            colors,
            phase,
        }
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.width && y < self.height
    }

    pub fn color_at(&self, x: i32, y: i32) -> [u8; 3] {
        let x = x.clamp(0, self.width - 1);
        let y = y.clamp(0, self.height - 1);
        self.colors[(y * self.width + x) as usize]
    }

    /// Nearest biome site for a world position (used for the battle HUD).
    pub fn biome_at(&self, x: f64, y: f64) -> Biome {
        let wx = warp_x(x, y, self.phase);
        let wy = warp_y(x, y, self.phase);
        self.sites
            .iter()
            .min_by(|a, b| {
                let da = (wx - a.x).powi(2) + (wy - a.y).powi(2) * 1.2;
                let db = (wx - b.x).powi(2) + (wy - b.y).powi(2) * 1.2;
                da.total_cmp(&db)
            })
            .map_or(Biome::Meadow, |site| site.biome)
    }

    /// Dominant biome at a world pixel, useful for tests and decor scattering.
    pub fn dominant_at(&self, x: i32, y: i32) -> Biome {
        self.biome_at(f64::from(x), f64::from(y))
    }

    pub fn present_biomes(&self) -> Vec<Biome> {
        let mut seen = [false; BIOME_COUNT];
        for site in &self.sites {
            seen[site.biome.index()] = true;
        }
        Biome::ALL
            .into_iter()
            .filter(|biome| seen[biome.index()])
            .collect()
    }
}

fn build_sites(rng: &mut Rng) -> Vec<Site> {
    let mut biomes: Vec<Biome> = Vec::with_capacity(SITE_COUNT);
    // Guarantee every biome exists, then fill the remaining regions randomly.
    for biome in Biome::ALL {
        biomes.push(biome);
    }
    while biomes.len() < SITE_COUNT {
        let pick = rng.range(BIOME_COUNT as u64) as usize;
        biomes.push(Biome::ALL[pick]);
    }
    // Fisher-Yates shuffle so no biome is always trapped in one corner.
    for index in (1..biomes.len()).rev() {
        let swap = rng.range(index as u64 + 1) as usize;
        biomes.swap(index, swap);
    }

    let cell_w = f64::from(WORLD_WIDTH) / f64::from(SITE_COLS);
    let cell_h = f64::from(WORLD_HEIGHT) / f64::from(SITE_ROWS);
    let mut sites = Vec::with_capacity(SITE_COUNT);
    let mut cursor = 0;
    for row in 0..SITE_ROWS {
        for col in 0..SITE_COLS {
            let jitter_x = (0.15 + fraction(rng.next_u64()) * 0.7) * cell_w;
            let jitter_y = (0.15 + fraction(rng.next_u64()) * 0.7) * cell_h;
            sites.push(Site {
                x: f64::from(col) * cell_w + jitter_x,
                y: f64::from(row) * cell_h + jitter_y,
                biome: biomes[cursor],
            });
            cursor += 1;
        }
    }
    sites
}

fn fraction(value: u64) -> f64 {
    (value >> 11) as f64 / ((1_u64 << 53) as f64)
}

fn warp_x(x: f64, y: f64, phase: f64) -> f64 {
    x + (y * 0.085 + phase).sin() * 4.5 + (x * 0.041 + phase * 0.7).cos() * 2.2
}

fn warp_y(x: f64, y: f64, phase: f64) -> f64 {
    y + (x * 0.075 + phase * 1.3).cos() * 4.0 + (y * 0.047 + phase * 0.5).sin() * 2.0
}

fn blend_color(sites: &[Site], x: i32, y: i32, phase: f64) -> [u8; 3] {
    let wx = warp_x(f64::from(x), f64::from(y), phase);
    let wy = warp_y(f64::from(x), f64::from(y), phase);
    let mut total = 0.0;
    let mut red = 0.0;
    let mut green = 0.0;
    let mut blue = 0.0;
    for site in sites {
        let dx = wx - site.x;
        let dy = (wy - site.y) * 1.15;
        let d2 = dx * dx + dy * dy + 14.0;
        // Smooth inverse-distance falloff: nearby biomes bleed into each other.
        let weight = 1.0 / d2.powf(1.35);
        let (base, _, _) = site.biome.palette();
        red += f64::from(base[0]) * weight;
        green += f64::from(base[1]) * weight;
        blue += f64::from(base[2]) * weight;
        total += weight;
    }
    let inv = 1.0 / total.max(f64::EPSILON);
    [
        (red * inv).round().clamp(0.0, 255.0) as u8,
        (green * inv).round().clamp(0.0, 255.0) as u8,
        (blue * inv).round().clamp(0.0, 255.0) as u8,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generation_is_deterministic() {
        let a = BiomeMap::generate(77);
        let b = BiomeMap::generate(77);
        assert_eq!(a, b);
        let c = BiomeMap::generate(78);
        assert_ne!(a.color_at(10, 10), c.color_at(10, 10));
    }

    #[test]
    fn every_biome_is_present() {
        for seed in 1..=8 {
            let map = BiomeMap::generate(seed);
            assert_eq!(map.present_biomes().len(), BIOME_COUNT);
        }
    }

    #[test]
    fn adjacent_pixels_blend_smoothly() {
        let map = BiomeMap::generate(1234);
        let mut max_delta = 0;
        let mut total_delta = 0_u64;
        let mut samples = 0_u64;
        for y in (0..map.height()).step_by(3) {
            for x in 0..map.width() - 1 {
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
        assert!(average < 12.0, "average neighbor color delta {average}");
        assert!(max_delta < 45, "abrupt transition delta {max_delta}");
    }

    #[test]
    fn biome_names_cover_distinct_regions() {
        let map = BiomeMap::generate(9);
        let names: std::collections::HashSet<&str> =
            Biome::ALL.iter().map(|biome| biome.name()).collect();
        assert_eq!(names.len(), BIOME_COUNT);
        assert!(map.biome_at(10.0, 10.0).name().len() > 1);
    }
}
