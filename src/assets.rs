//! Embedded pixel-art assets loaded by [`AssetId`].

/// Stable id for each embedded pixel-art asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssetId {
    Egg,
    Baby,
    Child,
    Teen,
    AdultDewdrop,
    AdultSpark,
    AdultPebble,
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
            Self::Egg => include_str!("../assets/sprites/egg.txt"),
            Self::Baby => include_str!("../assets/sprites/baby.txt"),
            Self::Child => include_str!("../assets/sprites/child.txt"),
            Self::Teen => include_str!("../assets/sprites/teen.txt"),
            Self::AdultDewdrop => include_str!("../assets/sprites/adult_dewdrop.txt"),
            Self::AdultSpark => include_str!("../assets/sprites/adult_spark.txt"),
            Self::AdultPebble => include_str!("../assets/sprites/adult_pebble.txt"),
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
