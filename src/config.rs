//! x4pack.toml in the folder of a mod, or the file of --config: what `pack` and `release` leave out or do not pack. The file is optional.

use serde::Deserialize;
use std::path::{Path, PathBuf};

const NAME: &str = "x4pack.toml";

/// A wrong name of a key is an error: a typing error must not put files in a mod that do not belong there
#[derive(Deserialize, Default, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Patterns of files that are left out, like --skip
    pub ignore: Vec<String>,
    /// Patterns of files that `release` copies as normal files
    pub loose: Vec<String>,
    /// The file of --config
    #[serde(skip)]
    file: Option<PathBuf>,
}

impl Config {
    /// `file` replaces x4pack.toml in the folder, and must exist
    pub fn load(folder: &Path, file: Option<&Path>) -> Result<Config, String> {
        let path = file.map_or_else(|| folder.join(NAME), PathBuf::from);
        let mut config: Config = match std::fs::read_to_string(&path) {
            Ok(text) => toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?,
            Err(e) if file.is_none() && e.kind() == std::io::ErrorKind::NotFound => Config::default(),
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
        config.file = file.and_then(|f| f.canonicalize().ok());
        Ok(config)
    }

    /// A configuration never belongs in a mod. `path` is the path in the mod.
    pub fn is_config(&self, path: &str, file: &Path) -> bool {
        path.eq_ignore_ascii_case(NAME) || (self.file.is_some() && file.canonicalize().ok() == self.file)
    }
}
