use crate::app::*;
use chrono::{DateTime, Local};
use ratatui::{
    Frame,
    layout::{Constraint::*, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Padding, Paragraph, Wrap},
};

pub(crate) fn put(f: &mut Frame, r: Rect, y: u16, line: Line) {
    if y < r.height {
        f.render_widget(line, Rect::new(r.x, r.y + y, r.width, 1))
    }
}
pub(crate) fn date(t: i64) -> DateTime<Local> {
    DateTime::from_timestamp(t, 0)
        .unwrap_or_default()
        .with_timezone(&Local)
}
pub(crate) fn ago(t: i64) -> String {
    let s = (Local::now().timestamp() - t).max(0);
    match s {
        0..60 => "now".into(),
        60..3600 => format!("{}m", s / 60),
        3600..86400 => format!("{}h", s / 3600),
        _ => format!("{}d", s / 86400),
    }
}
// One quiet separator per column. The background remains the terminal's own.
fn panel(f: &mut Frame, a: &App, r: Rect, n: u8, label: &str) -> Rect {
    let c = |key| a.cfg.color(key);
    let border = Block::new()
        .borders(if r.x > f.area().x {
            Borders::LEFT
        } else {
            Borders::NONE
        })
        .border_style(c("divider"))
        .padding(Padding::horizontal(if r.width >= 42 { 2 } else { 1 }));
    let inner = border.inner(r);
    f.render_widget(border, r);
    let [heading, body] =
        Layout::vertical([Length(if r.height >= 11 { 2 } else { 1 }), Fill(1)]).areas(inner);
    let focus = a.focus == n;
    put(
        f,
        heading,
        0,
        Line::from(vec![
            Span::styled(if focus { "› " } else { "  " }, c("pink")),
            Span::styled(label, c(if focus { "pink" } else { "lavender" })).bold(),
        ]),
    );
    body
}

