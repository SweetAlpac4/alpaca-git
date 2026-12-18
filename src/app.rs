use crate::{
    Config, Db, Msg, Result,
    db::{Feed, Row},
    net,
};
use crossterm::event::{KeyCode as K, KeyEvent, KeyModifiers};
use rusqlite::params;
use std::{
    collections::{HashSet, VecDeque},
    process::{Command, Stdio},
    sync::mpsc::Sender,
};

pub const VIEWS: [&str; 5] = [
    "All Activities",
    "GitHub",
    "RSS Feeds",
    "Unread",
    "Bookmarks",
];
pub const SIDE: u8 = 0;
pub const LIST: u8 = 1;
pub const DETAIL: u8 = 2;

pub struct App {
    pub cfg: Config,
    db: Db,
    pub feeds: Vec<Feed>,
    pub rows: Vec<Row>,
    pub view: usize,
    pub pos: usize,
    pub viewport: crate::cards::Viewport,
    pub focus: u8,
    pub scroll: u16,
    pub max_scroll: u16,
    pub body: String,
    pub search: String,
    pub category: String,
    pub status: String,
    pub dialog: &'static str,
    pub input: String,
    pub offline: bool,
    pub quit: bool,
    client: reqwest::Client,
    tx: Sender<Msg>,
    queue: VecDeque<i64>,
    active: HashSet<i64>,
}
impl App {
    pub fn new(db: Db, cfg: Config, offline: bool, tx: Sender<Msg>) -> Result<Self> {
        let mut a = Self {
            cfg,
            db,
            feeds: vec![],
            rows: vec![],
            view: 0,
            pos: 0,
            viewport: Default::default(),
            focus: LIST,
            scroll: 0,
            max_scroll: 0,
            body: String::new(),
            search: String::new(),
            category: String::new(),
            status: String::new(),
            dialog: "",
            input: String::new(),
            offline,
            quit: false,
            client: net::client()?,
            tx,
            queue: VecDeque::new(),
            active: HashSet::new(),
        };
        a.reload(false)?;
        Ok(a)
    }
    pub fn selected_feed(&self) -> Option<&Feed> {
        self.feeds.get(self.view.checked_sub(VIEWS.len())?)
    }
    pub fn current(&self) -> Option<&Row> {
        self.rows.get(self.pos)
    }
    pub fn label(&self) -> &str {
        self.selected_feed()
            .map(|f| f.name.as_str())
            .unwrap_or_else(|| VIEWS[self.view])
    }
    fn preview(&mut self) -> Result<()> {
        self.scroll = 0;
        self.body = match self.current() {
            Some(row) => {
                self.db
                    .0
                    .query_row("SELECT body FROM items WHERE id=?", [row.id], |r| r.get(0))?
            }
            None => String::new(),
        };
        Ok(())
    }
    fn reload(&mut self, keep: bool) -> Result<()> {
        let old = self.current().map(|r| r.id);
        self.feeds = self.db.feeds()?;
        if self.view >= VIEWS.len() + self.feeds.len() {
            self.view = 0;
        }
        self.rows = self.db.rows(
            self.view,
            self.selected_feed().map_or(0, |f| f.id),
            &self.search,
            &self.category,
        )?;
        self.viewport.clear();
        if keep {
            if let Some(index) = self.rows.iter().position(|r| Some(r.id) == old) {
                self.pos = index
            }
            self.pos = self.pos.min(self.rows.len().saturating_sub(1));
        } else {
            self.pos = 0
        }
        let offset = self.scroll;
        self.preview()?;
        if keep && old == self.current().map(|r| r.id) {
            self.scroll = offset
        }
        Ok(())
    }
    pub fn busy(&self) -> bool {
        !self.active.is_empty()
    }
    pub fn pending(&self) -> usize {
        self.queue.len() + self.active.len()
    }
    pub fn refresh(&mut self, all: bool, initial: bool) {
        if self.offline {
            self.status = "Offline · restart without --offline".into();
            return;
        }
        let target = self
            .selected_feed()
            .map(|f| f.id)
            .or_else(|| self.current().map(|r| r.feed));
        let now = chrono::Utc::now().timestamp();
        self.status.clear();
        for f in &self.feeds {
            if !all && target.is_some() && Some(f.id) != target {
                continue;
            }
            if f.retry > now {
                self.status = format!("{} · retry in {}s", f.error, f.retry - now);
                continue;
            }
            if initial
                && f.last != 0
                && (self.cfg.refresh_minutes == 0
                    || now - f.last < (self.cfg.refresh_minutes * 60) as i64)
            {
                continue;
            }
            if !self.active.contains(&f.id) && !self.queue.contains(&f.id) {
                self.queue.push_back(f.id)
            }
        }
        self.pump();
    }
    fn pump(&mut self) {
        while self.active.len() < 3 {
            let Some(id) = self.queue.pop_front() else {
                break;
            };
            let Some(feed) = self.feeds.iter().find(|f| f.id == id).cloned() else {
                continue;
            };
            self.active.insert(id);
            let tx = self.tx.clone();
            let client = self.client.clone();
            tokio::spawn(async move {
                let _ = tx.send(Msg::Done(id, net::fetch(&client, &feed).await));
            });
        }
    }
    pub fn finished(
        &mut self,
        id: i64,
        update: std::result::Result<net::Update, net::Failure>,
    ) -> Result<bool> {
        self.active.remove(&id);
        self.pump();
        let Some(f) = self.feeds.iter().find(|f| f.id == id) else {
            return Ok(true);
        };
        match update {
            Ok(u) => {
                self.db.store(id, u.data, &u.etag, &u.modified, &self.cfg)?;
                if self.status.is_empty() {
                    self.status = "Synced".into()
                }
            }
            Err(net::Failure(error, delay)) => {
                self.db.0.execute(
                    "UPDATE feeds SET error=?,retry=unixepoch()+?,failures=failures+1 WHERE id=?",
                    params![error, delay, id],
                )?;
                self.status = format!("{error} · {} · retry in {delay}s", f.name);
            }
        }
        self.reload(true)?;
        Ok(true)
    }
    fn submit(&mut self) -> Result<()> {
        let value = self.input.trim().to_owned();
        match self.dialog {
            "Add URL" => {
                if self.db.add(&value, "")? == 0 {
                    return Err("Already subscribed".into());
                }
                self.view = VIEWS.len() + self.feeds.len();
                self.focus = LIST;
                self.search.clear();
                self.category.clear();
                self.reload(false)?;
                self.refresh(false, false);
            }
            "Rename" => {
                if value.is_empty() {
                    return Err("Name required".into());
                }
                if let Some(f) = self.selected_feed() {
                    self.db.0.execute(
                        "UPDATE feeds SET name=?,custom=1 WHERE id=?",
                        params![value, f.id],
                    )?;
                }
                self.reload(true)?;
            }
            "Remove" => {
                if let Some(f) = self.selected_feed() {
                    self.db.0.execute("DELETE FROM feeds WHERE id=?", [f.id])?;
                }
                self.view = 0;
                self.reload(false)?;
            }
            "Search" => {
                self.search = value;
                self.focus = LIST;
                self.reload(false)?
            }
            "Category" => {
                self.category = value;
                self.focus = LIST;
                self.reload(false)?
            }
            _ => {}
        }
        self.dialog = "";
        Ok(())
    }
    fn open(&mut self) -> Result<()> {
        let url = crate::parse::web(&self.current().ok_or("No article")?.a.url)
            .map_err(|_| "No source URL")?;
        let mut child = Command::new(&self.cfg.browser[0])
            .args(&self.cfg.browser[1..])
            .arg(url.as_str())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        std::thread::spawn(move || {
            let _ = child.wait();
        });
        self.status = "Opened in browser".into();
        Ok(())
    }
    pub fn key(&mut self, k: KeyEvent) -> Result<bool> {
        if k.modifiers.contains(KeyModifiers::CONTROL) && k.code == K::Char('c') {
            self.quit = true;
            return Ok(false);
        }
        if !self.dialog.is_empty() {
            self.status.clear();
            match k.code {
                K::Esc => self.dialog = "",
                K::Enter => self.submit()?,
                _ if matches!(self.dialog, "Remove" | "Help") => return Ok(false),
                K::Char(c) if !c.is_control() && self.input.len() < 4096 => self.input.push(c),
                K::Backspace => {
                    if self.input.pop().is_none() {
                        return Ok(false);
                    }
                }
                _ => return Ok(false),
            }
            return Ok(true);
        }
        let action = match k.code {
            K::Char(c) => self
                .cfg
                .keys
                .iter()
                .find(|(_, v)| **v == c)
                .map_or("", |(s, _)| s.as_str()),
            K::Down => "down",
            K::Up => "up",
            K::Left => "left",
            K::Right => "right",
            K::Tab => "tab",
            K::Enter => "enter",
            K::Esc => "esc",
            _ => "",
        };
        let old = (self.focus, self.view, self.pos, self.scroll);
        match action {
            "up" | "down" => {
                let delta = if action == "up" { -1 } else { 1 };
                match self.focus {
                    SIDE => {
                        self.view = self
                            .view
                            .saturating_add_signed(delta)
                            .min(VIEWS.len() + self.feeds.len() - 1);
                        if self.view != old.1 {
                            self.reload(false)?;
                            self.status.clear()
                        }
                    }
                    LIST => {
                        self.pos = self
                            .pos
                            .saturating_add_signed(delta)
                            .min(self.rows.len().saturating_sub(1));
                        if self.pos != old.2 {
                            self.preview()?
                        }
                    }
                    _ => {
                        self.scroll = self
                            .scroll
                            .saturating_add_signed(delta as i16)
                            .min(self.max_scroll)
                    }
                }
            }
            "left" => self.focus = self.focus.saturating_sub(1),
            "right" | "enter" => self.focus = (self.focus + 1).min(DETAIL),
            "tab" => self.focus = (self.focus + 1) % 3,
            "esc" if self.focus != LIST => self.focus = LIST,
            "esc" if !self.category.is_empty() || !self.search.is_empty() => {
                self.category.clear();
                self.search.clear();
                self.reload(false)?;
                return Ok(true);
            }
            "quit" => self.quit = true,
            "bookmark" | "read" => {
                let Some(r) = self.current() else {
                    return Ok(false);
                };
                let sql = if action == "read" {
                    "UPDATE items SET read=NOT read WHERE id=?"
                } else {
                    "UPDATE items SET saved=NOT saved WHERE id=?"
                };
                self.db.0.execute(sql, [r.id])?;
                self.reload(true)?;
                return Ok(true);
            }
            "open" => {
                self.open()?;
                return Ok(true);
            }
            "refresh" | "all" => {
                let before = (self.status.clone(), self.pending());
                self.refresh(action == "all", false);
                return Ok(before.0 != self.status || before.1 != self.pending());
            }
            "search" | "filter" | "add" | "edit" | "delete" | "help" => {
                self.status.clear();
                (self.dialog, self.input) = match action {
                    "search" => ("Search", self.search.clone()),
                    "filter" => ("Category", self.category.clone()),
                    "add" => ("Add URL", String::new()),
                    "help" => ("Help", String::new()),
                    _ => {
                        let feed = self.selected_feed().ok_or("Select a subscription first")?;
                        (
                            if action == "edit" { "Rename" } else { "Remove" },
                            feed.name.clone(),
                        )
                    }
                };
                return Ok(true);
            }
            _ => return Ok(false),
        }
        Ok(old != (self.focus, self.view, self.pos, self.scroll))
    }
}
