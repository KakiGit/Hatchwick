//! Embedded pixel-art assets loaded by [`AssetId`] and [`PetAsset`].

use crate::game::SpriteSet;

/// Stable id for each non-pet embedded pixel-art asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssetId {
    Cloud,
    Heart,
    Fruit,
    Star,
    Rock,
    Basket,
}

impl AssetId {
    pub fn text(self) -> &'static str {
        match self {
            Self::Cloud => include_str!("../assets/sprites/cloud.txt"),
            Self::Heart => include_str!("../assets/sprites/heart.txt"),
            Self::Fruit => include_str!("../assets/sprites/fruit.txt"),
            Self::Star => include_str!("../assets/sprites/star.txt"),
            Self::Rock => include_str!("../assets/sprites/rock.txt"),
            Self::Basket => include_str!("../assets/sprites/basket.txt"),
        }
    }

    /// Split the asset into trimmed pixel rows.
    pub fn rows(self) -> Vec<&'static str> {
        self.text().trim_matches('\n').lines().collect()
    }
}

/// Logical pet sprite asset; resolved to the selected sprite family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum PetAsset {
    Egg,
    Baby,
    BabySideA,
    BabySideB,
    Child,
    ChildSideA,
    ChildSideB,
    Teen,
    TeenSideA,
    TeenSideB,
    AdultDewdrop,
    AdultDewdropSideA,
    AdultDewdropSideB,
    AdultSpark,
    AdultSparkSideA,
    AdultSparkSideB,
    AdultPebble,
    AdultPebbleSideA,
    AdultPebbleSideB,
}

macro_rules! family_pet_text {
    ($this:expr, $prefix:literal) => {
        match $this {
            PetAsset::Egg => include_str!("../assets/sprites/egg.txt"),
            PetAsset::Baby => include_str!(concat!("../assets/sprites/", $prefix, "_baby.txt")),
            PetAsset::BabySideA => {
                include_str!(concat!("../assets/sprites/", $prefix, "_baby_side_a.txt"))
            }
            PetAsset::BabySideB => {
                include_str!(concat!("../assets/sprites/", $prefix, "_baby_side_b.txt"))
            }
            PetAsset::Child => include_str!(concat!("../assets/sprites/", $prefix, "_child.txt")),
            PetAsset::ChildSideA => {
                include_str!(concat!("../assets/sprites/", $prefix, "_child_side_a.txt"))
            }
            PetAsset::ChildSideB => {
                include_str!(concat!("../assets/sprites/", $prefix, "_child_side_b.txt"))
            }
            PetAsset::Teen => include_str!(concat!("../assets/sprites/", $prefix, "_teen.txt")),
            PetAsset::TeenSideA => {
                include_str!(concat!("../assets/sprites/", $prefix, "_teen_side_a.txt"))
            }
            PetAsset::TeenSideB => {
                include_str!(concat!("../assets/sprites/", $prefix, "_teen_side_b.txt"))
            }
            PetAsset::AdultDewdrop => {
                include_str!(concat!("../assets/sprites/", $prefix, "_adult_dewdrop.txt"))
            }
            PetAsset::AdultDewdropSideA => include_str!(concat!(
                "../assets/sprites/",
                $prefix,
                "_adult_dewdrop_side_a.txt"
            )),
            PetAsset::AdultDewdropSideB => include_str!(concat!(
                "../assets/sprites/",
                $prefix,
                "_adult_dewdrop_side_b.txt"
            )),
            PetAsset::AdultSpark => {
                include_str!(concat!("../assets/sprites/", $prefix, "_adult_spark.txt"))
            }
            PetAsset::AdultSparkSideA => include_str!(concat!(
                "../assets/sprites/",
                $prefix,
                "_adult_spark_side_a.txt"
            )),
            PetAsset::AdultSparkSideB => include_str!(concat!(
                "../assets/sprites/",
                $prefix,
                "_adult_spark_side_b.txt"
            )),
            PetAsset::AdultPebble => {
                include_str!(concat!("../assets/sprites/", $prefix, "_adult_pebble.txt"))
            }
            PetAsset::AdultPebbleSideA => include_str!(concat!(
                "../assets/sprites/",
                $prefix,
                "_adult_pebble_side_a.txt"
            )),
            PetAsset::AdultPebbleSideB => include_str!(concat!(
                "../assets/sprites/",
                $prefix,
                "_adult_pebble_side_b.txt"
            )),
        }
    };
}

impl PetAsset {
    pub fn text(self, set: SpriteSet) -> &'static str {
        match set {
            SpriteSet::Classic => match self {
                Self::Egg => include_str!("../assets/sprites/egg.txt"),
                Self::Baby => include_str!("../assets/sprites/baby.txt"),
                Self::BabySideA => include_str!("../assets/sprites/baby_side_a.txt"),
                Self::BabySideB => include_str!("../assets/sprites/baby_side_b.txt"),
                Self::Child => include_str!("../assets/sprites/child.txt"),
                Self::ChildSideA => include_str!("../assets/sprites/child_side_a.txt"),
                Self::ChildSideB => include_str!("../assets/sprites/child_side_b.txt"),
                Self::Teen => include_str!("../assets/sprites/teen.txt"),
                Self::TeenSideA => include_str!("../assets/sprites/teen_side_a.txt"),
                Self::TeenSideB => include_str!("../assets/sprites/teen_side_b.txt"),
                Self::AdultDewdrop => include_str!("../assets/sprites/adult_dewdrop.txt"),
                Self::AdultDewdropSideA => {
                    include_str!("../assets/sprites/adult_dewdrop_side_a.txt")
                }
                Self::AdultDewdropSideB => {
                    include_str!("../assets/sprites/adult_dewdrop_side_b.txt")
                }
                Self::AdultSpark => include_str!("../assets/sprites/adult_spark.txt"),
                Self::AdultSparkSideA => {
                    include_str!("../assets/sprites/adult_spark_side_a.txt")
                }
                Self::AdultSparkSideB => {
                    include_str!("../assets/sprites/adult_spark_side_b.txt")
                }
                Self::AdultPebble => include_str!("../assets/sprites/adult_pebble.txt"),
                Self::AdultPebbleSideA => {
                    include_str!("../assets/sprites/adult_pebble_side_a.txt")
                }
                Self::AdultPebbleSideB => {
                    include_str!("../assets/sprites/adult_pebble_side_b.txt")
                }
            },
            SpriteSet::Floaty => family_pet_text!(self, "floaty"),
            SpriteSet::Ember => family_pet_text!(self, "ember"),
            SpriteSet::Tide => family_pet_text!(self, "tide"),
            SpriteSet::Sprout => family_pet_text!(self, "sprout"),
        }
    }

    pub fn rows(self, set: SpriteSet) -> Vec<&'static str> {
        self.text(set).trim_matches('\n').lines().collect()
    }
}
