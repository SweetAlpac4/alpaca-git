use super::*;
use ratatui::{
    Frame,
    layout::{Constraint::*, Layout, Rect},
    style::{Color, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph, Wrap},
};
fn row(r: Rect, y: u16) -> Rect {
    Rect::new(r.x, r.y + y, r.width, u16::from(y < r.height))
}
fn put<'a>(f: &mut Frame, r: Rect, y: u16, text: impl Into<Line<'a>>) {
    if y < r.height {
        f.render_widget(text.into(), row(r, y))
    }
}
fn caption<'a>(name: &str, count: usize, focus: bool, c: Color) -> Line<'a> {
    Line::styled(
        format!("{} {name}   {count}", if focus { "›" } else { " " }),
        c,
    )
    .bold()
}
fn files(f: &mut Frame, r: Rect, d: &mut Desk) {
    let c = |k| d.cfg.color(k);
    let state = &d.state;
    put(
        f,
        r,
        0,
        caption(
            "Changes",
            state.files.len(),
            !d.history,
            c(if d.history { "muted" } else { "pink" }),
        ),
    );
    let mut start = d.file;
    let mut used = 3;
    while start > d.first_file {
        let delta = if state.files[start - 1].group != state.files[start].group {
            3
        } else {
            1
        };
        if used + delta > r.height {
            break;
        }
        used += delta;
        start -= 1
    }
    d.first_file = start;
    let mut y = 1;
    let mut group = 4;
    for (i, file) in state.files.iter().enumerate().skip(start) {
        let color = c(["green", "cat", "cyan", "pink"][file.group]);
        if group != file.group {
            if group != 4 {
                y += 1
            }
            group = file.group;
            let n = state.files.iter().filter(|f| f.group == group).count();
            let label = ["Staged", "Unstaged", "Untracked", "Conflicts"][group];
            put(
                f,
                r,
                y,
                Line::styled(format!("  {label}  {n}"), color).bold(),
            );
            y += 1;
        }
        if y >= r.height {
            break;
        }
        let cursor = i == d.file && !d.history;
        let mark = if d.picked.contains(&i) {
            "✓"
        } else if cursor {
            "›"
        } else {
            " "
        };
        let mut line = Line::from(vec![
            Span::styled(format!(" {mark} {}  ", file.code), color),
            Span::styled(file.label(), c("text")),
        ]);
        if cursor {
            line = line.bg(c("selected")).bold()
        }
        put(f, r, y, line);
        y += 1;
    }
    if y + 2 < r.height && !d.picked.is_empty() {
        put(
            f,
            r,
            y + 1,
            Line::styled(format!("  {} selected", d.picked.len()), c("pink")),
        )
    }
}
fn history(f: &mut Frame, r: Rect, d: &mut Desk) {
    let c = |k| d.cfg.color(k);
    let commits = &d.state.commits;
    put(
        f,
        r,
        0,
        caption(
            "Recent commits",
            commits.len(),
            d.history,
            c(if d.history { "pink" } else { "lavender" }),
        ),
    );
    let wrap = Wrap { trim: true };
    let height = |i: usize| {
        (3 + Paragraph::new(commits[i].title.as_str())
            .wrap(wrap)
            .line_count(r.width - 4))
        .min((r.height - 1) as usize) as u16
    };
    let mut start = d.commit;
    let mut used = 1 + height(start);
    while start > d.first_commit && used + height(start - 1) < r.height {
        start -= 1;
        used += height(start) + 1
    }
    d.first_commit = start;
    let mut y = 1;
    for (i, item) in commits.iter().enumerate().skip(start) {
        let h = height(i);
        if y + h > r.height {
            break;
        }
        let active = d.history && i == d.commit;
        let area = Rect::new(r.x, r.y + y, r.width, h);
        let b = if active {
            Block::bordered()
                .border_type(BorderType::Rounded)
                .border_style(c("accent"))
                .bg(c("selected"))
        } else {
            Block::default().bg(c("card"))
        };
        f.render_widget(b, area);
        let width = area.width - 4;
        let (symbol, color) = match item.mark {
            "Synced" => ("✓", "green"),
            "Unpushed" => ("↑", "cat"),
            _ => ("◌", "lavender"),
        };
        let mut meta = vec![
            Span::styled(format!("{symbol} {}  ", item.mark), c(color)),
            Span::styled(format!("{}  ", &item.oid[..8]), c("muted")),
        ];
        if width > item.author.len() as u16 + item.when.len() as u16 + 26 {
            meta.push(Span::styled(format!("{}  ", item.author), c("cyan")))
        }
        meta.push(Span::styled(&item.when, c("muted")));
        f.render_widget(
            Line::from(meta),
            Rect::new(area.x + 2, area.y + 1, width, 1),
        );
        f.render_widget(
            Paragraph::new(item.title.as_str())
                .fg(c("text"))
                .bold()
                .wrap(wrap),
            Rect::new(area.x + 2, area.y + 2, width, h.saturating_sub(3)),
        );
        y += h + 1;
    }
}
fn home(f: &mut Frame, r: Rect, d: &mut Desk) {
    let files_exist = !d.state.files.is_empty();
    if files_exist && !d.state.commits.is_empty() && r.width >= 94 {
        let [left, _, right] = Layout::horizontal([Percentage(37), Length(3), Fill(1)]).areas(r);
        files(f, left, d);
        history(f, right, d);
    } else if files_exist && !d.history {
        files(f, r, d)
    } else if !d.state.commits.is_empty() {
        history(f, r, d)
    } else {
        put(
            f,
            r,
            1,
            Line::styled(
                "  Add a file and refresh with r to begin.",
                d.cfg.color("muted"),
            ),
        )
    }
}
fn scroll(f: &mut Frame, r: Rect, lines: Vec<Line>, pos: &mut usize) {
    let p = Paragraph::new(lines).wrap(Wrap { trim: false });
    *pos = (*pos)
        .min(p.line_count(r.width).saturating_sub(r.height as usize))
        .min(u16::MAX as usize);
    f.render_widget(p.scroll((*pos as u16, 0)), r);
}
pub fn draw(f: &mut Frame, d: &mut Desk) {
    let area = f.area();
    if area.width < 30 || area.height < 11 {
        f.render_widget("Enlarge terminal", area);
        return;
    }
    let cfg = d.cfg;
    let c = |k| cfg.color(k);
    let art = cfg.mascot && area.width >= 50 && area.height >= 17;
    let [head, info, quick, body, status, footer] = Layout::vertical([
        Length(if art { 3 } else { 1 }),
        Length(if area.width < 68 { 2 } else { 1 }),
        Length(if area.height >= 17 { 3 } else { 1 }),
        Fill(1),
        Length(1),
        Length(1),
    ])
    .horizontal_margin(1)
    .areas(area);
    let name = d.dir.file_name().unwrap_or_default().to_string_lossy();

    put(
        f,
        head,
        u16::from(art),
        Line::from(vec![
            Span::styled(
                if art {
                    "          Local Git   /   "
                } else {
                    " Local Git   /   "
                },
                c("lavender"),
            ),
            Span::styled(name.as_ref(), c("text")).bold(),
        ]),
    );
    if art {
        crate::brand::cat(f, head, cfg)
    }
    let s = &d.state;
    let branch = if s.branch == "(detached)" {
        format!("detached {}", s.head.chars().take(8).collect::<String>())
    } else {
        s.branch.clone()
    };
    let dirty = !s.files.is_empty();
    let sync = if s.upstream.is_empty() {
        "no upstream".to_string()
    } else {
        format!("↑{} ahead   ↓{} behind", s.ahead, s.behind)
    };
    let mut top = vec![
        Span::styled(format!(" ◇ {branch}    "), c("cyan")).bold(),
        Span::styled(
            if dirty {
                "● Dirty    "
            } else {
                "✓ Clean    "
            },
            c(if dirty { "cat" } else { "green" }),
        ),
    ];
    let rest = Span::styled(format!(" {sync}    {} stash", s.stash), c("muted"));
    if info.height > 1 {
        put(f, info, 1, Line::from(rest))
    } else {
        top.push(rest)
    }
    if !s.branch.is_empty() {
        put(f, info, 0, Line::from(top))
    }
    let mut keys = vec![];
    for (k, label) in [
        ('c', "Commit"),
        ('p', "Push"),
        ('P', "Pull"),
        ('f', "Fetch"),
        ('b', "Branches"),
        ('z', "Stash"),
        ('L', "LazyGit"),
        (':', "Commands"),
    ] {
        keys.push(
            Span::styled(format!(" {k} "), c("pink"))
                .bold()
                .bg(c("selected")),
        );
        keys.push(Span::styled(format!(" {label}  "), c("text")));
    }
    put(f, quick, u16::from(quick.height > 1), Line::from(keys));
    let hint = match &d.page {
        Page::Home if d.history => {
            "j/k move   Enter diff   Tab files   : actions   L advanced   q back"
        }
        Page::Home => {
            "Space select   s stage   u unstage   Enter diff   Tab history   : actions   L advanced   q back"
        }
        Page::Confirm => "y confirm   Esc cancel   j/k scroll",
        Page::Input("Commit") => "Enter review   Ctrl+n newline   ↑↓ preview   Esc cancel",
        Page::Input(_) => "Enter review   Esc cancel",
        Page::View(..) => "j/k scroll   PgUp/PgDn   Esc back",
        Page::Palette => "Type to filter   ↑↓ select   Enter run   Esc back",
        Page::Branches(_) => "n new branch   Enter switch   Esc back",
        Page::Stashes(_) => "Z save   Enter diff   a apply   x drop   Esc back",
    };
    let short = if area.width < 64 && matches!(d.page, Page::Home) {
        if d.history {
            "Enter diff  Tab files  : more"
        } else {
            "Space pick  s/u  Tab  : more"
        }
    } else {
        hint
    };
    put(f, footer, 0, Line::styled(short, c("lavender")));
    put(f, status, 0, Line::styled(&d.note, c("cat")));
    match &d.page {
        Page::Home => home(f, body, d),
        Page::View(title, content) => {
            let [h, b] = Layout::vertical([Length(1), Fill(1)]).areas(body);
            put(f, h, 0, Line::styled(title, c("cyan")).bold());
            scroll(
                f,
                b,
                content
                    .lines()
                    .map(|s| {
                        Line::styled(
                            s,
                            c(if s.starts_with('+') {
                                "green"
                            } else if s.starts_with('-') {
                                "pink"
                            } else if s.starts_with("@@") {
                                "cyan"
                            } else {
                                "text"
                            }),
                        )
                    })
                    .collect(),
                &mut d.pos,
            )
        }
        Page::Confirm | Page::Input(_) => {
            let title = if let Page::Input(k) = d.page {
                k.to_owned()
            } else {
                format!("Confirm · {}", d.plan.as_ref().unwrap().label)
            };
            let [heading, rest] = Layout::vertical([Length(1), Fill(1)]).areas(body);
            put(f, heading, 0, Line::styled(title, c("pink")).bold());
            let preview = if matches!(d.page, Page::Input(_)) {
                let editor = Paragraph::new(format!("{}▏", d.input))
                    .fg(c("text"))
                    .bg(c("selected"))
                    .wrap(Wrap { trim: false });
                let height = (editor.line_count(rest.width) as u16 + 1)
                    .min(rest.height / 2)
                    .max(1);
                let offset = editor
                    .line_count(rest.width)
                    .saturating_sub(height as usize);
                let [field, _, preview] =
                    Layout::vertical([Length(height), Length(1), Fill(1)]).areas(rest);
                f.render_widget(editor.scroll((offset as u16, 0)), field);
                preview
            } else {
                rest
            };
            if let Some(plan) = &d.plan {
                scroll(
                    f,
                    preview,
                    plan.preview
                        .lines()
                        .map(|l| Line::styled(l, c("text")))
                        .collect(),
                    &mut d.pos,
                )
            }
        }
        _ => {
            let (title, rows) = match &d.page {
                Page::Palette => (
                    format!("Commands   /   {}▏", d.input),
                    d.palette()
                        .iter()
                        .map(|(k, v)| format!("{k}   {v}"))
                        .collect::<Vec<_>>(),
                ),
                Page::Branches(rows) => (
                    "Branches".into(),
                    rows.iter()
                        .map(|s| format!("{} {s}", if s == &d.state.branch { "●" } else { " " }))
                        .collect(),
                ),
                Page::Stashes(rows) => (
                    "Stashes".into(),
                    rows.iter()
                        .enumerate()
                        .map(|(i, (_, s))| format!("#{i}   {s}"))
                        .collect(),
                ),
                _ => unreachable!(),
            };
            put(f, body, 0, Line::styled(title, c("lavender")).bold());
            if rows.is_empty() {
                put(f, body, 1, Line::styled("  No entries", c("muted")))
            }
            let start = (d.pos + 2).saturating_sub(body.height as usize);
            for (i, s) in rows
                .iter()
                .enumerate()
                .skip(start)
                .take(body.height as usize - 1)
            {
                let l = if i == d.pos {
                    Line::styled(format!(" › {s}"), c("pink"))
                        .bg(c("selected"))
                        .bold()
                } else {
                    Line::styled(format!("   {s}"), c("text"))
                };
                put(f, body, (i - start + 1) as u16, l)
            }
        }
    }
}
