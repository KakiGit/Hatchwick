//! Selectable shell skins for the main screen and Pocket Journal.
//!
//! A skin bundles a palette with a small set of decorative motifs. Content
//! colours (paper, ink, warnings) stay fixed outside this module so every
//! shell keeps the same readable pages and controls.

use crossterm::style::Color as C;

use super::art::ArtId;
use super::theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum SkinId {
    #[default]
    Meadow,
    Berry,
    Sky,
    Honey,
    Twilight,
    Frameless,
}

impl SkinId {
    pub const ALL: [Self; 6] = [
        Self::Meadow,
        Self::Berry,
        Self::Sky,
        Self::Honey,
        Self::Twilight,
        Self::Frameless,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Berry => "Berry Pop",
            Self::Sky => "Sky Scout",
            Self::Meadow => "Meadow Mint",
            Self::Honey => "Honey Sun",
            Self::Twilight => "Twilight Plum",
            Self::Frameless => "Frameless",
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            Self::Berry => "hearts, stars & sweets",
            Self::Sky => "stars, planets & sky",
            Self::Meadow => "clovers, flowers & dinos",
            Self::Honey => "sunshine, chicks & sweets",
            Self::Twilight => "moons, stars & wishes",
            Self::Frameless => "clean rails, no shell",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Berry => "berry",
            Self::Sky => "sky",
            Self::Meadow => "meadow",
            Self::Honey => "honey",
            Self::Twilight => "twilight",
            Self::Frameless => "frameless",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|skin| skin.key() == value)
    }

    pub fn step(self, delta: i32) -> Self {
        let index = Self::ALL.iter().position(|&skin| skin == self).unwrap_or(0) as i32;
        Self::ALL[(index + delta).rem_euclid(Self::ALL.len() as i32) as usize]
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct JournalPalette {
    pub bg: C,
    pub deep: C,
    pub soft: C,
    pub rule: C,
    pub accent: C,
    pub secondary: C,
    pub edge: C,
}

impl JournalPalette {
    pub const fn classic() -> Self {
        Self {
            bg: theme::TWILIGHT,
            deep: theme::TWILIGHT_DEEP,
            soft: theme::TWILIGHT_SOFT,
            rule: theme::TWILIGHT_RULE,
            accent: theme::GOLD,
            secondary: theme::LAVENDER,
            edge: theme::rgb(0xF0B7C8),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct FrameSkin {
    pub shell: C,
    pub shell_hi: C,
    pub shell_lo: C,
    pub border: C,
    pub ink: C,
    pub muted: C,
    pub bezel: C,
    pub bezel_bg: C,
    pub button_hi: C,
    pub button: C,
    pub button_lo: C,
    pub button_edge: C,
    pub button_ink: C,
    pub accent: C,
    pub heart: C,
    pub alert: C,
    pub pattern: [C; 4],
    pub art_primary: C,
    pub art_light: C,
    pub art_shade: C,
    pub left_stickers: [ArtId; 4],
    pub right_stickers: [ArtId; 4],
    pub journal: JournalPalette,
}

const BERRY: FrameSkin = FrameSkin {
    shell: theme::rgb(0xF6BFD6),
    shell_hi: theme::rgb(0xFFE8EC),
    shell_lo: theme::rgb(0xEE9BC0),
    border: theme::rgb(0x4B2A6B),
    ink: theme::rgb(0x3F2A5C),
    muted: theme::rgb(0x8A648C),
    bezel: theme::rgb(0x6A62C8),
    bezel_bg: theme::rgb(0x2B2560),
    button_hi: theme::rgb(0xFFB4D0),
    button: theme::rgb(0xFF8DB8),
    button_lo: theme::rgb(0xDE6B9B),
    button_edge: theme::rgb(0x603A8A),
    button_ink: theme::rgb(0x3D1E4F),
    accent: theme::rgb(0xFFD86B),
    heart: theme::rgb(0xD9366B),
    alert: theme::rgb(0xD92F5C),
    pattern: [
        theme::rgb(0xFFF1E7),
        theme::rgb(0xFFD8E4),
        theme::rgb(0xF6BDD8),
        theme::rgb(0xE8D9FF),
    ],
    art_primary: theme::rgb(0xFF7FAE),
    art_light: theme::rgb(0xFFD1E2),
    art_shade: theme::rgb(0xD94A85),
    left_stickers: [ArtId::Star, ArtId::Bunny, ArtId::Heart, ArtId::Egg],
    right_stickers: [ArtId::Heart, ArtId::Star, ArtId::Candy, ArtId::Chick],
    journal: JournalPalette {
        bg: theme::rgb(0x2A1F3D),
        deep: theme::rgb(0x1D1530),
        soft: theme::rgb(0x3D2B55),
        rule: theme::rgb(0x5C4275),
        accent: theme::rgb(0xFFD86B),
        secondary: theme::rgb(0xF3A6C5),
        edge: theme::rgb(0xF2A7C2),
    },
};

const SKY: FrameSkin = FrameSkin {
    shell: theme::rgb(0x9FD0F5),
    shell_hi: theme::rgb(0xE6F4FF),
    shell_lo: theme::rgb(0x6AAEE8),
    border: theme::rgb(0x16336B),
    ink: theme::rgb(0x18345F),
    muted: theme::rgb(0x55729B),
    bezel: theme::rgb(0x3D7BD0),
    bezel_bg: theme::rgb(0x12295C),
    button_hi: theme::rgb(0xA6D5FF),
    button: theme::rgb(0x69B6F5),
    button_lo: theme::rgb(0x3F8AD8),
    button_edge: theme::rgb(0x194487),
    button_ink: theme::rgb(0x102F5E),
    accent: theme::rgb(0xFFD866),
    heart: theme::rgb(0x2D6BB5),
    alert: theme::rgb(0xC8284F),
    pattern: [
        theme::rgb(0xF5FBFF),
        theme::rgb(0xD6EBFF),
        theme::rgb(0xB4D8FA),
        theme::rgb(0xC5D3FF),
    ],
    art_primary: theme::rgb(0x58AEF0),
    art_light: theme::rgb(0xC4E5FF),
    art_shade: theme::rgb(0x2F7BC4),
    left_stickers: [ArtId::Star, ArtId::Dino, ArtId::Planet, ArtId::Star],
    right_stickers: [ArtId::Star, ArtId::Rocket, ArtId::Star, ArtId::Car],
    journal: JournalPalette {
        bg: theme::rgb(0x1B2A4A),
        deep: theme::rgb(0x111B36),
        soft: theme::rgb(0x283C64),
        rule: theme::rgb(0x415B8C),
        accent: theme::rgb(0xFFD866),
        secondary: theme::rgb(0x8EC8F2),
        edge: theme::rgb(0x8EC8F2),
    },
};

const MEADOW: FrameSkin = FrameSkin {
    shell: theme::rgb(0xA9DDB9),
    shell_hi: theme::rgb(0xEAF9EC),
    shell_lo: theme::rgb(0x7CC89A),
    border: theme::rgb(0x214D45),
    ink: theme::rgb(0x244A45),
    muted: theme::rgb(0x5E8273),
    bezel: theme::rgb(0x3F9B7A),
    bezel_bg: theme::rgb(0x123D36),
    button_hi: theme::rgb(0xB9EBCB),
    button: theme::rgb(0x7ED3A4),
    button_lo: theme::rgb(0x4FA77F),
    button_edge: theme::rgb(0x245E50),
    button_ink: theme::rgb(0x163C33),
    accent: theme::rgb(0xFFD866),
    heart: theme::rgb(0xD94F72),
    alert: theme::rgb(0xC93C4C),
    pattern: [
        theme::rgb(0xF4FBEE),
        theme::rgb(0xD7F2DD),
        theme::rgb(0xB7E3C7),
        theme::rgb(0xE9F4C4),
    ],
    art_primary: theme::rgb(0xF08AAA),
    art_light: theme::rgb(0xFFD3DF),
    art_shade: theme::rgb(0xD95F85),
    left_stickers: [ArtId::Flower, ArtId::Dino, ArtId::Star, ArtId::Mushroom],
    right_stickers: [ArtId::Heart, ArtId::Bunny, ArtId::Flower, ArtId::Star],
    journal: JournalPalette {
        bg: theme::rgb(0x1A302B),
        deep: theme::rgb(0x11211D),
        soft: theme::rgb(0x27463C),
        rule: theme::rgb(0x3E6758),
        accent: theme::rgb(0xFFD866),
        secondary: theme::rgb(0x8FD9B0),
        edge: theme::rgb(0x8FD9B0),
    },
};

const HONEY: FrameSkin = FrameSkin {
    shell: theme::rgb(0xF5D77E),
    shell_hi: theme::rgb(0xFFF5D6),
    shell_lo: theme::rgb(0xE7B85A),
    border: theme::rgb(0x6B4A1E),
    ink: theme::rgb(0x5A3D1F),
    muted: theme::rgb(0x977344),
    bezel: theme::rgb(0xC9853B),
    bezel_bg: theme::rgb(0x4B2B12),
    button_hi: theme::rgb(0xFFE6A6),
    button: theme::rgb(0xFFC85C),
    button_lo: theme::rgb(0xE09B3A),
    button_edge: theme::rgb(0x8A5521),
    button_ink: theme::rgb(0x4A2A12),
    accent: theme::rgb(0xFF9E5E),
    heart: theme::rgb(0xD95B4A),
    alert: theme::rgb(0xC83E3E),
    pattern: [
        theme::rgb(0xFFF8E3),
        theme::rgb(0xFFE7B8),
        theme::rgb(0xF7D98A),
        theme::rgb(0xFFD2A6),
    ],
    art_primary: theme::rgb(0xFF9A5C),
    art_light: theme::rgb(0xFFE0C2),
    art_shade: theme::rgb(0xE6773C),
    left_stickers: [ArtId::Sun, ArtId::Chick, ArtId::Star, ArtId::Flower],
    right_stickers: [ArtId::Heart, ArtId::Candy, ArtId::Sun, ArtId::Egg],
    journal: JournalPalette {
        bg: theme::rgb(0x33281F),
        deep: theme::rgb(0x221A14),
        soft: theme::rgb(0x4A3A29),
        rule: theme::rgb(0x6B5439),
        accent: theme::rgb(0xFFD36A),
        secondary: theme::rgb(0xFFB46E),
        edge: theme::rgb(0xF2C879),
    },
};

const TWILIGHT: FrameSkin = FrameSkin {
    shell: theme::rgb(0xB9A0E8),
    shell_hi: theme::rgb(0xEFE6FF),
    shell_lo: theme::rgb(0x8E73C9),
    border: theme::rgb(0x342052),
    ink: theme::rgb(0x342052),
    muted: theme::rgb(0x75619A),
    bezel: theme::rgb(0x7A5BC7),
    bezel_bg: theme::rgb(0x281A4E),
    button_hi: theme::rgb(0xD9C6FF),
    button: theme::rgb(0xB596F2),
    button_lo: theme::rgb(0x8A68D0),
    button_edge: theme::rgb(0x4A2E78),
    button_ink: theme::rgb(0x2E1B4D),
    accent: theme::rgb(0xFFD866),
    heart: theme::rgb(0xD95C9E),
    alert: theme::rgb(0xD94F72),
    pattern: [
        theme::rgb(0xF7F1FF),
        theme::rgb(0xE3D6FF),
        theme::rgb(0xCDB9F3),
        theme::rgb(0xF6D6EE),
    ],
    art_primary: theme::rgb(0xE07AC8),
    art_light: theme::rgb(0xFFD4F0),
    art_shade: theme::rgb(0xB04D9A),
    left_stickers: [ArtId::Moon, ArtId::Planet, ArtId::Star, ArtId::Heart],
    right_stickers: [ArtId::Star, ArtId::Rocket, ArtId::Candy, ArtId::Moon],
    journal: JournalPalette {
        bg: theme::rgb(0x211A3A),
        deep: theme::rgb(0x15102A),
        soft: theme::rgb(0x312653),
        rule: theme::rgb(0x4C3D77),
        accent: theme::rgb(0xFFD866),
        secondary: theme::rgb(0xB7A0F2),
        edge: theme::rgb(0xB7A0F2),
    },
};

/// Broad diagonal pastel stripes used behind stickers and buttons.
pub(crate) fn pattern_color(skin: &FrameSkin, x: i32, y: i32) -> C {
    let band = (x + y * 2).rem_euclid(24) / 6;
    skin.pattern[band as usize]
}

pub(crate) fn frame(skin: SkinId) -> Option<&'static FrameSkin> {
    match skin {
        SkinId::Berry => Some(&BERRY),
        SkinId::Sky => Some(&SKY),
        SkinId::Meadow => Some(&MEADOW),
        SkinId::Honey => Some(&HONEY),
        SkinId::Twilight => Some(&TWILIGHT),
        SkinId::Frameless => None,
    }
}