fn sidebar(f: &mut Frame, a: &App, r: Rect) {
    let c = |k| a.cfg.color(k);
    let area = panel(f, a, r, SIDE, "Library");
    let mut lines = Vec::new();
    let spaced = area.height >= 18;
    let mut selected = 0;
    for (i, label) in VIEWS.iter().enumerate() {
        if i == a.view {
            selected = lines.len()
        }
        lines.push(Line::from(*label));
        if spaced {
            lines.push(Line::default())
        }
    }
    lines.push(Line::default());
    let feeds_heading = lines.len();
    lines.push(Line::styled(format!("  Feeds  ·  {}", a.feeds.len()), c("lavender")).bold());
    if spaced {
        lines.push(Line::default())
    }
    for (i, feed) in a.feeds.iter().enumerate() {
        if i + VIEWS.len() == a.view {
            selected = lines.len()
        }
        lines.push(Line::from(vec![
            Span::styled(if feed.error.is_empty() { "" } else { "! " }, c("pink")),
            feed.name.as_str().into(),
        ]));
    }
    for (i, line) in lines.iter_mut().enumerate() {
        if line.spans.is_empty() || i == feeds_heading {
            continue;
        }
        let active = i == selected;
        line.spans
            .insert(0, Span::styled(if active { "• " } else { "  " }, c("pink")));
        if active {
            line.style = Style::default().fg(c("pink")).bold()
        }
    }
    let skip = (selected + 1).saturating_sub(area.height as usize);
    f.render_widget(
        Paragraph::new(lines.into_iter().skip(skip).collect::<Vec<_>>()),
        area,
    );
}
pub(crate) fn badge<'a>(a: &App, k: &str) -> Span<'a> {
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
    Span::styled(format!("{icon} {k}"), a.cfg.color(color))
}
fn timeline(f: &mut Frame, a: &mut App, r: Rect) {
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
    let area = panel(f, a, r, LIST, &title);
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
    crate::cards::render(f, a, area);
}
fn preview(f: &mut Frame, a: &mut App, r: Rect) {
    let c = |k| a.cfg.color(k);
    let area = panel(f, a, r, DETAIL, "Preview");
    let Some(row) = a.rows.get(a.pos) else {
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
        Line::styled(v.title.clone(), c("text")).bold(),
        Line::default(),
    ];
    let source = if v.repo.is_empty() {
        &row.name
    } else {
        &v.repo
    };
    lines.push(Line::styled(source.as_str(), c("muted")));
    let mut author = String::new();
    if !v.author.is_empty() && v.author != source.trim_start_matches('@') {
        author = format!("{}  ·  ", v.author);
    }
    lines.push(Line::styled(
        format!("{author}{}", date(v.time).format("%d %b %Y  %H:%M")),
        c("muted"),
    ));
    if !v.category.is_empty() {
        lines.push(Line::styled(&v.category, c("lavender")))
    }
    lines.push(Line::default());
    if a.body.is_empty() {
        lines.push(Line::styled("No further text in feed", c("muted")))
    } else if matches!(v.kind.as_str(), "Push" | "Commit") {
        let details = a
            .body
            .lines()
            .filter(|s| *s != v.title)
            .collect::<Vec<_>>()
            .join("  ");
        lines.push(Line::styled(details, c("muted")));
    } else {
        lines.extend(a.body.lines().map(Line::from))
    }
    if !v.url.is_empty() {
        lines.push(Line::default());
        lines.push(Line::styled(
            format!("{}  Open original", a.cfg.keys["open"]),
            c("cyan"),
        ));
        lines.push(Line::styled(v.url.as_str(), c("muted")));
    }
    let p = Paragraph::new(lines).wrap(Wrap { trim: true });
    a.max_scroll = p
        .line_count(area.width)
        .saturating_sub(area.height as usize)
        .min(u16::MAX as usize) as u16;
    a.scroll = a.scroll.min(a.max_scroll);
    f.render_widget(p.scroll((a.scroll, 0)), area);
}
fn bindings(a: &App, full: bool) -> Vec<(String, &'static str)> {
    let key = |name: &str| a.cfg.keys[name];
    let mut entries = vec![(
        format!("{}/{}", key("down"), key("up")),
        if a.focus == DETAIL && !full {
            "scroll"
        } else {
            "move"
        },
    )];
    if full {
        entries.extend([
            (format!("{}/{}", key("left"), key("right")), "panel"),
            ("Tab".into(), "cycle"),
            ("Enter".into(), "detail"),
            ("Esc".into(), "back"),
        ]);
    } else {
        entries.push(match a.focus {
            SIDE => ("Enter".into(), "select"),
            DETAIL => ("Esc".into(), "back"),
            _ => ("Enter".into(), "read"),
        });
    }
    let actions: &[&str] = if full {
        &[
            "refresh", "all", "search", "filter", "bookmark", "read", "open", "add", "edit",
            "delete", "help", "quit",
        ]
    } else {
        match a.focus {
            SIDE => &["add", "edit", "delete", "all"],
            DETAIL => &["open", "bookmark", "read"],
            _ => &["search", "filter", "bookmark", "read", "refresh"],
        }
    };
    for &name in actions {
        let label = match name {
            "all" => "sync all",
            "read" => "toggle read",
            "edit" => "rename",
            name => name,
        };
        entries.push((key(name).to_string(), label));
    }
    entries
}
fn footer(f: &mut Frame, a: &App, area: Rect) {
    let c = |k| a.cfg.color(k);
    let mut left = Line::default();
    let right = if a.dialog.is_empty() {
        Line::from(vec![
            Span::styled(a.cfg.keys["help"].to_string(), c("lavender")),
            Span::styled(" help   ", c("muted")),
            Span::styled(a.cfg.keys["quit"].to_string(), c("lavender")),
            Span::styled(" quit  ", c("muted")),
        ])
    } else {
        Line::styled("Esc back  ", c("muted"))
    };
    let items = if a.dialog.is_empty() {
        bindings(a, false)
    } else {
        vec![("Enter".into(), "confirm")]
    };
    for (key, action) in items {
        let gap = if left.spans.is_empty() { "  " } else { "   " };
        let k = Span::styled(format!("{gap}{key} "), c("lavender"));
        if left.width() + k.width() + action.len() + right.width() + 2 > area.width as usize {
            break;
        }
        left.spans.extend([k, Span::styled(action, c("muted"))]);
    }
    put(f, area, area.height - 1, left);
    put(f, area, area.height - 1, right.right_aligned());
}
fn dialog(f: &mut Frame, a: &App) {
    let c = |k| a.cfg.color(k);
    let r = f.area();
    let w = r.width.min(68);
    let h = r.height.min(if a.dialog == "Help" { 14 } else { 7 });
    let box_area = Rect::new((r.width - w) / 2, (r.height - h) / 2, w, h);
    f.render_widget(Clear, box_area);
    let b = Block::bordered()
        .border_type(BorderType::Rounded)
        .bg(c("card"))
        .border_style(c("accent"))
        .title(Span::styled(format!(" {} ", a.dialog), c("pink")).bold())
        .padding(Padding::horizontal(2));
    let capacity = usize::from(w.saturating_sub(5)) / 2;
    let tail = a
        .input
        .chars()
        .skip(a.input.chars().count().saturating_sub(capacity * 2))
        .collect::<String>();
    let text = match a.dialog {
        "Help" => format!(
            "{}\n\nChoose a feed in Library to rename or remove it.\nFilter by category or activity type. Esc clears filters.\n\nEsc  Close",
            bindings(a, true)
                .into_iter()
                .map(|(key, name)| format!("{key} {name}"))
                .collect::<Vec<_>>()
                .join("   ")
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
    let tall = r.height >= 19;
    let [head, main, foot] = Layout::vertical([
        Length(if tall { 3 } else { 1 }),
        Fill(1),
        Length(if tall { 2 } else { 1 }),
    ])
    .areas(r);
    let art = a.cfg.mascot && tall && r.width >= 44;
    if art {
        let fur = c("cat");
        put(f, head, 0, Line::styled("  ◢◣▄◢◣", fur));
        put(
            f,
            head,
            1,
            Line::from(vec![
                Span::styled(" ≡", fur),
                Span::styled(" •ω‹ ", Style::default().bg(fur).fg(c("ink")).bold()),
                Span::styled("≡", fur),
            ]),
        );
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
    let inset = if art { 10 } else { 2 };
    let banner = Rect {
        x: head.x + inset,
        width: head.width - inset,
        ..head
    };
    let title = Line::from(vec![
        Span::styled("Alpaca ", c("text")).bold(),
        Span::styled("Feed", c("pink")).bold(),
    ]);
    put(f, banner, u16::from(tall), title);
    let status_area = Rect {
        x: banner.x + 12,
        width: banner.width.saturating_sub(14),
        ..banner
    };
    put(
        f,
        status_area,
        u16::from(tall),
        Line::styled(status, c(if a.busy() { "cyan" } else { "muted" })).right_aligned(),
    );
    footer(f, a, foot);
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
