use crate::app::*;
use chrono::{DateTime, Local};
use ratatui::{
    Frame,
    layout::{Constraint::*, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Padding, Paragraph, Wrap},
};

fn panel<'a>(a: &App, n: u8, label: String) -> Block<'a> {
    let c = |k| a.cfg.color(k);
    let active = a.focus == n;
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(if active { c("lavender") } else { c("muted") })
        .title(
            Span::styled(
                format!(" {label} "),
                if active { c("pink") } else { c("cyan") },
            )
            .bold(),
        )
        .padding(Padding::horizontal(1))
}
fn put(f: &mut Frame, r: Rect, y: u16, line: Line) {
    if y < r.height {
        f.render_widget(line, Rect::new(r.x, r.y + y, r.width, 1))
    }
}
fn date(t: i64) -> DateTime<Local> {
    DateTime::from_timestamp(t, 0)
        .unwrap_or_default()
        .with_timezone(&Local)
}
fn ago(t: i64) -> String {
    let s = (Local::now().timestamp() - t).max(0);
    match s {
        0..60 => "now".into(),
        60..3600 => format!("{}m", s / 60),
        3600..86400 => format!("{}h", s / 3600),
        _ => format!("{}d", s / 86400),
    }
}
fn sidebar(f: &mut Frame, a: &App, r: Rect) {
    let c = |k| a.cfg.color(k);
    let b = panel(a, SIDE, "Library".into());
    let area = b.inner(r);
    f.render_widget(b, r);
    let mut lines = Vec::new();
    for (i, (icon, label)) in ["◈", "⑂", "≋", "●", "★"].iter().zip(VIEWS).enumerate() {
        lines.push(Line::from(vec![
            Span::styled(
                format!("{icon}  "),
                c(if i == 3 { "green" } else { "lavender" }),
            ),
            label.into(),
        ]));
    }
    lines.push(Line::default());
    lines.push(Line::styled(
        format!("FEEDS  ·  {}", a.feeds.len()),
        c("muted"),
    ));
    for feed in &a.feeds {
        let bad = !feed.error.is_empty();
        lines.push(Line::from(vec![
            Span::styled(
                if bad { "!  " } else { "·  " },
                c(if bad { "pink" } else { "cyan" }),
            ),
            feed.name.as_str().into(),
        ]));
    }
    let index = if a.view >= VIEWS.len() {
        a.view + 2
    } else {
        a.view
    };
    lines[index] = lines[index].clone().fg(c("pink")).bold().reversed();
    let skip = (index + 1).saturating_sub(area.height as usize);
    f.render_widget(
        Paragraph::new(lines.into_iter().skip(skip).collect::<Vec<_>>()),
        area,
    );
}
fn badge<'a>(a: &App, k: &str) -> Span<'a> {
    let (icon, color) = match k {
        "Push" => ("↑", "cyan"),
        "Commit" => ("◆", "cyan"),
        "Issue opened" => ("◉", "green"),
        "Issue closed" => ("✓", "lavender"),
        "Comment" => ("✎", "cyan"),
        "PR opened" => ("⑂", "green"),
        "PR merged" => ("◆", "lavender"),
        "PR closed" => ("×", "pink"),
        "Star" => ("★", "pink"),
        "Fork" => ("⑂", "cyan"),
        "Release" => ("◇", "green"),
        "New repo" => ("+", "green"),
        "Article" => ("≋", "lavender"),
        _ => ("·", "pink"),
    };
    Span::styled(format!("{icon} {k}"), a.cfg.color(color)).bold()
}
fn timeline(f: &mut Frame, a: &App, r: Rect) {
    let c = |k| a.cfg.color(k);
    let mut title = format!(
        "{}  {}/{}",
        a.label(),
        if a.rows.is_empty() { 0 } else { a.pos + 1 },
        a.rows.len()
    );
    if !a.search.is_empty() {
        title += &format!("  /{}", a.search)
    }
    if !a.category.is_empty() {
        title += &format!("  #{}", a.category)
    }
    let b = panel(a, LIST, title);
    let area = b.inner(r);
    f.render_widget(b, r);
    if a.rows.is_empty() {
        let msg = if a.busy() {
            "Loading feeds…".into()
        } else if !a.category.is_empty() || !a.search.is_empty() {
            "No matches · Esc to clear".into()
        } else {
            format!(
                "Empty feed · {} add  {} sync",
                a.cfg.keys["add"], a.cfg.keys["all"]
            )
        };
        put(
            f,
            area,
            area.height / 2,
            Line::styled(msg, c("muted")).centered(),
        );
        return;
    }
    let height = area.height as usize;
    let size = if height >= 8 { 5 } else { 3 };
    let mut start = a.pos;
    let mut used = size + 1;
    while start > 0 {
        let header = usize::from(
            date(a.rows[start].a.time).date_naive() != date(a.rows[start - 1].a.time).date_naive(),
        );
        if used + size + header > height {
            break;
        }
        used += size + header;
        start -= 1;
    }
    let mut prev = None;
    let mut y = 0;
    for (i, row) in a.rows.iter().enumerate().skip(start) {
        if y + 2 > area.height || (y > 0 && y + 3 > area.height) {
            break;
        }
        let item = &row.a;
        let day = date(item.time).date_naive();
        if prev != Some(day) && height >= 4 {
            let label = if day == Local::now().date_naive() {
                "Today".into()
            } else {
                day.format("%a, %d %b %Y").to_string()
            };
            put(
                f,
                area,
                y,
                Line::styled(format!("  ──  {label}"), c("muted")),
            );
            y += 1;
        }
        prev = Some(day);
        let sel = i == a.pos;
        let mut meta = vec![
            Span::styled(if row.read { "  " } else { "● " }, c("green")),
            badge(a, &item.kind),
            Span::styled(format!("  ·  {}  ", ago(item.time)), c("muted")),
        ];
        if row.saved {
            meta.push(Span::styled("★ ", c("pink")))
        }
        meta.push(Span::styled(
            if item.author.is_empty() {
                row.name.clone()
            } else {
                format!("@{}", item.author)
            },
            c("text"),
        ));
        let source = if item.repo.is_empty() {
            &row.name
        } else {
            &item.repo
        };
        let lines = [
            Line::from(meta),
            Line::styled(&item.title, c(if sel { "pink" } else { "text" })).bold(),
            Line::styled(source, c("cyan")),
            Line::styled(
                item.body.replace(&item.title, "").replace('\n', "  "),
                c("muted"),
            ),
        ];
        for line in lines.into_iter().take(size - 1) {
            let mut l = Line::from(Span::styled(if sel { "▌ " } else { "  " }, c("pink")));
            l.spans.extend(line.spans);
            let clipped = l.width() > area.width as usize;
            put(f, area, y, l);
            if clipped && y < area.height {
                f.render_widget(
                    Span::styled("…", c("muted")),
                    Rect::new(area.right() - 1, area.y + y, 1, 1),
                );
            }
            y += 1;
        }
        y += 1;
    }
}
fn preview(f: &mut Frame, a: &mut App, r: Rect) {
    let c = |k| a.cfg.color(k);
    let b = panel(a, DETAIL, "Preview".into());
    let area = b.inner(r);
    f.render_widget(b, r);
    let Some(row) = a.current() else {
        put(f, area, 1, Line::styled("Select an activity", c("muted")));
        return;
    };
    let v = &row.a;
    let mut lines = vec![
        Line::from(vec![
            badge(a, &v.kind),
            Span::styled(if row.saved { "   ★ Saved" } else { "" }, c("pink")),
        ]),
        Line::default(),
        Line::styled(v.title.clone(), c("pink")).bold(),
        Line::default(),
    ];
    for (text, k) in [
        (v.repo.as_str(), "cyan"),
        (&v.author, "lavender"),
        (&row.name, "text"),
        (&v.category, "green"),
    ] {
        if !text.is_empty() && text != format!("@{}", v.author) {
            lines.push(Line::styled(text.to_string(), c(k)))
        }
    }
    lines.push(Line::styled(
        date(v.time).format("%d %b %Y  ·  %H:%M %:z").to_string(),
        c("muted"),
    ));
    lines.push(Line::default());
    if !v.url.is_empty() {
        lines.push(Line::styled(v.url.clone(), c("cyan")).underlined());
        lines.push(Line::default())
    }
    if a.body.is_empty() {
        lines.push(Line::styled("No further text in feed", c("muted")))
    } else {
        lines.extend(a.body.lines().map(Line::from))
    }
    let p = Paragraph::new(lines).wrap(Wrap { trim: true });
    a.max_scroll = p
        .line_count(area.width)
        .saturating_sub(area.height as usize)
        .min(u16::MAX as usize) as u16;
    a.scroll = a.scroll.min(a.max_scroll);
    f.render_widget(p.scroll((a.scroll, 0)), area);
}
fn shortcuts(a: &App, full: bool) -> String {
    let mut list = if full {
        vec![
            "j/k move",
            "h/l panel",
            "Tab cycle",
            "Enter detail",
            "Esc back",
        ]
    } else {
        match a.focus {
            SIDE => vec!["Enter select"],
            DETAIL => vec!["Esc back"],
            _ => vec!["Enter detail", "Tab panel"],
        }
    };
    let keys: &[&str] = if full {
        &[
            "refresh", "all", "search", "filter", "bookmark", "read", "open", "add", "edit",
            "delete", "help", "quit",
        ]
    } else {
        match a.focus {
            SIDE => &["add", "edit", "delete", "all"],
            DETAIL => &["open", "bookmark", "read"],
            _ => &[
                "search", "filter", "bookmark", "read", "refresh", "all", "open", "add",
            ],
        }
    };
    if !full {
        list.insert(0, "? help");
        list.insert(1, "j/k move");
        list.push("q quit")
    }
    let mut text = list
        .join("   ")
        .replace("q quit", &format!("{} quit", a.cfg.keys["quit"]))
        .replace("? help", &format!("{} help", a.cfg.keys["help"]))
        .replace(
            "j/k",
            &format!("{}/{}", a.cfg.keys["down"], a.cfg.keys["up"]),
        )
        .replace(
            "h/l",
            &format!("{}/{}", a.cfg.keys["left"], a.cfg.keys["right"]),
        );
    for k in keys {
        let label = match *k {
            "all" => "sync all",
            "read" => "toggle read",
            "edit" => "rename",
            k => k,
        };
        text += &format!("   {} {label}", a.cfg.keys[*k]);
    }
    text
}
fn dialog(f: &mut Frame, a: &App) {
    let c = |k| a.cfg.color(k);
    let r = f.area();
    let w = r.width.min(68);
    let h = r.height.min(if a.dialog == "Help" { 14 } else { 7 });
    let box_area = Rect::new((r.width - w) / 2, (r.height - h) / 2, w, h);
    f.render_widget(Clear, box_area);
    let b = panel(a, a.focus, a.dialog.into());
    let capacity = usize::from(w.saturating_sub(5)) / 2;
    let tail = a
        .input
        .chars()
        .skip(a.input.chars().count().saturating_sub(capacity * 2))
        .collect::<String>();
    let text = match a.dialog {
        "Help" => format!(
            "{}\n\nChoose a feed in Library to rename or remove it.\nFilter by category or activity type. Esc clears filters.\n\nEsc  Close",
            shortcuts(a, true)
        ),
        "Remove" => format!(
            "Delete {} and its cached articles and bookmarks?\n\nEnter  Remove    Esc  Cancel",
            a.input
        ),
        _ => format!("{}▏\n\nEnter  Apply    Esc  Cancel", tail),
    };
    f.render_widget(
        Paragraph::new(text)
            .wrap(Wrap { trim: false })
            .block(b)
            .style(c("text")),
        box_area,
    )
}
pub fn render(f: &mut Frame, a: &mut App) {
    let r = f.area();
    let c = |k| a.cfg.color(k);
    f.render_widget(Block::default().style(Style::default().fg(c("text"))), r);
    if r.width < 25 || r.height < 8 {
        f.render_widget("Enlarge terminal", r);
        return;
    }
    let tall = r.height >= 16;
    let [head, main, foot] =
        Layout::vertical([Length(if tall { 3 } else { 1 }), Fill(1), Length(1)]).areas(r);
    let art = a.cfg.mascot && tall && r.width >= 60;
    if art {
        for (i, s) in ["  ▟▙ ▟▙", "  █•ᴗ•█", "  ▀█▄█▀"].iter().enumerate()
        {
            put(f, head, i as u16, Line::styled(*s, c("pink")))
        }
    }
    let status = if a.busy() {
        format!("Syncing  ·  {} left", a.pending())
    } else if !a.status.is_empty() {
        a.status.clone()
    } else if a.offline {
        "Offline · cache".into()
    } else if let Some(feed) = a.selected_feed().filter(|v| !v.error.is_empty()) {
        feed.error.clone()
    } else {
        format!("{} unread", a.rows.iter().filter(|r| !r.read).count())
    };
    put(
        f,
        head,
        head.height / 2,
        Line::from(vec![
            Span::styled(
                if art {
                    "  █•ᴗ•█   Alpaca "
                } else {
                    " Alpaca "
                },
                c("pink"),
            )
            .bold(),
            Span::styled("Feed", c("lavender")).bold(),
            Span::styled(
                format!("    {status}"),
                c(if a.busy() { "cyan" } else { "green" }),
            ),
        ]),
    );
    let hint = if a.dialog.is_empty() {
        shortcuts(a, false)
    } else {
        "Esc back   Enter confirm".into()
    };
    let mut footer = String::new();
    for binding in hint.split("   ") {
        let gap = if footer.is_empty() { " " } else { "  " };
        if Line::from(footer.as_str()).width() + gap.len() + Line::from(binding).width()
            > foot.width as usize
        {
            break;
        }
        footer.push_str(gap);
        footer.push_str(binding);
    }
    put(f, foot, 0, Line::styled(footer, c("lavender")));
    match r.width {
        112.. => {
            let [s, t, p] = Layout::horizontal([Length(23), Fill(1), Percentage(36)]).areas(main);
            sidebar(f, a, s);
            timeline(f, a, t);
            preview(f, a, p)
        }
        _ if a.focus == DETAIL => preview(f, a, main),
        64.. => {
            let [s, t] = Layout::horizontal([Length(22), Fill(1)]).areas(main);
            sidebar(f, a, s);
            timeline(f, a, t)
        }
        _ if a.focus == SIDE => sidebar(f, a, main),
        _ => timeline(f, a, main),
    }
    if !a.dialog.is_empty() {
        dialog(f, a)
    }
}
