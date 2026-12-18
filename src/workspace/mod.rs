mod api;
mod garden;
mod local;
mod markdown;
mod projects;
mod read;
mod ui;
mod worktree;
mod write;
use crate::{Result, config::Config};
use crossterm::event::{Event, EventStream, KeyCode as K, KeyEventKind, KeyModifiers};
use futures_core::Stream;
use std::{env, future::poll_fn, path::PathBuf, process::Command, time::Duration};
use tokio::sync::mpsc;

const MODULES: [(&str, &str); 8] = [
    ("hub", "Hub"),
    ("feed", "Feed"),
    ("local", "Local Git"),
    ("repos", "Repositories"),
    ("issues", "Issues"),
    ("prs", "Pull requests"),
    ("actions", "Actions"),
    ("inbox", "Inbox"),
];
#[derive(Default, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct Target {
    kind: String,
    repo: String,
    id: u64,
    path: String,
    #[serde(default)]
    reference: String,
}
impl Target {
    fn new(k: &str) -> Self {
        Self {
            kind: k.into(),
            ..Self::default()
        }
    }
    fn repo(mut self, r: &str) -> Self {
        self.repo = r.into();
        self
    }
    fn path(mut self, p: impl Into<String>) -> Self {
        self.path = p.into();
        self
    }
    fn id(mut self, n: u64) -> Self {
        self.id = n;
        self
    }
}
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
struct Item {
    title: String,
    meta: String,
    body: String,
    next: Target,
    #[serde(default)]
    project: Option<projects::Project>,
    #[serde(default)]
    garden: Option<garden::Garden>,
}
impl Item {
    fn new(
        title: impl Into<String>,
        meta: impl Into<String>,
        body: impl Into<String>,
        next: Target,
    ) -> Self {
        Self {
            title: title.into(),
            meta: meta.into(),
            body: body.into(),
            next,
            project: None,
            garden: None,
        }
    }
}
enum Message {
    Styled(
        (u64, usize),
        Vec<(usize, Vec<ratatui::text::Line<'static>>)>,
    ),
    Picture(u64, api::Reply<Vec<u8>>),
    Sent(api::Reply<bool>),
    Identity(api::Reply<String>),
    Loaded(u64, Target, api::Reply<Vec<Item>>),
}
struct App {
    cfg: Config,
    store: local::Store,
    api: api::Api,
    offline: bool,
    checking: bool,
    tx: mpsc::UnboundedSender<Message>,
    generation: u64,
    reader: markdown::Reader,
    offset: usize,
    full: bool,
    warning: String,
    job: Option<tokio::task::JoinHandle<()>>,
    page: Target,
    history: Vec<(Target, usize)>,
    cards: Vec<Item>,
    pos: usize,
    first: usize,
    side: usize,
    focus: u8,
    scroll: u16,
    max_scroll: u16,
    status: String,
    dialog: String,
    input: String,
    query: String,
    pending: Option<write::Plan>,
    sending: bool,
    watch: Option<tokio::time::Instant>,
    period: u64,
    confirm_scroll: u16,
    quit: bool,
}
impl App {
    fn selected(&self) -> Option<&Item> {
        self.cards.get(self.pos)
    }
    fn module(&self, i: usize) -> Target {
        let k = MODULES[i].0;
        if matches!(k, "issues" | "prs" | "actions") {
            Target::new(k).repo(&self.store.settings.repository)
        } else {
            Target::new(k)
        }
    }
    fn enter(&mut self, page: Target) {
        self.watch = None;
        self.offset = 0;
        self.full = false;
        if self.page != page {
            if self.history.len() >= 64 {
                self.history.remove(0);
            }
            self.history.push((self.page.clone(), self.pos));
            self.page = page;
        }
        self.focus = 1;
        self.pos = 0;
        self.first = 0;
        self.scroll = 0;
        self.query.clear();
        self.refresh();
    }
    fn home(&self) -> Vec<Item> {
        let mut items = vec![
            Item::new(
                "My open issues and pull requests",
                "Review",
                "Load my work, recent runs, notifications and activity.",
                Target::new("overview").repo(&self.store.settings.repository),
            ),
            Item::new(
                "Tracked issues",
                "Following",
                "t track or untrack any owner/repo#number",
                Target::new("tracked"),
            ),
            Item::new(
                "Recent activity",
                "GitHub",
                "Load public events",
                Target::new("activity"),
            ),
        ];
        if !self.store.settings.repository.is_empty() {
            let r = &self.store.settings.repository;
            items.push(Item::new(
                r,
                "Current repository",
                "Browse issues, pull requests and automation.",
                Target::new("repo").repo(r),
            ));
        }
        for r in self
            .store
            .marked("favorite")
            .unwrap_or_default()
            .iter()
            .take(3)
        {
            items.push(Item::new(
                r,
                "★  Favorite",
                "Open repository",
                Target::new("repo").repo(r),
            ))
        }
        for p in self
            .store
            .marked("recent")
            .unwrap_or_default()
            .iter()
            .take(3)
        {
            items.push(Item::new(
                PathBuf::from(p)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy(),
                "Recent worktree",
                p,
                Target::new("git").path(p),
            ))
        }
        for i in [1, 2, 3, 4, 5, 6, 7] {
            items.push(Item::new(
                MODULES[i].1,
                "Workspace",
                [
                    "",
                    "Activity cards and subscriptions",
                    "Stage, commit and manage branches",
                    "Browse your projects",
                    "Read issues",
                    "Review changes",
                    "Inspect workflows",
                    "Read notifications",
                ][i],
                self.module(i),
            ))
        }
        items
    }
    fn viewer(&self) -> &str {
        if self.api.account.is_empty() {
            &self.api.public
        } else {
            &self.api.account
        }
    }
    fn page_key(&self) -> String {
        if self.page.kind == "hub" && self.page.id != 0 {
            format!("hub/{}", self.page.id)
        } else {
            self.page.kind.clone()
        }
    }
    fn refresh(&mut self) {
        self.generation += 1;
        let generation = self.generation;
        if let Some(job) = self.job.take() {
            job.abort()
        }
        self.status.clear();
        self.cards = match self.page.kind.as_str() {
            "hub" => self.home(),
            "tracked" => self
                .store
                .marked("track")
                .unwrap_or_default()
                .iter()
                .filter_map(|name| {
                    read::tracked(name)
                        .map(|dest| Item::new(name, "Tracked", "Enter to fetch live details", dest))
                })
                .collect(),
            "favorites" => self
                .store
                .marked("favorite")
                .unwrap_or_default()
                .iter()
                .map(|name| {
                    Item::new(
                        name,
                        "Favorite",
                        "Enter to open",
                        Target::new("repo").repo(name),
                    )
                })
                .collect(),
            "local" | "recent" => {
                let mut items = self.store.local_cards();
                if self.page.kind == "recent" {
                    let recent = self.store.marked("recent").unwrap_or_default();
                    items.retain(|i| recent.contains(&i.next.path));
                    items.sort_by_key(|i| recent.iter().position(|p| p == &i.next.path));
                }
                items
            }
            _ => vec![],
        };
        if self.page.kind == "favorites" {
            for page in ["repos", "stars"] {
                if let Some(rows) = self.store.cached(self.viewer(), page) {
                    for item in &mut self.cards {
                        if let Some(row) = rows.iter().find(|x| x.title == item.title) {
                            *item = row.clone();
                        }
                    }
                }
            }
        }
        if matches!(self.page.kind.as_str(), "local" | "recent" | "favorites") {
            let tx = self.tx.clone();
            let target = self.page.clone();
            let mut cards = self.cards.clone();
            let paths = if target.kind == "favorites" {
                self.store.paths()
            } else {
                vec![]
            };
            self.job = Some(tokio::spawn(async move {
                if target.kind == "favorites" {
                    cards = projects::annotate(paths, cards).await
                } else {
                    for item in &mut cards {
                        let path = PathBuf::from(&item.next.path);
                        item.meta =
                            tokio::task::spawn_blocking(move || projects::local_summary(&path))
                                .await
                                .unwrap_or_default();
                    }
                }
                let _ = tx.send(Message::Loaded(generation, target, Ok(cards)));
            }));
            return;
        }
        if self.page.kind == "tracked" {
            return;
        }
        let cached = (self.offline || !self.api.account.is_empty() || self.page.kind == "hub")
            .then(|| self.store.cached(self.viewer(), &self.page_key()))
            .flatten();
        let has_cache = cached.is_some();
        if let Some(mut cards) = cached {
            cards.append(&mut self.cards);
            self.cards = cards;
            self.filter();
        }
        if self.offline {
            self.status = if has_cache {
                "Offline · cached"
            } else {
                "Offline"
            }
            .into();
            return;
        }
        if self.checking {
            self.status = "Checking account…".into();
            return;
        }
        let tx = self.tx.clone();
        let t = self.page.clone();
        let api = self.api.clone();
        self.status = "Loading…".into();
        let paths = if projects::catalog(&t.kind) || t.kind == "repo" {
            self.store.paths()
        } else {
            vec![]
        };
        self.job = Some(tokio::spawn(async move {
            let result = match api.load(&t).await {
                Ok(items) if !paths.is_empty() => Ok(projects::annotate(paths, items).await),
                result => result,
            };
            let _ = tx.send(Message::Loaded(generation, t, result));
        }));
    }
    fn message(&mut self, m: Message) {
        match m {
            Message::Styled(key, patches) => self.reader.apply(key, patches),
            Message::Sent(outcome) => {
                self.sending = false;
                match outcome {
                    Ok(true) => {
                        self.history.clear();
                        self.api.account.clear();
                        self.side = 0;
                        self.page = Target::new("hub");
                        self.pos = 0;
                        self.checking = true;
                        self.refresh();
                        let tx = self.tx.clone();
                        tokio::spawn(async move {
                            let _ = tx.send(Message::Identity(api::identity().await));
                        });
                    }
                    Ok(false) => {
                        self.status = "Done · r refresh".into();
                    }
                    Err(e) => self.status = e,
                }
            }
            Message::Identity(id) => {
                self.checking = false;
                self.warning = id.as_ref().err().cloned().unwrap_or_default();
                self.api.account = id.unwrap_or_default();
                self.refresh()
            }
            Message::Loaded(g, t, result) if self.page == t && g == self.generation => {
                self.job = None;
                match result {
                    Ok(mut list) => {
                        self.status = if matches!(t.kind.as_str(), "local" | "recent" | "favorites")
                        {
                            String::new()
                        } else if self.warning.is_empty() {
                            "Connected".into()
                        } else {
                            format!("Connected · public · {}", self.warning)
                        };
                        if !self.api.account.is_empty()
                            && self
                                .store
                                .save_page(self.viewer(), &self.page_key(), &list)
                                .is_err()
                        {
                            self.status = "Connected · cache unavailable".into()
                        }
                        if self.watch.is_some() {
                            if list.iter().any(|i| {
                                i.meta.contains("in_progress")
                                    || i.meta.contains("queued")
                                    || i.meta.contains("waiting")
                            }) {
                                self.status = format!("Watching · {}s · w stop", self.period);
                            } else {
                                self.watch = None;
                                self.status = "Monitor stopped · no active job".into()
                            }
                        }
                        if t.kind == "hub" {
                            list.extend(self.home())
                        }
                        self.cards = list;
                    }
                    Err(e) => self.status = e,
                }
                self.filter();
            }
            _ => {}
        }
    }
    fn filter(&mut self) {
        let q = self.query.to_lowercase();
        if !q.is_empty() {
            self.cards.retain(|i| {
                format!("{} {} {} {}", i.title, i.meta, i.body, i.next.repo)
                    .to_lowercase()
                    .contains(&q)
            })
        }
        self.pos = self.pos.min(self.cards.len().saturating_sub(1));
        self.first = self.first.min(self.pos)
    }
    fn back(&mut self) {
        self.watch = None;
        if self.focus != 1 {
            self.focus = 1
        } else if !self.query.is_empty() {
            self.query.clear();
            self.refresh()
        } else if let Some((page, pos)) = self.history.pop() {
            self.page = page;
            if let Some(i) = MODULES.iter().position(|(k, _)| *k == self.page.kind) {
                self.side = i;
            }
            self.pos = pos;
            self.first = 0;
            self.scroll = 0;
            self.refresh()
        } else {
            self.focus = 0
        }
    }
    fn dialog(&mut self, title: &str) {
        self.dialog = title.into();
        self.input.clear()
    }
    fn submit(&mut self) -> Result<Option<Target>> {
        let v = self.input.trim().to_string();
        match self.dialog.as_str() {
            "Year · 0 rolling" => {
                let year = v.parse::<u64>().map_err(|_| "Enter a year or 0")?;
                if year != 0
                    && !self
                        .garden()
                        .is_some_and(|g| g.years.iter().any(|y| *y as u64 == year))
                {
                    return Err("Choose a listed year".into());
                }
                self.dialog.clear();
                return Ok(Some(Target::new("hub").id(year)));
            }
            "Switch gh account" => {
                self.dialog.clear();
                return Ok(Some(Target::new("proposal").path("Switch account")));
            }
            "Track owner/repo#number" => {
                let target = read::tracked(&v).ok_or("Expected owner/repo#number")?;
                self.store.mark("track", &read::issue_key(&target))?;
                self.dialog.clear();
                return Ok(Some(Target::new("tracked")));
            }
            "GitHub search" => {
                let target = if matches!(self.page.kind.as_str(), "prs" | "issues") {
                    self.page.clone()
                } else {
                    Target::new("find")
                };
                self.dialog.clear();
                return Ok(Some(target.path(v)));
            }
            "Open owner/repo" => {
                if !local::repo_name(&v) {
                    return Err("Expected owner/repo".into());
                }
                self.dialog.clear();
                return Ok(Some(Target::new("repo").repo(&v)));
            }
            "Search" => {
                self.query = v;
                self.pos = 0;
                self.refresh();
                self.filter()
            }
            "Commands" => {
                let i = MODULES
                    .iter()
                    .position(|(k, n)| k.starts_with(&v) || n.to_lowercase().starts_with(&v))
                    .ok_or("Unknown module")?;
                self.dialog.clear();
                return Ok(Some(self.module(i)));
            }
            _ => {}
        }
        self.dialog.clear();
        Ok(None)
    }
    fn repository(&self) -> String {
        if let Some(item) = self.selected()
            && !item.next.repo.is_empty()
        {
            item.next.repo.clone()
        } else {
            self.page.repo.clone()
        }
    }
    fn key(&mut self, k: K) -> Result<Option<Target>> {
        if self.sending {
            return Ok(None);
        }
        if self.pending.is_some() {
            match k {
                K::Esc | K::Char('n') => {
                    self.pending = None;
                    self.status = "Cancelled".into()
                }
                K::Char('j') | K::Down => {
                    self.confirm_scroll = self.confirm_scroll.saturating_add(1)
                }
                K::Char('k') | K::Up => self.confirm_scroll = self.confirm_scroll.saturating_sub(1),
                K::Char('y') => {
                    let Some(plan) = self.pending.take() else {
                        return Ok(None);
                    };
                    self.sending = true;
                    self.status = "Executing confirmed action…".into();
                    let tx = self.tx.clone();
                    tokio::spawn(async move {
                        let _ = tx.send(Message::Sent(plan.send().await));
                    });
                }
                _ => {}
            }
            return Ok(None);
        }
        if self.dialog == "Links" {
            match k {
                K::Esc => self.dialog.clear(),
                K::Char('j') | K::Down => {
                    self.reader.link =
                        (self.reader.link + 1).min(self.reader.doc.links.len().saturating_sub(1))
                }
                K::Char('k') | K::Up => self.reader.link = self.reader.link.saturating_sub(1),
                K::Enter => {
                    if let Some((url, true)) = self.reader.choice() {
                        self.dialog.clear();
                        if self.offline {
                            return Err("Offline".into());
                        }
                        let url = url.clone();
                        let generation = self.generation;
                        let api = self.api.clone();
                        let page = self.page.clone();
                        self.status = "Loading image…".into();
                        let tx = self.tx.clone();
                        self.job = Some(tokio::spawn(async move {
                            let _ = tx.send(Message::Picture(
                                generation,
                                markdown::download(&url, &api, &page).await,
                            ));
                        }));
                    }
                }
                _ => {}
            }
            return Ok(None);
        }
        if !self.dialog.is_empty() {
            match k {
                K::Esc => self.dialog.clear(),
                K::Enter => return self.submit(),
                K::Char(c)
                    if self.dialog != "Help" && !c.is_control() && self.input.len() < 256 =>
                {
                    self.input.push(c)
                }
                K::Backspace => {
                    self.input.pop();
                }
                _ => {}
            }
            return Ok(None);
        }
        if let Some(cmd) = self.garden_key(k) {
            return Ok(cmd);
        }
        let page = self.page.kind.as_str();
        let action = match (page, k) {
            ("issues", K::Char('n')) => "New issue",
            ("prs", K::Char('n')) => "New PR",
            ("issue" | "pr", K::Char('c')) => "Comment",
            ("issue", K::Char('e')) => "Edit issue",
            ("issue", K::Char('X')) => "Close",
            ("issue", K::Char('U')) => "Reopen",
            ("pr", K::Char('V')) => "Review",
            ("pr", K::Char('M')) => "Merge",
            ("pr", K::Char('C')) => "Checkout",
            ("runs", K::Char('d')) => "Dispatch",
            ("run", K::Char('X')) => "Cancel run",
            ("run", K::Char('R')) => "Rerun failed",
            ("artifacts" | "releases", K::Char('D')) => "Download",
            ("inbox", K::Char('m')) => "Mark read",
            ("repo" | "repos" | "find" | "favorites" | "stars", K::Char('c')) => "Clone",
            _ => "",
        };
        if !action.is_empty() {
            if self.job.is_some()
                || (self.cards.is_empty() && matches!(page, "issue" | "pr" | "run"))
            {
                return Err("Wait until the target loads".into());
            }
            self.watch = None;
            return Ok(Some(Target::new("proposal").path(action)));
        }
        match k {
            K::Char('R') if projects::catalog(page) => return Ok(Some(Target::new("recent"))),
            K::Char('B') if projects::detail(page) => {
                let mut dest = Target::new("branches").repo(&self.page.repo);
                dest.reference = self
                    .cards
                    .first()
                    .and_then(|item| item.project.as_ref())
                    .map_or_else(|| self.page.reference.clone(), |p| p.branch.clone());
                return Ok(Some(dest));
            }
            K::Char('i') => {
                if self.reader.doc.links.is_empty() {
                    return Err("No links or images here".into());
                }
                self.reader.link = 0;
                self.dialog("Links")
            }
            K::Char('A') => self.dialog("Switch gh account"),
            K::Char('b') if matches!(page, "readme" | "file" | "files") => {
                return Ok(Some(Target::new("source")));
            }
            K::Char('w') if matches!(page, "run" | "job") && !self.offline => {
                if self.watch.is_some() {
                    self.watch = None;
                    self.status = "Monitor stopped".into()
                } else {
                    self.period = 10;
                    self.watch = Some(tokio::time::Instant::now() + Duration::from_secs(10));
                    self.status = "Watching · w stop".into()
                }
            }
            K::Char('q') => self.quit = true,
            K::Esc => self.back(),
            K::Tab => self.focus = (self.focus + 1) % 3,
            K::Left | K::Char('h') => self.focus = self.focus.saturating_sub(1),
            K::Right | K::Char('l') => self.focus = (self.focus + 1).min(2),
            K::Char('j' | 'k') | K::Down | K::Up => {
                let d = if matches!(k, K::Down | K::Char('j')) {
                    1
                } else {
                    -1
                };
                match self.focus {
                    1 if matches!(page, "readme" | "file" | "about") => {
                        self.scroll = self
                            .scroll
                            .saturating_add_signed(d as i16)
                            .min(self.max_scroll)
                    }
                    0 => self.side = self.side.saturating_add_signed(d).min(7),
                    1 => {
                        self.pos = self
                            .pos
                            .saturating_add_signed(d)
                            .min(self.cards.len().saturating_sub(1));
                        self.scroll = 0
                    }
                    _ => {
                        self.scroll = self
                            .scroll
                            .saturating_add_signed(d as i16)
                            .min(self.max_scroll)
                    }
                }
            }
            K::Char('1'..='8') => {
                if let K::Char(n) = k {
                    return Ok(Some(self.module(n as usize - '1' as usize)));
                }
            }
            K::Char('t') => {
                self.dialog("Track owner/repo#number");
                let item = self
                    .selected()
                    .map(|i| &i.next)
                    .filter(|t| t.kind == "issue")
                    .unwrap_or(&self.page);
                if item.kind == "issue" {
                    self.input = read::issue_key(item)
                }
            }
            K::Char('T') => return Ok(Some(Target::new("tracked"))),
            K::Char('s') => return Ok(Some(Target::new("stars"))),
            K::Char('F') => return Ok(Some(Target::new("favorites"))),
            K::Char('O') => self.dialog("Open owner/repo"),
            K::Char('S') => self.dialog("GitHub search"),
            K::Char('f') => {
                let repo = self.repository();
                if !local::repo_name(&repo) {
                    return Err("Choose a repository".into());
                }
                self.status = if self.store.mark("favorite", &repo)? {
                    "Added favorite"
                } else {
                    "Removed favorite"
                }
                .into()
            }
            K::Char('v' | 'g' | 'L') if !matches!(page, "local" | "recent") => {
                let repo = self.repository();
                let path = self
                    .store
                    .paths()
                    .into_iter()
                    .find(|p| local::origin(p).as_deref() == Some(&repo))
                    .ok_or("No local match in configured roots")?;
                return Ok(Some(
                    Target::new(match k {
                        K::Char('g') => "git",
                        K::Char('L') => "lazy",
                        _ => "vim",
                    })
                    .path(path.to_string_lossy()),
                ));
            }
            K::Char('?') => self.dialog("Help"),
            K::Char(':') => self.dialog("Commands"),
            K::Char('/') => self.dialog("Search"),
            K::Char('r')
                if page == "hub"
                    && self.api.account.is_empty()
                    && !self.checking
                    && !self.offline =>
            {
                self.checking = true;
                self.refresh();
                let tx = self.tx.clone();
                tokio::spawn(async move {
                    let _ = tx.send(Message::Identity(api::identity().await));
                });
            }
            K::Char('r') => self.refresh(),
            K::Enter => {
                if self.focus == 0 {
                    return Ok(Some(self.module(self.side)));
                }
                if let Some(item) = self.selected() {
                    if item.next.kind.is_empty() {
                        self.focus = 2
                    } else {
                        return Ok(Some(item.next.clone()));
                    }
                }
            }
            K::Char('v' | 'L' | 'g') if matches!(page, "local" | "recent") => {
                if let Some(row) = self.selected() {
                    return Ok(Some(
                        Target::new(match k {
                            K::Char('g') => "git",
                            K::Char('L') => "lazy",
                            _ => "vim",
                        })
                        .path(&row.next.path),
                    ));
                }
            }
            _ => {}
        }
        Ok(None)
    }
    fn external(&mut self, t: Target) -> Result<()> {
        match t.kind.as_str() {
            "proposal" => {
                self.confirm_scroll = 0;
                self.pending = Some(write::Plan::build(self, &t.path)?);
            }
            "source" => write::source(self)?,
            "feed" => {
                let mut cmd = Command::new(sibling("alpaca-feed")?);
                if self.offline {
                    cmd.arg("--offline");
                }
                cmd.status()?;
            }
            "lazy" => self.store.lazy(t.path.as_ref(), self.offline)?,
            "vim" => {
                Command::new("nvim").current_dir(t.path).arg(".").status()?;
            }
            _ => {}
        }
        Ok(())
    }
}
fn sibling(name: &str) -> Result<PathBuf> {
    Ok(env::current_exe()?.with_file_name(name))
}
pub fn launch() -> Result<()> {
    let mut args: Vec<_> = env::args().skip(1).collect();
    if args
        .first()
        .is_some_and(|a| matches!(a.as_str(), "-h" | "--help"))
    {
        println!(
            "alpaca-git [hub|feed|local|repos|issues|prs|actions|inbox] [--offline] [--repo OWNER/NAME]\nLocal accepts a worktree path. Press ? for help."
        );
        return Ok(());
    }
    let offline =
        env::var_os("ALPACA_GIT_OFFLINE").is_some() || args.iter().any(|a| a == "--offline");
    args.retain(|a| a != "--offline");
    let repo = if let Some(i) = args.iter().position(|a| a == "--repo") {
        args.remove(i);
        if i >= args.len() {
            return Err("Expected OWNER/NAME".into());
        }
        Some(args.remove(i))
    } else {
        None
    };
    let module = if args.is_empty() {
        "hub".into()
    } else {
        args.remove(0)
    };
    if module == "feed" {
        use std::os::unix::process::CommandExt;
        let mut cmd = Command::new(sibling("alpaca-feed")?);
        if offline {
            cmd.arg("--offline");
        }
        return Err(cmd.args(args).exec().into());
    }
    let side = MODULES
        .iter()
        .position(|(k, _)| *k == module)
        .ok_or("Use alpaca-git --help")?;
    let (cfg, _) = Config::load()?;
    let mut store = local::Store::new()?;
    let repo_direct = repo.is_some();
    if let Some(r) = repo {
        if !local::repo_name(&r) {
            return Err("Expected OWNER/NAME".into());
        }
        store.settings.repository = r
    } else if let Some(r) = local::origin(&store.cwd) {
        store.settings.repository = r
    }
    if module == "local" {
        let p = if args.is_empty() {
            store.cwd.clone()
        } else {
            PathBuf::from(args.remove(0)).canonicalize()?
        };
        if p.join(".git").exists() {
            if !args.is_empty() {
                return Err("Unexpected arguments".into());
            }
            return tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?
                .block_on(worktree::open(&store, &p, &cfg, offline));
        } else if p != store.cwd {
            return Err("Expected a Git worktree".into());
        }
    }
    let initial = if module == "repos" && repo_direct {
        Some(Target::new("repo").repo(&store.settings.repository))
    } else if matches!(module.as_str(), "issues" | "prs") && !args.is_empty() {
        let mut target = read::tracked(&args.remove(0)).ok_or("Expected owner/repo#number")?;
        if module == "prs" {
            target.kind = "pr".into()
        }
        Some(target)
    } else {
        None
    };
    if !args.is_empty() {
        return Err("Unexpected arguments".into());
    }
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async {
        let (tx, rx) = mpsc::unbounded_channel();
        let public = if store.settings.username.is_empty() {
            cfg.github_username.clone()
        } else {
            store.settings.username.clone()
        };
        let api = api::Api {
            client: crate::http::client()?,
            account: String::new(),
            public,
        };
        let mut a = App {
            api,
            cfg,
            store,
            tx,
            offline,
            checking: !offline,
            job: None,
            generation: 0,
            reader: markdown::Reader::default(),
            offset: 0,
            full: false,
            warning: String::new(),
            page: Target::default(),
            history: vec![],
            cards: vec![],
            pos: 0,
            side,
            first: 0,
            focus: 1,
            scroll: 0,
            max_scroll: 0,
            status: String::new(),
            dialog: String::new(),
            input: String::new(),
            query: String::new(),
            pending: None,
            sending: false,
            watch: None,
            period: 10,
            confirm_scroll: 0,
            quit: false,
        };
        a.page = initial.unwrap_or_else(|| a.module(side));
        a.refresh();
        if !offline {
            let tx = a.tx.clone();
            tokio::spawn(async move {
                let _ = tx.send(Message::Identity(api::identity().await));
            });
        }
        let r = run(&mut a, rx).await;
        ratatui::restore();
        r
    })
}
async fn run(a: &mut App, mut rx: mpsc::UnboundedReceiver<Message>) -> Result<()> {
    let mut terminal = ratatui::try_init()?;
    let mut input = EventStream::new();
    while !a.quit {
        a.prepare();
        let frame = terminal.draw(|f| ui::draw(f, a))?;
        markdown::link_overlay(a, frame.area)?;
        let deadline = a.watch.unwrap_or_else(tokio::time::Instant::now);
        let cmd = tokio::select! {
        _=tokio::time::sleep_until(deadline),if a.watch.is_some()&&a.job.is_none()=>{
            a.period=(a.period*2).min(60);
            a.watch=Some(tokio::time::Instant::now()+Duration::from_secs(a.period));a.refresh();continue;
        },
        Some(m)=rx.recv()=>{
            if let Message::Picture(g,result)=m{
                if g==a.generation{
                    a.job=None;
                    match result{
                        Err(e)=>a.status=e,
                        Ok(data)=>{
                            drop(input);ratatui::restore();
                            let result=markdown::show_image(&data);
                            terminal=ratatui::try_init()?;input=EventStream::new();
                            a.status=result.err().map(|e|e.to_string()).unwrap_or_default();
                        }
                    }
                }
            }else{a.message(m)}
            continue
        },
        ev=poll_fn(|cx|std::pin::Pin::new(&mut input).poll_next(cx))=>match ev.transpose()?{
        None=>break,Some(Event::Key(k)) if k.kind!=KeyEventKind::Release=>{
        if k.modifiers.contains(KeyModifiers::CONTROL)&&k.code==K::Char('c'){break}
        match a.key(k.code){Ok(v)=>v,Err(e)=>{a.status=e.to_string();None}}
        },_=>None}
        };
        if let Some(t) = cmd {
            if matches!(
                t.kind.as_str(),
                "git" | "lazy" | "vim" | "feed" | "proposal" | "source"
            ) {
                drop(input);
                ratatui::restore();
                let r = if t.kind == "git" {
                    worktree::open(&a.store, t.path.as_ref(), &a.cfg, a.offline).await
                } else {
                    a.external(t)
                };
                terminal = ratatui::try_init()?;
                input = EventStream::new();
                if let Err(e) = r {
                    a.status = e.to_string()
                }
            } else {
                if let Some(i) = MODULES.iter().position(|(k, _)| *k == t.kind) {
                    a.side = i
                }
                a.enter(t);
            }
        }
    }
    Ok(())
}
