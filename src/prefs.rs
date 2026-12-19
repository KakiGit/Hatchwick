//! Small, optional UI preferences kept beside the save file.
//!
//! Preferences are intentionally separate from the pet save: changing shells
//! should never touch save data, and a missing or malformed file simply uses
//! the defaults.

use std::fs;
use std::path::{Path, PathBuf};

use crate::ui::SkinId;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct UiPrefs {
    pub frame_skin: SkinId,
}

impl UiPrefs {
    fn path_for(save_path: &Path) -> PathBuf {
        let mut name = save_path.as_os_str().to_os_string();
        name.push(".ui");
        PathBuf::from(name)
    }

    pub(crate) fn load(save_path: &Path) -> Self {
        fs::read_to_string(Self::path_for(save_path))
            .map(|text| Self::parse(&text))
            .unwrap_or_default()
    }

    pub(crate) fn save(&self, save_path: &Path) -> std::io::Result<()> {
        let path = Self::path_for(save_path);
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, format!("frame={}\n", self.frame_skin.key()))
    }

    fn parse(text: &str) -> Self {
        let mut prefs = Self::default();
        for line in text.lines() {
            let Some((key, value)) = line.trim().split_once('=') else {
                continue;
            };
            if key.trim() == "frame"
                && let Some(skin) = SkinId::parse(value.trim())
            {
                prefs.frame_skin = skin;
            }
        }
        prefs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_the_berry_shell() {
        assert_eq!(UiPrefs::default().frame_skin, SkinId::Meadow);
        assert_eq!(UiPrefs::parse("not a preference"), UiPrefs::default());
    }

    #[test]
    fn parses_known_skins_and_ignores_unknown_values() {
        assert_eq!(UiPrefs::parse("frame=sky\n").frame_skin, SkinId::Sky);
        assert_eq!(UiPrefs::parse("frame=unknown\n").frame_skin, SkinId::Meadow);
    }

    #[test]
    fn round_trips_beside_the_save_file() {
        let dir =
            std::env::temp_dir().join(format!("termagotchi-prefs-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp dir");
        let save = dir.join("save.txt");
        let prefs = UiPrefs {
            frame_skin: SkinId::Frameless,
        };
        prefs.save(&save).expect("save prefs");
        assert_eq!(UiPrefs::load(&save), prefs);
        assert!(dir.join("save.txt.ui").exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
