//! UI preferences only. No pending renderer setting is silently applied.
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preferences {
    pub scale_percent: u16,
    pub dark: bool,
    pub grid: bool,
    pub console: bool,
    pub help: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            scale_percent: 100,
            dark: true,
            grid: true,
            console: true,
            help: true,
        }
    }
}

impl Preferences {
    pub fn valid(self) -> bool {
        (80..=125).contains(&self.scale_percent)
    }

    pub fn encode(self) -> String {
        format!(
            "version=1\nscale_percent={}\ndark={}\ngrid={}\nconsole={}\nhelp={}\n",
            self.scale_percent, self.dark, self.grid, self.console, self.help
        )
    }

    pub fn decode(text: &str) -> Result<Self, String> {
        let mut result = Self::default();
        let mut version = false;
        let mut keys = std::collections::BTreeSet::new();
        for line in text.lines().filter(|s| !s.trim().is_empty()) {
            let (key, value) = line
                .split_once('=')
                .ok_or_else(|| "Ligne de préférence invalide".to_owned())?;
            if !keys.insert(key) {
                return Err(format!("Clé dupliquée : {key}"));
            }
            let boolean = || {
                value
                    .parse::<bool>()
                    .map_err(|_| format!("Booléen invalide : {key}"))
            };
            match key {
                "version" if value == "1" => version = true,
                "version" => return Err("Version de préférences non supportée".to_owned()),
                "scale_percent" => {
                    result.scale_percent =
                        value.parse().map_err(|_| "Échelle invalide".to_owned())?
                }
                "dark" => result.dark = boolean()?,
                "grid" => result.grid = boolean()?,
                "console" => result.console = boolean()?,
                "help" => result.help = boolean()?,
                _ => {} // Allow optional fields from compatible future versions.
            }
        }
        if !version || !result.valid() {
            return Err("Version absente ou échelle hors limites (80–125 %)".to_owned());
        }
        Ok(result)
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        match std::fs::read_to_string(path) {
            Ok(text) => Self::decode(&text),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(format!("Lecture impossible : {error}")),
        }
    }

    pub fn save(self, path: &Path) -> Result<(), String> {
        if !self.valid() {
            return Err("Préférences hors limites".to_owned());
        }
        let temporary = path.with_extension("ui.tmp");
        std::fs::write(&temporary, self.encode()).map_err(|e| e.to_string())?;
        if let Err(error) = std::fs::rename(&temporary, path) {
            let _ = std::fs::remove_file(temporary);
            return Err(error.to_string());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versioned_preferences_round_trip() {
        let p = Preferences {
            scale_percent: 125,
            dark: false,
            grid: false,
            console: false,
            help: true,
        };
        assert_eq!(Preferences::decode(&p.encode()), Ok(p));
        assert_eq!(
            Preferences::decode("version=1\n"),
            Ok(Preferences::default())
        );
    }

    #[test]
    fn reject_invalid_preferences() {
        for text in [
            "",
            "version=2",
            "version=1\nscale_percent=126",
            "version=1\nscale_percent=79",
            "version=1\ngrid=maybe",
            "version=1\nversion=1",
            "version=1\nbroken",
        ] {
            assert!(Preferences::decode(text).is_err(), "{text}");
        }
    }

    #[test]
    fn save_load_and_replace() {
        let dir = std::env::temp_dir().join(format!("asterive-pref-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("prefs.ui");
        assert_eq!(Preferences::load(&path), Ok(Preferences::default()));
        Preferences::default().save(&path).unwrap();
        let new = Preferences {
            grid: false,
            scale_percent: 110,
            ..Preferences::default()
        };
        new.save(&path).unwrap();
        assert_eq!(Preferences::load(&path), Ok(new));
        assert!(!path.with_extension("ui.tmp").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
