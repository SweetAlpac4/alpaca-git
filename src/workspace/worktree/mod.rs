//! Local workspace. Exactly one Git request can be active.
mod git;
mod ui;
use super::{
    Config, Event, EventStream, K, KeyEventKind, KeyModifiers, Result, Stream, local::Store,
    poll_fn,
};
use git::{Plan, Reply, State, args};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};
use tokio::task::JoinHandle;

enum Page {
    Home,
    Palette,
    Branches(Vec<String>),
    Stashes(Vec<(String, String)>),
    View(String, String),
    Input(&'static str),
    Confirm,
}
enum Change {
    Loaded(State, String),
    Page(Page),
    Prepare(Plan),
    Composer(Plan),
}
const ACTIONS: &[(char, &str)] = &[
    ('c', "Commit staged changes"),
    ('s', "Stage files"),
    ('u', "Unstage files"),
    (' ', "Select file"),
    ('d', "Diff selection"),
    ('H', "History"),
    ('F', "Files"),
    ('p', "Push"),
    ('P', "Pull · fast-forward"),
    ('f', "Fetch"),
    ('b', "Branches"),
    ('n', "New branch"),
    ('z', "Stashes"),
    ('Z', "Save stash including untracked"),
    ('a', "Apply stash"),
    ('x', "Drop stash"),
    ('L', "Advanced · LazyGit"),
    ('v', "Neovim"),
    ('r', "Refresh"),
    ('q', "Return"),
];
struct Desk<'a> {
    dir: PathBuf,
    cfg: &'a Config,
    offline: bool,
    state: State,
    page: Page,
    history: bool,
    file: usize,
    commit: usize,
    first_file: usize,
    first_commit: usize,
    picked: BTreeSet<usize>,
    pos: usize,
    input: String,
    plan: Option<Plan>,
    note: String,
    job: Option<JoinHandle<Reply<Change>>>,
    quit: bool,
}
impl Desk<'_> {
    fn request(&mut self, msg: &str, f: impl Future<Output = Reply<Change>> + Send + 'static) {
        self.note = msg.into();
        self.job = Some(tokio::spawn(f));
    }
    fn refresh(&mut self) {
        let p = self.dir.clone();
        self.request("Reading repository…", async move {
            Ok(Change::Loaded(git::load(&p).await?, String::new()))
        });
    }
    fn show(&mut self, page: Page) {
        self.pos = 0;
        self.input.clear();
        self.note.clear();
        self.page = page;
    }
    fn update(&mut self, change: Reply<Change>) {
        match change {
            Ok(Change::Loaded(s, note)) => {
                if s.files.is_empty() {
                    self.history = true
                } else if self.state.files.is_empty() || s.commits.is_empty() {
                    self.history = false
                }
                self.state = s;
                self.picked.clear();
                self.file = self.file.min(self.state.files.len().saturating_sub(1));
                self.commit = self.commit.min(self.state.commits.len().saturating_sub(1));
                self.show(Page::Home);
                self.note = note;
            }
            Ok(Change::Page(page)) => self.show(page),
            Ok(Change::Prepare(plan)) => {
                self.plan = Some(plan);
                self.show(Page::Confirm)
            }
            Ok(Change::Composer(plan)) => {
                self.plan = Some(plan);
                self.show(Page::Input("Commit"))
            }
            Err(msg) => {
                self.note = msg;
            }
        }
    }
    fn execute(&mut self, plan: Plan) {
        let p = self.dir.clone();
        self.show(Page::Home);
        self.request(&format!("{}…", plan.label), async move {
            let note = match plan.execute(&p).await {
                Ok(()) => format!("{} complete", plan.label),
                Err(e) => e,
            };
            Ok(Change::Loaded(git::load(&p).await?, note))
        })
    }
    fn palette(&self) -> Vec<(char, &'static str)> {
        ACTIONS
            .iter()
            .copied()
            .filter(|(_, name)| {
                name.to_ascii_lowercase()
                    .contains(&self.input.to_ascii_lowercase())
            })
            .collect()
    }
    fn stage(&mut self, stage: bool) -> Reply<()> {
        let indices = if self.picked.is_empty() {
            BTreeSet::from([self.file])
        } else {
            self.picked.clone()
        };
        let mut names = BTreeSet::new();
        for i in indices {
            let f = self.state.files.get(i).ok_or("No changes")?;
            if f.group == 3 {
                return Err("Resolve conflicts with L".into());
            }
            if (f.group != 0) == stage {
                names.extend(f.paths().cloned());
            }
        }
        if names.is_empty() {
            return Err(if stage {
                "Choose unstaged or untracked files"
            } else {
                "Choose staged files"
            }
            .into());
        }
        let mut argv = if stage {
            args(&["add", "--"])
        } else if self.state.head.is_empty() {
            args(&["rm", "--cached", "--"])
        } else {
            args(&["restore", "--staged", "--"])
        };
        let preview = names
            .iter()
            .map(|s| s.to_string_lossy())
            .collect::<Vec<_>>()
            .join("\n");
        argv.extend(names);
        let plan = Plan::new(if stage { "Stage" } else { "Unstage" }, preview, argv);
        if stage {
            self.execute(plan)
        } else {
            self.update(Ok(Change::Prepare(plan)))
        }
        Ok(())
    }
    fn diff(&mut self) -> Reply<()> {
        let p = self.dir.clone();
        let (title, argv) = if let Page::Stashes(rows) = &self.page {
            let (id, _) = rows.get(self.pos).ok_or("No stashes")?;
            (
                "Stash changes".into(),
                args(&[
                    "stash",
                    "show",
                    "--include-untracked",
                    "--no-ext-diff",
                    "--no-textconv",
                    "-p",
                    id,
                ]),
            )
        } else if self.history {
            let c = self.state.commits.get(self.commit).ok_or("No commits")?;
            (
                format!("Commit · {}", &c.oid[..8]),
                args(&[
                    "show",
                    "--no-ext-diff",
                    "--no-textconv",
                    "--format=fuller",
                    &c.oid,
                    "--",
                ]),
            )
        } else {
            let f = self.state.files.get(self.file).ok_or("No file")?;
            let mut argv = args(&["diff", "--no-ext-diff", "--no-textconv"]);
            if f.group == 0 {
                argv.push("--cached".into())
            }
            if f.group == 2 {
                argv.extend(args(&["--no-index", "--", "/dev/null"]))
            } else {
                argv.push("--".into())
            }
            argv.extend(f.paths().cloned());
            (f.label(), argv)
        };
        self.request("Opening diff…", async move {
            Ok(Change::Page(Page::View(
                title,
                git::patch(&p, &argv).await?,
            )))
        });
        Ok(())
    }
    fn submit(&mut self, kind: &str) -> Reply<()> {
        let value = self.input.trim();
        if value.is_empty() {
            return Err("Enter a message or name".into());
        }
        let plan = match kind {
            "Commit" => {
                let mut plan = self.plan.take().ok_or("Reopen composer")?;
                plan.argv.push(value.into());
                plan.preview = format!("{value}\n\n{}", plan.preview);
                plan
            }
            "New branch" => {
                if value.starts_with('-') || value.contains([' ', '\n']) {
                    return Err("Invalid branch name".into());
                }
                Plan::new(
                    "Create and switch branch",
                    value,
                    args(&["switch", "-c", value]),
                )
            }
            _ => Plan::new(
                "Save stash",
                format!("{value}\nSave tracked and untracked changes and clean the worktree."),
                args(&["stash", "push", "--include-untracked", "-m", value]),
            ),
        };
        self.update(Ok(Change::Prepare(plan)));
        Ok(())
    }
    fn key(&mut self, key: K, ctrl: bool) -> Reply<Option<char>> {
        let p = self.dir.clone();
        if key == K::Esc {
            if matches!(self.page, Page::Home) {
                if self.picked.is_empty() {
                    self.quit = true
                } else {
                    self.picked.clear()
                }
            } else {
                self.plan = None;
                self.show(Page::Home)
            }
            return Ok(None);
        }
        if let Page::Input(k) = self.page {
            match key {
                K::Enter => self.submit(k)?,
                K::Backspace => {
                    self.input.pop();
                }
                K::Char('n') if ctrl && k == "Commit" => self.input.push('\n'),
                K::Char(c) if !ctrl && self.input.len() < 16000 => self.input.push(c),
                K::Down | K::PageDown => self.pos += 1,
                K::Up | K::PageUp => self.pos = self.pos.saturating_sub(1),
                _ => {}
            }
            return Ok(None);
        }
        if matches!(self.page, Page::Confirm) {
            match key {
                K::Char('y') => {
                    if let Some(plan) = self.plan.take() {
                        self.execute(plan)
                    }
                }
                K::Char('n') => {
                    self.plan = None;
                    self.show(Page::Home)
                }
                K::Down | K::Char('j') => self.pos += 1,
                K::Up | K::Char('k') => self.pos = self.pos.saturating_sub(1),
                _ => {}
            }
            return Ok(None);
        }
        if matches!(self.page, Page::Palette) {
            match key {
                K::Down => self.pos = (self.pos + 1).min(self.palette().len().saturating_sub(1)),
                K::Up => self.pos = self.pos.saturating_sub(1),
                K::Enter => {
                    let (c, _) = *self.palette().get(self.pos).ok_or("No matching action")?;
                    self.show(Page::Home);
                    return self.key(K::Char(c), false);
                }
                K::Backspace => {
                    self.input.pop();
                    self.pos = 0
                }
                K::Char(c) if self.input.len() < 80 => {
                    self.input.push(c);
                    self.pos = 0
                }
                _ => {}
            }
            return Ok(None);
        }
        if key == K::Char('q') {
            if matches!(self.page, Page::Home) {
                self.quit = true
            } else {
                self.show(Page::Home)
            }
            return Ok(None);
        }
        if key == K::Char('L') || key == K::Char('v') {
            return Ok(Some(if key == K::Char('L') { 'L' } else { 'v' }));
        }
        if matches!(key, K::Char(':' | '?')) {
            self.show(Page::Palette);
            return Ok(None);
        }
        if matches!(
            key,
            K::Down | K::Up | K::Char('j' | 'k') | K::PageDown | K::PageUp
        ) {
            let delta = match key {
                K::Down | K::Char('j') => 1,
                K::PageDown => 8,
                K::PageUp => -8,
                _ => -1,
            };
            let (pos, len) = match &self.page {
                Page::Home if self.history => (&mut self.commit, self.state.commits.len()),
                Page::Home => (&mut self.file, self.state.files.len()),
                Page::Branches(r) => (&mut self.pos, r.len()),
                Page::Stashes(r) => (&mut self.pos, r.len()),
                _ => (&mut self.pos, 65536),
            };
            *pos = pos.saturating_add_signed(delta).min(len.saturating_sub(1));
            return Ok(None);
        }
        if matches!(self.page, Page::View(..)) {
            return Ok(None);
        }
        if let Page::Branches(rows) = &self.page
            && key == K::Enter
        {
            let branch = rows.get(self.pos).ok_or("Create a branch with n")?;
            let plan = Plan::new(
                "Switch branch",
                format!(
                    "{} → {branch}\nGit will keep compatible local changes.",
                    self.state.branch
                ),
                args(&["switch", "--no-guess", "--", branch]),
            );
            self.update(Ok(Change::Prepare(plan)));
            return Ok(None);
        }
        if matches!(key, K::Char('a' | 'x')) {
            if let Page::Stashes(rows) = &self.page {
                let (oid, title) = rows.get(self.pos).ok_or("No stashes")?;
                let index = format!("stash@{{{}}}", self.pos);
                let drop = key == K::Char('x');
                let preview = format!(
                    "{index} · {title}\n{}",
                    if drop {
                        "Permanently drop this stash"
                    } else {
                        "Apply to this worktree and keep the stash"
                    }
                );
                let plan = Plan::new(
                    if drop { "Drop stash" } else { "Apply stash" },
                    preview,
                    args(&["stash", if drop { "drop" } else { "apply" }, &index]),
                );
                self.plan = Some(Plan {
                    guard: Some((
                        args(&["rev-parse", &index]),
                        format!("{oid}\n").into_bytes(),
                    )),
                    ..plan
                });
                self.show(Page::Confirm)
            } else {
                self.key(K::Char('z'), false)?;
            }
            return Ok(None);
        }
        match key {
            K::Tab | K::Char('h' | 'l' | 'F' | 'H') | K::Left | K::Right => {
                self.show(Page::Home);
                self.history = !self.state.commits.is_empty()
                    && (self.state.files.is_empty()
                        || match key {
                            K::Tab => !self.history,
                            K::Right | K::Char('l' | 'H') => true,
                            _ => false,
                        });
            }
            K::Enter | K::Char('d') => self.diff()?,
            K::Char(' ') if !self.history && !self.state.files.is_empty() => {
                if !self.picked.insert(self.file) {
                    self.picked.remove(&self.file);
                }
            }
            K::Char('s' | 'u') => {
                if self.history && self.picked.is_empty() {
                    return Err("Select files first · F".into());
                }
                self.stage(key == K::Char('s'))?
            }
            K::Char('r') => self.refresh(),
            K::Char('c') => self.request("Preparing commit…", async move {
                Ok(Change::Composer(git::commit(&p).await?))
            }),
            K::Char('p' | 'P' | 'f') => {
                if self.offline {
                    return Err("Offline · remote actions disabled".into());
                }
                let label = match key {
                    K::Char('p') => "Push",
                    K::Char('P') => "Pull",
                    _ => "Fetch",
                };
                self.request("Checking remote…", async move {
                    Ok(Change::Prepare(git::remote(&p, label).await?))
                })
            }
            K::Char('b') => self.request("Reading branches…", async move {
                let branches = git::text(
                    &p,
                    &[
                        "for-each-ref",
                        "--sort=-committerdate",
                        "--format=%(refname:strip=2)",
                        "refs/heads/",
                    ],
                )
                .await?;
                Ok(Change::Page(Page::Branches(
                    branches.lines().map(String::from).collect(),
                )))
            }),
            K::Char('n') => self.show(Page::Input("New branch")),
            K::Char('Z') => self.show(Page::Input("Save stash")),
            K::Char('z') => self.request("Reading stashes…", async move {
                let rows = git::text(&p, &["stash", "list", "--format=%H %gs"]).await?;
                Ok(Change::Page(Page::Stashes(
                    rows.lines()
                        .filter_map(|l| l.split_once(' ').map(|(a, b)| (a.into(), b.into())))
                        .collect(),
                )))
            }),
            _ => {}
        }
        Ok(None)
    }
}
pub async fn open(store: &Store, path: &Path, cfg: &Config, offline: bool) -> Result<()> {
    store.mark("recent", &path.to_string_lossy())?;
    let mut desk = Desk {
        dir: path.into(),
        cfg,
        offline,
        state: State::default(),
        page: Page::Home,
        history: false,
        file: 0,
        commit: 0,
        first_file: 0,
        first_commit: 0,
        picked: BTreeSet::new(),
        pos: 0,
        input: String::new(),
        plan: None,
        note: String::new(),
        job: None,
        quit: false,
    };
    desk.refresh();
    let result = run(&mut desk, store).await;
    ratatui::restore();
    result
}
async fn run(d: &mut Desk<'_>, store: &Store) -> Result<()> {
    let mut terminal = ratatui::try_init()?;
    let mut events = EventStream::new();
    while !d.quit {
        terminal.draw(|f| ui::draw(f, d))?;
        let event = tokio::select! {
            done=async{d.job.as_mut().unwrap().await},if d.job.is_some()=>{
                d.job=None; d.update(done.map_err(|e|e.to_string())?);continue;
            },
            ev=poll_fn(|cx|std::pin::Pin::new(&mut events).poll_next(cx))=>ev.transpose()?
        };
        let Some(ev) = event else { break };
        let Event::Key(key) = ev else { continue };
        if key.kind == KeyEventKind::Release {
            continue;
        }
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        if d.job.is_some() {
            if (ctrl && key.code == K::Char('c')) || key.code == K::Char('q') {
                d.note = "Finishing Git operation before closing…".into();
                terminal.draw(|f| ui::draw(f, d))?;
                if let Some(job) = d.job.take() {
                    let _ = job.await;
                }
                break;
            }
            continue;
        }
        if ctrl && key.code == K::Char('c') {
            break;
        }
        d.note.clear();
        match d.key(key.code, ctrl) {
            Ok(Some(launch)) => {
                drop(events);
                ratatui::restore();
                let result = if launch == 'L' {
                    store.lazy(&d.dir, d.offline)
                } else {
                    std::process::Command::new("nvim")
                        .current_dir(&d.dir)
                        .arg(".")
                        .status()
                        .map(|_| ())
                        .map_err(Into::into)
                };
                terminal = ratatui::try_init()?;
                events = EventStream::new();
                if let Err(e) = result {
                    d.note = e.to_string()
                } else {
                    d.refresh()
                }
            }
            Err(e) => d.note = e,
            _ => {}
        }
    }
    Ok(())
}
