mod app;
mod brand;
mod cards;
mod config;
mod db;
mod exchange;
mod http;
mod net;
mod parse;
mod ui;
use crate::{app::App, config::Config, db::Db};
use crossterm::event::{self, Event, KeyEventKind};
use std::{
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
enum Msg {
    Input(std::io::Result<Event>),
    Done(i64, std::result::Result<net::Update, net::Failure>),
}
fn main() {
    if let Err(e) = run() {
        eprintln!("alpaca-feed: {e}");
        std::process::exit(1)
    }
}
fn run() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if matches!(args.first().map(String::as_str), Some("--help" | "-h")) {
        println!(
            "alpaca-feed [--offline | --import-newsboat FILE | --import-opml FILE | --export-opml FILE]\n?  Keyboard help"
        );
        return Ok(());
    }
    let (cfg, path) = Config::load()?;
    let mut db = Db::open(&path, &cfg)?;
    let offline = match args.as_slice() {
        [] => false,
        [a] if a == "--offline" => true,
        [a, p]
            if matches!(
                a.as_str(),
                "--import-opml" | "--import-newsboat" | "--export-opml"
            ) =>
        {
            return exchange::run(&mut db, a, p.as_ref());
        }
        _ => return Err("See alpaca-feed --help".into()),
    };
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    let _guard = runtime.enter();
    let (tx, rx) = mpsc::channel();
    let mut app = App::new(db, cfg, offline, tx.clone())?;
    let mut terminal = ratatui::try_init()?;
    thread::spawn(move || {
        loop {
            let e = event::read();
            let stop = e.is_err();
            if tx.send(Msg::Input(e)).is_err() || stop {
                break;
            }
        }
    });
    let result = event_loop(&mut app, &mut terminal, rx);
    ratatui::restore();
    drop(_guard);
    runtime.shutdown_timeout(Duration::from_millis(100));
    result
}
fn event_loop(
    app: &mut App,
    term: &mut ratatui::DefaultTerminal,
    rx: mpsc::Receiver<Msg>,
) -> Result<()> {
    let interval = Duration::from_secs(app.cfg.refresh_minutes * 60);
    let mut deadline = Instant::now() + interval;
    if !app.offline {
        app.refresh(true, true)
    }
    let mut dirty = true;
    let mut size = term.size()?;
    loop {
        if dirty {
            term.draw(|f| ui::render(f, app))?;
            dirty = false
        }
        let msg = if interval.is_zero() || app.offline {
            rx.recv()?
        } else {
            match rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                Ok(m) => m,
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    deadline = Instant::now() + interval;
                    app.refresh(true, false);
                    dirty = app.busy();
                    continue;
                }
                Err(e) => return Err(e.into()),
            }
        };
        let result = match msg {
            Msg::Done(id, update) => app.finished(id, update),
            Msg::Input(e) => match e? {
                Event::Resize(w, h) => {
                    let changed = (w, h) != (size.width, size.height);
                    size = ratatui::layout::Size::new(w, h);
                    Ok(changed)
                }
                Event::Key(k) if k.kind != KeyEventKind::Release => app.key(k),
                _ => continue,
            },
        };
        match result {
            Ok(changed) => dirty = changed,
            Err(e) => {
                app.status = e.to_string();
                dirty = true;
            }
        }
        if app.quit {
            return Ok(());
        }
    }
}
