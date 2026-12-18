use crate::{
    Result,
    config::Config,
    parse::{Article, web},
};
use rusqlite::{Connection, params};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct Feed {
    pub id: i64,
    pub url: String,
    pub name: String,
    pub etag: String,
    pub modified: String,
    pub failures: u32,
    pub retry: i64,
    pub last: i64,
    pub error: String,
}
#[derive(Debug)]
pub struct Row {
    pub id: i64,
    pub feed: i64,
    pub name: String,
    pub read: bool,
    pub saved: bool,
    pub a: Article,
}
pub struct Db(pub Connection);
impl Db {
    pub fn open(path: &Path, c: &Config) -> Result<Self> {
        let db = Self(Connection::open(path)?);
        db.0.busy_timeout(std::time::Duration::from_millis(300))?;
        db.0.execute_batch("PRAGMA foreign_keys=ON;
 CREATE TABLE IF NOT EXISTS feeds(id INTEGER PRIMARY KEY AUTOINCREMENT,url TEXT UNIQUE,name TEXT,custom INTEGER,
 etag TEXT DEFAULT '',modified TEXT DEFAULT '',failures INTEGER DEFAULT 0,retry INTEGER DEFAULT 0,last INTEGER DEFAULT 0,error TEXT DEFAULT '');
 CREATE TABLE IF NOT EXISTS items(id INTEGER PRIMARY KEY, feed INTEGER REFERENCES feeds ON DELETE CASCADE,
 uid TEXT,url TEXT,title TEXT,author TEXT,repo TEXT,kind TEXT,category TEXT,time INTEGER,body TEXT,seen INTEGER DEFAULT (unixepoch()),
 read INTEGER DEFAULT 0,saved INTEGER DEFAULT 0,UNIQUE(feed,uid));
 CREATE INDEX IF NOT EXISTS links ON items(feed,url);
 CREATE INDEX IF NOT EXISTS recent ON items(time DESC);")?;
        if db
            .0
            .query_row("PRAGMA user_version", [], |r| r.get::<_, i32>(0))?
            == 0
        {
            if !c.github_username.is_empty() {
                db.add(
                    &format!("https://github.com/{}.atom", c.github_username),
                    &format!("@{}", c.github_username),
                )?;
            }
            db.0.execute_batch("PRAGMA user_version=1")?;
        }
        Ok(db)
    }
    pub fn feeds(&self) -> Result<Vec<Feed>> {
        let mut s = self.0.prepare(
            "SELECT id,url,name,etag,modified,failures,retry,last,error FROM feeds ORDER BY id",
        )?;
        Ok(s.query_map([], |r| {
            Ok(Feed {
                id: r.get(0)?,
                url: r.get(1)?,
                name: r.get(2)?,
                etag: r.get(3)?,
                modified: r.get(4)?,
                failures: r.get(5)?,
                retry: r.get(6)?,
                last: r.get(7)?,
                error: r.get(8)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?)
    }
    pub fn add(&self, url: &str, name: &str) -> Result<usize> {
        let mut u = web(url)?;
        u.set_fragment(None);
        let name = crate::parse::clean(name);
        let label = if name.is_empty() {
            u.host_str().unwrap_or(url)
        } else {
            &name
        };
        Ok(self.0.execute(
            "INSERT OR IGNORE INTO feeds(url,name,custom) VALUES(?,?,?)",
            params![u.as_str(), label, !name.is_empty()],
        )?)
    }
    pub fn store(
        &mut self,
        id: i64,
        data: Option<(String, Vec<Article>)>,
        etag: &str,
        modified: &str,
        c: &Config,
    ) -> Result<()> {
        let tx = self.0.transaction()?;
        if let Some((name, items)) = data {
            tx.execute("UPDATE feeds SET name=CASE WHEN custom OR ?1='' THEN name ELSE ?1 END,etag=?2,modified=?3 WHERE id=?4",params![name,etag,modified,id])?;
            for a in items.into_iter().rev() {
                // A push and a star may share a repository URL. GitHub event IDs distinguish them.
                if a.kind == "Article" && !a.url.is_empty() {
                    tx.execute(
                        "UPDATE OR IGNORE items SET uid=? WHERE feed=? AND url=?",
                        params![a.uid, id, a.url],
                    )?;
                }
                tx.execute("INSERT INTO items(feed,uid,url,title,author,repo,kind,category,time,body)
 VALUES(?,?,?,?,?,?,?,?,?,?) ON CONFLICT(feed,uid) DO UPDATE SET url=excluded.url,title=excluded.title,
 author=excluded.author,repo=excluded.repo,kind=excluded.kind,category=excluded.category,body=excluded.body,seen=unixepoch()",
 params![id,a.uid,a.url,a.title,a.author,a.repo,a.kind,a.category,a.time,a.body])?;
            }
        }
        tx.execute(
            "UPDATE feeds SET failures=0,retry=0,last=unixepoch(),error='' WHERE id=?",
            [id],
        )?;
        tx.execute(
            "DELETE FROM items WHERE saved=0 AND seen<unixepoch()-?",
            [c.cache_days * 86400],
        )?;
        tx.execute("DELETE FROM items WHERE id IN (SELECT id FROM items WHERE saved=0 ORDER BY time DESC,id DESC LIMIT -1 OFFSET ?)",[c.max_articles])?;
        tx.commit()?;
        Ok(())
    }
    pub fn rows(&self, view: usize, feed: i64, search: &str, category: &str) -> Result<Vec<Row>> {
        let mut s=self.0.prepare("SELECT i.id,feed,name,read,saved,i.url,title,author,repo,kind,category,time,substr(body,1,180)
 FROM items i JOIN feeds f ON f.id=feed WHERE
 CASE ?1 WHEN 0 THEN 1 WHEN 1 THEN kind!='Article' WHEN 2 THEN kind='Article' WHEN 3 THEN NOT read WHEN 4 THEN saved ELSE feed=?2 END
 AND (?3='' OR instr(lower(title||' '||body||' '||author||' '||repo||' '||name||' '||kind),lower(?3)))
 AND (?4='' OR instr(lower(category||' '||kind),lower(?4))) ORDER BY time DESC,i.id DESC")?;
        Ok(s.query_map(params![view, feed, search, category], |r| {
            Ok(Row {
                id: r.get(0)?,
                feed: r.get(1)?,
                name: r.get(2)?,
                read: r.get(3)?,
                saved: r.get(4)?,
                a: Article {
                    url: r.get(5)?,
                    title: r.get(6)?,
                    author: r.get(7)?,
                    repo: r.get(8)?,
                    kind: r.get(9)?,
                    category: r.get(10)?,
                    time: r.get(11)?,
                    body: r.get(12)?,
                    ..Article::default()
                },
            })
        })?
        .collect::<rusqlite::Result<_>>()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restart_and_dedup() -> Result<()> {
        let dir = std::env::temp_dir().join(format!(
            "af-{}-{}",
            std::process::id(),
            chrono::Utc::now().timestamp_micros()
        ));
        std::fs::create_dir(&dir)?;
        let path = dir.join("test.db");
        let cfg = Config::parse("github_username=''\nmax_articles=1")?;
        let mut db = Db::open(&path, &cfg)?;
        db.add("https://example.org", "A")?;
        let put = |db: &mut Db, id: &str, url: &str, time: i64| {
            db.store(
                1,
                Some((
                    "B".into(),
                    vec![Article {
                        uid: id.into(),
                        kind: "Article".into(),
                        url: url.into(),
                        category: "Tech".into(),
                        title: "Test".into(),
                        time,
                        ..Article::default()
                    }],
                )),
                "etag",
                "date",
                &cfg,
            )
        };
        put(&mut db, "one", "https://example.org/1", 1)?;
        db.0.execute("UPDATE items SET read=1,saved=1", [])?;
        put(&mut db, "two", "https://example.org/1", 1)?;
        put(&mut db, "two", "https://example.org/2", 1)?;
        drop(db);
        let mut db = Db::open(&path, &cfg)?;
        let rows = db.rows(0, 0, "test", "tech")?;
        assert_eq!(rows.len(), 1);
        assert!(rows[0].read && rows[0].saved);
        assert_eq!(db.feeds()?[0].etag, "etag");
        put(&mut db, "three", "https://example.org/3", 2)?;
        put(&mut db, "four", "https://example.org/4", 3)?;
        assert_eq!(db.rows(0, 0, "", "")?.len(), 2);
        assert_eq!(db.rows(3, 0, "", "")?.len(), 1);
        drop(db);
        std::fs::remove_file(path)?;
        std::fs::remove_dir(dir)?;
        Ok(())
    }
}
