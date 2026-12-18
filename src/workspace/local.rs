use super::*;
use rusqlite::{Connection, params};
use std::{env, fs, os::unix::fs::PermissionsExt, path::Path, process::Command};

#[derive(serde::Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub roots: Vec<PathBuf>,
    pub repository: String,
    pub username: String,
}
pub struct Store {
    pub db: Connection,
    pub dir: PathBuf,
    pub settings: Settings,
    pub cwd: PathBuf,
}
fn private(path: &Path) -> Result<()> {
    if path.is_symlink() {
        return Err("Refusing symlink for private directory".into());
    }
    fs::create_dir_all(path)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    Ok(())
}
pub fn repo_name(s: &str) -> bool {
    let Some((owner, name)) = s.split_once('/') else {
        return false;
    };
    [owner, name].iter().all(|v| {
        !v.is_empty()
            && *v != "."
            && *v != ".."
            && !v.starts_with('-')
            && v.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    })
}
pub fn git(path: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .current_dir(path)
        .args(args)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}
pub fn origin(path: &Path) -> Option<String> {
    let u = git(path, &["remote", "get-url", "origin"])?;
    let s = [
        "https://github.com/",
        "git@github.com:",
        "ssh://git@github.com/",
    ]
    .iter()
    .find_map(|p| u.strip_prefix(p))?
    .trim_end_matches('/')
    .trim_end_matches(".git");
    repo_name(s).then(|| s.into())
}
impl Store {
    pub fn new() -> Result<Self> {
        let home = PathBuf::from(env::var_os("HOME").ok_or("Missing HOME")?);
        let xdg = |k: &str, default: &str| {
            env::var_os(k)
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .unwrap_or_else(|| home.join(default))
                .join("alpaca-git")
        };
        let dir = xdg("XDG_DATA_HOME", ".local/share");
        private(&dir)?;
        let config = xdg("XDG_CONFIG_HOME", ".config");
        private(&config)?;
        let file = config.join("config.toml");
        let settings: Settings = if file.exists() {
            toml::from_str(&fs::read_to_string(file)?)?
        } else {
            Settings::default()
        };
        if !settings.repository.is_empty() && !repo_name(&settings.repository) {
            return Err("Invalid repository".into());
        }
        let db = Connection::open(dir.join("workspace.sqlite3"))?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS marks(kind TEXT,name TEXT,at INTEGER,PRIMARY KEY(kind,name));
            CREATE TABLE IF NOT EXISTS pages(viewer TEXT, page TEXT, data TEXT, at INTEGER,
            PRIMARY KEY(viewer,page));")?;
        let cwd = env::current_dir()?;
        let cwd = git(&cwd, &["rev-parse", "--show-toplevel"])
            .map(PathBuf::from)
            .unwrap_or(cwd);
        Ok(Self {
            db,
            dir,
            settings,
            cwd,
        })
    }
    // Store only profile and repository indexes. Never persist issue bodies, notifications or logs.
    pub fn save_page(&self, viewer: &str, page: &str, cards: &[Item]) -> Result<()> {
        if !matches!(page, "hub" | "repos" | "stars") && !page.starts_with("hub/") {
            return Ok(());
        }
        let mut safe = cards.to_vec();
        if !page.starts_with("hub") {
            for card in &mut safe {
                card.body.clear();
            }
        }
        let data = serde_json::to_string(&safe)?;
        if data.len() <= 131072 {
            self.db.execute(
                "INSERT OR REPLACE INTO pages VALUES(?,?,?,unixepoch())",
                params![viewer, page, data],
            )?;
            self.db.execute(
                "DELETE FROM pages WHERE at < unixepoch()-2592000 OR rowid NOT IN
                (SELECT rowid FROM pages ORDER BY at DESC,rowid DESC LIMIT 24)",
                [],
            )?;
        }
        Ok(())
    }
    pub fn cached(&self, viewer: &str, page: &str) -> Option<Vec<Item>> {
        let data: String = self
            .db
            .query_row(
                "SELECT data FROM pages WHERE viewer=? AND page=?
            AND at >= unixepoch()-2592000",
                params![viewer, page],
                |r| r.get(0),
            )
            .ok()?;
        serde_json::from_str(&data).ok()
    }
    pub fn marked(&self, k: &str) -> Result<Vec<String>> {
        Ok(self
            .db
            .prepare("SELECT name FROM marks WHERE kind=? ORDER BY at DESC")?
            .query_map([k], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?)
    }
    pub fn mark(&self, k: &str, name: &str) -> Result<bool> {
        if k != "recent"
            && self
                .db
                .execute("DELETE FROM marks WHERE kind=? AND name=?", [k, name])?
                != 0
        {
            return Ok(false);
        }
        self.db.execute(
            "INSERT OR REPLACE INTO marks VALUES(?,?,unixepoch())",
            params![k, name],
        )?;
        self.db.execute("DELETE FROM marks WHERE kind='recent' AND name NOT IN(SELECT name FROM marks WHERE kind='recent' ORDER BY at DESC LIMIT 30)",[])?;
        Ok(true)
    }
    pub fn paths(&self) -> Vec<PathBuf> {
        let mut out = vec![];
        let mut push = |p: PathBuf| {
            if p.join(".git").exists() && !out.contains(&p) {
                out.push(p)
            }
        };
        push(self.cwd.clone());
        for p in self.marked("recent").unwrap_or_default() {
            push(p.into())
        }
        for p in &self.settings.roots {
            let p = if let Ok(path) = p.strip_prefix("~") {
                PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(path)
            } else {
                p.clone()
            };
            push(p.clone());
            if let Ok(ls) = fs::read_dir(p) {
                for e in ls.flatten().take(2000) {
                    if e.file_type().is_ok_and(|t| t.is_dir()) {
                        push(e.path())
                    }
                }
            }
        }
        out
    }
    pub fn local_cards(&self) -> Vec<Item> {
        self.paths()
            .iter()
            .map(|p| {
                Item::new(
                    p.file_name().unwrap_or_default().to_string_lossy(),
                    projects::local_summary(p),
                    p.display().to_string(),
                    Target::new("git").path(p.to_string_lossy()),
                )
            })
            .collect()
    }
    pub fn lazy(&self, path: &Path, offline: bool) -> Result<()> {
        if !path.join(".git").exists() {
            return Err("Choose a Git worktree".into());
        }
        let dir = self.dir.join("lazygit");
        private(&dir)?;
        let yml = dir.join("alpaca.yml");
        fs::write(&yml, include_str!("../../integrations/lazygit/config.yml"))?;
        self.mark("recent", &path.to_string_lossy())?;
        let mut cmd = Command::new("lazygit");
        cmd.current_dir(path)
            .env("ALPACA_GIT_BIN", env::current_exe()?)
            .args(["--use-config-dir"])
            .arg(dir)
            .arg("--use-config-file")
            .arg(yml);
        if offline {
            cmd.env("ALPACA_GIT_OFFLINE", "1");
        }
        if !cmd.status()?.success() {
            return Err("LazyGit failed".into());
        }
        Ok(())
    }
}
