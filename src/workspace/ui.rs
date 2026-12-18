use super::*;
#[path = "ui_garden.rs"]
mod garden_ui;
#[path = "ui_projects.rs"]
mod project_ui;
use ratatui::{
    Frame,
    layout::{Constraint::*, Layout, Rect},
    style::Stylize,
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Padding, Paragraph, Wrap},
};

fn block(a: &App, active: bool) -> Block<'static> {
    let c = |k| a.cfg.color(k);
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(c(if active { "accent" } else { "divider" }))
        .bg(c(if active { "selected" } else { "card" }))
        .padding(Padding::horizontal(1))
}
fn line(f: &mut Frame, r: Rect, y: u16, text: Line) {
    if y < r.height {
        f.render_widget(text, Rect::new(r.x, r.y + y, r.width, 1))
    }
}
fn side(f: &mut Frame, a: &App, r: Rect) {
    let c = |k| a.cfg.color(k);
    let step = if r.height >= 17 { 2 } else { 1 };
    line(
        f,
        r,
        0,
        Line::styled(
            "  Workspace",
            c(if a.focus == 0 { "pink" } else { "lavender" }),
        )
        .bold(),
    );
    let skip = (a.side + 1).saturating_sub((r.height as usize - 1) / step);
    for (i, (_, name)) in MODULES.iter().enumerate().skip(skip) {
        let sel = i == a.side;
        line(
            f,
            r,
            1 + ((i - skip) * step) as u16,
            Line::from(vec![
                Span::styled(
                    format!("{} {}  ", if sel { "›" } else { " " }, i + 1),
                    c(if sel { "pink" } else { "muted" }),
                ),
                Span::styled(*name, c(if sel { "pink" } else { "text" })),
            ]),
        );
    }
}
fn timeline(f: &mut Frame, a: &mut App, r: Rect) {
    let c = |k| a.cfg.color(k);
    let [heading, body] = Layout::vertical([Length(1), Fill(1)]).areas(r);
    let name = MODULES
        .iter()
        .find(|(k, _)| *k == a.page.kind)
        .map_or(a.page.kind.as_str(), |x| x.1);
    line(
        f,
        heading,
        0,
        Line::styled(
            format!(
                " {}{}   {}  {}",
                if a.focus == 1 { "› " } else { "" },
                name,
                a.page.repo,
                a.query
            ),
            c(if a.focus == 1 { "pink" } else { "lavender" }),
        )
        .bold(),
    );
    if a.cards.is_empty() {
        line(
            f,
            body,
            body.height / 2,
            Line::styled(
                if a.job.is_some() || a.checking {
                    "Loading…"
                } else {
                    "No items · r refresh"
                },
                c("muted"),
            )
            .centered(),
        );
        return;
    }
    a.pos = a.pos.min(a.cards.len() - 1);
    let wrap = Wrap { trim: true };
    let height = |i: usize| {
        let item = &a.cards[i];
        let n = Paragraph::new(item.title.as_str())
            .wrap(wrap)
            .line_count(body.width - 4);
        (3 + n as u16).min(body.height)
    };
    a.first = a.first.min(a.pos);
    let mut start = a.pos;
    let mut used = height(start);
    while start > a.first && used + height(start - 1) + 1 <= body.height {
        start -= 1;
        used += height(start) + 1
    }
    a.first = start;
    let mut y = 0;
    for (i, item) in a.cards.iter().enumerate().skip(start) {
        let h = height(i);
        if y + h > body.height {
            break;
        }
        let area = Rect::new(body.x, body.y + y, body.width, h);
        let b = block(a, i == a.pos);
        let inner = b.inner(area);
        f.render_widget(b, area);
        let color = if item.meta.contains("failure") || item.meta.contains("cancelled") {
            "pink"
        } else if item.meta.contains("success") || item.meta.contains("open") {
            "green"
        } else {
            "cyan"
        };
        line(f, inner, 0, Line::styled(&item.meta, c(color)));
        if inner.height > 1 {
            f.render_widget(
                Paragraph::new(item.title.as_str())
                    .bold()
                    .fg(c("text"))
                    .wrap(wrap),
                Rect::new(inner.x, inner.y + 1, inner.width, inner.height - 1),
            )
        }
        y += h + 1;
    }
}
fn preview(f: &mut Frame, a: &mut App, r: Rect) {
    let c = |k| a.cfg.color(k);
    let Some(item) = a.cards.get(a.pos) else {
        return;
    };
    let mut lines = vec![
        Line::styled(item.meta.as_str(), c("cyan")),
        Line::default(),
        Line::styled(item.title.as_str(), c("text")).bold(),
        Line::default(),
    ];
    if a.reader.active() {
        lines.extend(a.reader.doc.lines.iter().cloned());
    } else {
        for s in item.body.lines() {
            let k = if s.contains(['░', '▒', '▓', '█']) {
                "green"
            } else if s.starts_with('-') || s.contains("##[error]") {
                "pink"
            } else if s.starts_with('+') {
                "green"
            } else {
                "text"
            };
            lines.push(Line::styled(s, c(k)))
        }
    }
    let text = Paragraph::new(lines).wrap(Wrap { trim: false });
    a.max_scroll = text
        .line_count(r.width)
        .saturating_sub(r.height as usize)
        .min(u16::MAX as usize) as u16;
    a.scroll = a.scroll.min(a.max_scroll);
    f.render_widget(text.scroll((a.scroll, 0)), r);
}
pub fn draw(f: &mut Frame, a: &mut App) {
    let r = f.area();
    if r.width < 28 || r.height < 10 {
        f.render_widget("Enlarge terminal", r);
        return;
    }
    let c = |k| a.cfg.color(k);
    let art = a.cfg.mascot && r.width >= 48 && r.height >= 16;
    let [head, main, status, footer] = Layout::vertical([
        Length(if art { 3 } else { 1 }),
        Fill(1),
        Length(1),
        Length(1),
    ])
    .areas(r);
    if art {
        crate::brand::cat(f, head, &a.cfg)
    }
    let account = if a.offline {
        "Offline".into()
    } else if a.checking {
        "Checking gh".into()
    } else if a.api.account.is_empty() {
        "Public · read only".into()
    } else {
        format!("@{}", a.api.account)
    };
    line(
        f,
        if art {
            Rect {
                x: head.x + 9,
                width: head.width - 9,
                ..head
            }
        } else {
            head
        },
        u16::from(art),
        Line::from(vec![
            Span::styled(" Alpaca ", c("text")).bold(),
            Span::styled("Git", c("pink")).bold(),
            Span::styled(format!("    {account}"), c("green")),
        ]),
    );
    let [inner] = Layout::horizontal([Fill(1)])
        .horizontal_margin(1)
        .areas(main);
    let catalog = projects::catalog(&a.page.kind)
        || matches!(
            a.page.kind.as_str(),
            "repo" | "tree" | "file" | "branches" | "tags" | "about" | "readme"
        );
    match r.width {
        _ if a.garden().is_some() && a.pos > 0 && (inner.height < 24 || a.full) && a.focus == 1 => {
            timeline(f, a, inner)
        }
        _ if a.page.kind == "hub" && a.garden().is_some() && a.focus != 2 => {
            garden_ui::draw(f, a, inner, a.garden().unwrap())
        }
        _ if catalog && a.focus != 2 && (r.width >= 76 || a.focus != 0) => {
            let content = if r.width >= 99 || a.focus == 0 {
                let [s, t] = Layout::horizontal([Length(22), Fill(1)]).areas(inner);
                side(f, a, s);
                t
            } else {
                inner
            };
            project_ui::draw(f, a, content)
        }
        _ if catalog && a.focus == 2 => preview(f, a, inner),
        112.. => {
            let [s, t, _, p] =
                Layout::horizontal([Length(21), Fill(1), Length(3), Percentage(40)]).areas(inner);
            side(f, a, s);
            timeline(f, a, t);
            preview(f, a, p)
        }
        _ if a.focus == 2 => preview(f, a, inner),
        64.. => {
            let [s, t] = Layout::horizontal([Length(20), Fill(1)]).areas(inner);
            side(f, a, s);
            timeline(f, a, t)
        }
        _ if a.focus == 0 => side(f, a, inner),
        _ => timeline(f, a, inner),
    }
    let c = |k| a.cfg.color(k);
    line(
        f,
        status,
        0,
        Line::styled(format!("  {}", a.status), c("muted")),
    );
    let hint = match a.focus {
        0 => "Enter select   j/k move   : commands   ? help   q quit",
        2 => "j/k scroll   i links & images   Esc back   ? help   q quit",
        _ if a.garden().is_some() && a.pos == 0 && r.width < 72 => {
            "←→ week ↑↓ day  w full  Y year  Enter day"
        }
        _ if a.garden().is_some() && a.pos == 0 => {
            "←→ week   ↑↓ day   Y year   w expand   Enter activity   j workspace   r refresh   h menu   ? help"
        }
        _ if a.garden().is_some() => {
            "j/k select   Enter open   k return to garden   h menu   : commands   q quit"
        }
        _ if r.width < 72 && matches!(a.page.kind.as_str(), "tree" | "branches" | "tags") => {
            "Enter open   Esc parent   B branch   / filter"
        }
        _ if r.width < 72 && a.page.kind == "repo" => "Enter open   B branch   g Git   L LazyGit",
        _ if r.width < 72 && projects::catalog(&a.page.kind) => {
            "Enter open   S search   F favorites   R recent"
        }
        _ if a.page.kind == "repo" => {
            "Enter open   B branch   g Alpaca   L LazyGit   v LazyVim   c clone   f favorite   Esc back"
        }
        _ if matches!(a.page.kind.as_str(), "tree" | "branches" | "tags") => {
            "Enter open   Esc parent   B branch   / filter   g Alpaca   L LazyGit   v LazyVim"
        }
        _ if matches!(a.page.kind.as_str(), "readme" | "file" | "about") => {
            "j/k scroll   i links & images   B branch   b bat   Esc back"
        }
        _ if a.page.kind == "inbox" => {
            "Enter thread   m mark read   / filter by repository   r refresh   A account"
        }
        _ if a.page.kind == "issue" => {
            "c comment   e edit   X close   U reopen   t track   l preview"
        }
        _ if a.page.kind == "pr" => "c comment   V review   C checkout   M merge   Enter inspect",
        _ if a.page.kind == "run" => {
            "w monitor   X cancel   R rerun failed   Enter job or artifacts"
        }
        _ if a.page.kind == "job" => "w monitor steps   l scroll logs   r refresh   Esc back",
        _ if a.page.kind == "runs" => "d dispatch   Enter run   r refresh",
        _ if matches!(a.page.kind.as_str(), "releases" | "artifacts") => {
            "D download   l preview   Esc back"
        }
        _ if matches!(a.page.kind.as_str(), "files" | "file" | "readme") => {
            "b syntax viewer   l preview   Esc back"
        }
        _ if matches!(a.page.kind.as_str(), "local" | "recent") => {
            "Enter Alpaca Mode   L LazyGit   v Neovim   / filter   Esc back   ? help"
        }
        _ if matches!(
            a.page.kind.as_str(),
            "repos" | "stars" | "repo" | "find" | "favorites"
        ) =>
        {
            "Enter browse   S search   O open   f favorite   g Alpaca   L LazyGit   v editor   c clone   / filter"
        }
        _ if matches!(
            a.page.kind.as_str(),
            "issues" | "prs" | "issue" | "pr" | "tracked"
        ) =>
        {
            "Enter open   n create   S search   t track   T tracked   ? help"
        }
        _ => {
            "Enter open   h menu   l preview   / filter   r refresh   : commands   ? help   q quit"
        }
    };
    line(
        f,
        footer,
        0,
        Line::styled(format!("  {hint}"), c("lavender")),
    );
    if let Some(plan) = &a.pending {
        let w = r.width.min(94);
        let h = r.height.min(26);
        let pop = Rect::new((r.width - w) / 2, (r.height - h) / 2, w, h);
        let b = block(a, true)
            .title(" Confirm · j/k scroll ")
            .title_bottom(" y confirm   Esc cancel ");
        let inner = b.inner(pop);
        let p = Paragraph::new(plan.preview.as_str())
            .wrap(Wrap { trim: false })
            .fg(c("text"));
        a.confirm_scroll = a.confirm_scroll.min(
            p.line_count(inner.width)
                .saturating_sub(inner.height as usize)
                .min(u16::MAX as usize) as u16,
        );
        f.render_widget(Clear, pop);
        f.render_widget(b, pop);
        f.render_widget(p.scroll((a.confirm_scroll, 0)), inner);
    }
    if !a.dialog.is_empty() {
        let w = r.width.min(76);
        let h = (r.height - 2).min(if a.dialog == "Help" { 16 } else { 8 });
        let pop = Rect::new((r.width - w) / 2, (r.height - h) / 2, w, h);
        let msg=match a.dialog.as_str(){
 "Links"=>a.reader.choice().map(|(url,image)|format!("Open link    {}/{}    j/k select   Esc back\n{}\n\n{url}",a.reader.link+1,a.reader.doc.links.len(),if *image{"Enter · request image with kitten icat"}else{"Ctrl+click Open link in a compatible terminal"})).unwrap_or_default(),
 "Help"=>"1–8  modules    h/l  panels    j/k  move    Tab  cycle\nEnter  open    Esc  back    q  quit\n/  filter    r  refresh    :  commands\nLocal Git   v editor   Enter Alpaca Mode   L LazyGit\nLazyGit   F2 Hub   F3 repos   F4 issues   F5 PRs   F6 Actions\nO open repo   S GitHub search    f favorite    F favorites\ns stars    t track owner/repo#number    T tracked\nA switch gh account   n create issue or PR   c comment\nV review   M merge   C checkout   w monitor   D download".to_string(),
 "Year · 0 rolling"=>format!("{}▏\n\n{}   ·   0 rolling",a.input,a.status),
 "Commands"=>format!("{}▏\n\nhub   feed   local   repos   issues   prs   actions   inbox",a.input),
 _=>format!("{}▏\n\nEnter apply    Esc back",a.input)};
        f.render_widget(Clear, pop);
        f.render_widget(
            Paragraph::new(msg)
                .fg(c("text"))
                .block(block(a, true).title(format!(" {} ", a.dialog)))
                .wrap(Wrap { trim: false }),
            pop,
        );
    }
}
