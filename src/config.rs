use crate::Result;
use ratatui::style::Color;
use serde::Deserialize;
use std::{collections::BTreeMap, env, fs, path::PathBuf};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub github_username: String,
    pub refresh_minutes: u64,
    pub cache_days: i64,
    pub max_articles: i64,
    pub browser: Vec<String>,
    pub mascot: bool,
    pub theme: BTreeMap<String, String>,
    pub keys: BTreeMap<String, char>,
}
impl Config {
    pub fn color(&self, key: &str) -> Color {
        self.theme[key].parse().unwrap_or_default()
    }
    pub fn parse(input: &str) -> Result<Self> {
        let mut base: toml::Table = toml::from_str(include_str!("../default.toml"))?;
        for (key, value) in toml::from_str::<toml::Table>(input)? {
            if let (Some(t), Some(v)) = (
                base.get_mut(&key).and_then(|x| x.as_table_mut()),
                value.as_table(),
            ) {
                for (k, v) in v {
                    if !t.contains_key(k) {
                        return Err(format!("Unknown {key}.{k}").into());
                    }
                    t.insert(k.clone(), v.clone());
                }
            } else {
                base.insert(key, value);
            }
        }
        let cfg: Config = base.try_into()?;
        let mut seen = std::collections::HashSet::new();
        if cfg
            .keys
            .values()
            .any(|k| k.is_control() || !seen.insert(*k))
        {
            return Err("Duplicate or invalid keybinding".into());
        }
        if cfg.theme.values().any(|v| v.parse::<Color>().is_err()) {
            return Err("Invalid theme color".into());
        }
        if cfg.browser.first().is_none_or(String::is_empty)
            || cfg.refresh_minutes > 525600
            || !(1..=36500).contains(&cfg.cache_days)
            || !(1..=50000).contains(&cfg.max_articles)
            || !cfg
                .github_username
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            return Err("Invalid configuration".into());
        }
        Ok(cfg)
    }
    pub fn load() -> Result<(Self, PathBuf)> {
        let home = PathBuf::from(env::var_os("HOME").ok_or("HOME missing")?);
        let dir = |name: &str, fallback: &str| -> Result<PathBuf> {
            let d = env::var_os(format!("XDG_{name}_HOME"))
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .unwrap_or_else(|| home.join(fallback))
                .join("alpaca-feed");
            fs::create_dir_all(&d)?;
            Ok(d)
        };
        let file = dir("CONFIG", ".config")?.join("config.toml");
        let input = match fs::read_to_string(file) {
            Ok(v) => v,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e.into()),
        };
        let cache = dir("CACHE", ".cache")?;
        // Keep the durable database in data. SQLite may discard temporary sort files.
        // SAFETY: load runs on the sole main thread before Tokio or terminal initialization.
        unsafe { env::set_var("SQLITE_TMPDIR", cache) };
        Ok((
            Self::parse(&input)?,
            dir("DATA", ".local/share")?.join("feed.sqlite3"),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn partial_config() {
        let cfg = Config::parse("mascot=false\n[keys]\nadd='+'\n[theme]\npink='#ff99cc'").unwrap();
        assert!(!cfg.mascot);
        assert_eq!(cfg.color("pink"), Color::Rgb(255, 153, 204));
        assert_eq!(cfg.keys["add"], '+');
        assert_eq!(cfg.keys["up"], 'k');
        assert!(Config::parse("[keys]\nadd='q'").is_err());
    }
}
