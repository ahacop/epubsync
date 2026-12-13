//! The config file: the library folder path and, when the reader sets
//! them, the word count ranges that sync makes Kobo collections from. It
//! lives in the XDG config directory, or at the path in `EPUBSYNC_CONFIG`
//! when that is set. Each binary reads the variable once at start and
//! passes the path on.
//!
//! A range is one `[[length]]` table with a `name` and a `from`, a
//! `below`, or both. A book is in the range when its word count is at
//! least `from` and less than `below`. Ranges can overlap and can leave
//! gaps. A file with no `[[length]]` table gets the eight ranges in
//! `default_lengths`, and `length = []` gives none.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub library: PathBuf,
    #[serde(default, rename = "length", skip_serializing_if = "Option::is_none")]
    pub lengths: Option<Vec<Length>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Length {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub below: Option<u64>,
}

impl Length {
    pub fn holds(&self, words: u64) -> bool {
        self.from.is_none_or(|from| words >= from) && self.below.is_none_or(|below| words < below)
    }
}

impl Config {
    pub fn lengths(&self) -> Vec<Length> {
        self.lengths.clone().unwrap_or_else(default_lengths)
    }
}

pub fn default_lengths() -> Vec<Length> {
    let limits = [7_500, 17_500, 40_000, 70_000, 100_000, 150_000, 250_000];
    let names = [
        "length-1-short-story",
        "length-2-novelette",
        "length-3-novella",
        "length-4-short-novel",
        "length-5-novel",
        "length-6-long-novel",
        "length-7-very-long-novel",
        "length-8-epic",
    ];
    names
        .iter()
        .enumerate()
        .map(|(i, name)| Length {
            name: name.to_string(),
            from: i.checked_sub(1).map(|i| limits[i]),
            below: limits.get(i).copied(),
        })
        .collect()
}

fn check(lengths: &[Length]) -> Result<()> {
    for length in lengths {
        let name = &length.name;
        if name.trim().is_empty() {
            return Err(anyhow!("a length range has an empty name"));
        }
        match (length.from, length.below) {
            (None, None) => {
                return Err(anyhow!("the length range {name} has no from and no below"));
            }
            (Some(from), Some(below)) if from >= below => {
                return Err(anyhow!(
                    "the length range {name} has a from that is not less than its below"
                ));
            }
            _ => {}
        }
    }
    Ok(())
}

/// The message every command prints when the config file is missing.
pub fn missing_message(path: &Path) -> String {
    format!(
        "no config file at {}. Run `epubsync init <folder>` to create a library.",
        path.display()
    )
}

pub fn path() -> Result<PathBuf> {
    if let Some(p) = std::env::var_os("EPUBSYNC_CONFIG") {
        return Ok(PathBuf::from(p));
    }
    let dirs = directories::ProjectDirs::from("", "", "epubsync")
        .ok_or_else(|| anyhow!("no home directory to place the config file in"))?;
    Ok(dirs.config_dir().join("config.toml"))
}

pub fn load(path: &Path) -> Result<Config> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(anyhow!(missing_message(path)));
        }
        Err(e) => return Err(e).with_context(|| format!("read {}", path.display())),
    };
    let config: Config =
        toml::from_str(&text).with_context(|| format!("parse {}", path.display()))?;
    check(config.lengths.as_deref().unwrap_or_default())
        .with_context(|| format!("read {}", path.display()))?;
    Ok(config)
}

pub fn save(path: &Path, config: &Config) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).with_context(|| format!("create {}", parent.display()))?;
    }
    let text = toml::to_string(config)?;
    std::fs::write(path, text).with_context(|| format!("write {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load_text(text: &str) -> Result<Config> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        std::fs::write(&path, text).unwrap();
        load(&path)
    }

    #[test]
    fn a_file_with_no_length_table_gets_the_eight_ranges() {
        let lengths = load_text("library = \"/books\"\n").unwrap().lengths();
        assert_eq!(lengths.len(), 8);
        assert_eq!(
            lengths[0],
            Length {
                name: "length-1-short-story".into(),
                from: None,
                below: Some(7_500),
            }
        );
        assert_eq!(
            lengths[7],
            Length {
                name: "length-8-epic".into(),
                from: Some(250_000),
                below: None,
            }
        );
        for words in [0, 7_499, 7_500, 39_999, 40_000, 249_999, 250_000, 2_000_000] {
            let holding: Vec<&Length> = lengths.iter().filter(|l| l.holds(words)).collect();
            assert_eq!(holding.len(), 1, "{words}");
        }
        assert!(lengths[2].holds(17_500) && lengths[2].holds(39_999));
        assert!(!lengths[2].holds(40_000) && !lengths[2].holds(17_499));
    }

    #[test]
    fn the_file_can_set_the_ranges_or_turn_them_off() {
        let config = load_text(
            "library = \"/books\"\n\n[[length]]\nname = \"short\"\nbelow = 20000\n\n\
             [[length]]\nname = \"long\"\nfrom = 150000\n",
        )
        .unwrap();
        let names: Vec<String> = config.lengths().into_iter().map(|l| l.name).collect();
        assert_eq!(names, ["short", "long"]);
        assert!(
            load_text("library = \"/books\"\nlength = []\n")
                .unwrap()
                .lengths()
                .is_empty()
        );
    }

    #[test]
    fn a_range_with_no_bound_or_with_bounds_out_of_order_is_an_error() {
        for table in [
            "name = \"all\"",
            "name = \"\"\nbelow = 5",
            "name = \"odd\"\nfrom = 10\nbelow = 10",
            "name = \"typo\"\nbellow = 10",
        ] {
            let text = format!("library = \"/books\"\n\n[[length]]\n{table}\n");
            assert!(load_text(&text).is_err(), "{table}");
        }
    }

    #[test]
    fn save_writes_no_length_table_for_the_default_ranges() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let config = Config {
            library: PathBuf::from("/books"),
            lengths: None,
        };
        save(&path, &config).unwrap();
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "library = \"/books\"\n"
        );
    }
}
