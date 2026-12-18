use super::*;

fn heading(f: &mut Frame, r: Rect, a: &App) -> Rect {
    let c = |k| a.cfg.color(k);
    let page = &a.page;
    let tabs = [
        ("repos", "4 All"),
        ("stars", "s Stars"),
        ("favorites", "F Favorites"),
        ("recent", "R Recent"),
        ("local", "3 Local"),
        ("find", "S Search"),
    ];
    let title = if projects::catalog(&page.kind) {
        let mut entries = vec![];
        for (k, label) in tabs {
            let selected = k == page.kind;
            if selected || r.width >= 67 {
                entries.push(
                    Span::styled(
                        format!(" {label} "),
                        c(if selected { "pink" } else { "muted" }),
                    )
                    .bold(),
                )
            }
        }
        entries.push(Span::styled(
            format!("   {} {}", a.cards.len(), a.query),
            c("cyan"),
        ));
        Line::from(entries)
    } else {
        let branch = a
            .cards
            .first()
            .and_then(|item| item.project.as_ref())
            .map_or(page.reference.as_str(), |info| &info.branch);
        Line::from(vec![
            Span::styled(format!(" {}  ", page.repo), c("pink")).bold(),
            Span::styled(format!("◇ {branch}   "), c("cyan")),
            Span::styled(page.path.replace('/', " › "), c("text")),
        ])
    };
    let [top, rest] =
        Layout::vertical([Length(if r.height >= 14 { 2 } else { 1 }), Fill(1)]).areas(r);
    line(f, top, 0, title);
    rest
}
pub(super) fn draw(f: &mut Frame, a: &mut App, r: Rect) {
    let c = |k| a.cfg.color(k);
    let body = heading(f, r, a);
    if a.cards.is_empty() {
        line(
            f,
            body,
            body.height / 2,
            Line::styled(
                if a.job.is_some() || a.checking {
                    "Loading…"
                } else {
                    "No items · O open repository"
                },
                c("muted"),
            )
            .centered(),
        );
        return;
    }
    a.pos = a.pos.min(a.cards.len() - 1);
    if matches!(a.page.kind.as_str(), "readme" | "file" | "about") {
        preview(f, a, body);
        return;
    }
    if a.page.kind == "repo" {
        let mut options = body;
        if let Some(info) = &a.cards[0].project {
            let text = vec![
                Line::from(vec![
                    Span::styled(format!("{}   ", info.visibility), c("lavender")),
                    Span::styled(info.stats(), c("cyan")),
                    Span::styled(format!("   {}", info.local), c("green")),
                ]),
                Line::styled(&a.cards[0].body, c("text")),
                Line::default(),
                Line::styled("Latest commit", c("cat")),
                Line::styled(&info.latest, c("text")).bold(),
                Line::styled(&info.author, c("muted")),
            ];
            let block = Block::default()
                .bg(c("card"))
                .padding(Padding::new(2, 2, 1, 1));
            let para = Paragraph::new(text).wrap(Wrap { trim: true }).block(block);
            let h = (para.line_count(body.width) as u16).min(body.height.saturating_sub(4));
            if h > 2 {
                let [summary, _, nav] =
                    Layout::vertical([Length(h), Length(1), Fill(1)]).areas(body);
                f.render_widget(para, summary);
                options = nav
            }
        }
        if options.width >= 72 && options.height >= 14 && a.cards.len() == 10 {
            let cols = 2;
            let width = options.width / cols;
            for (index, item) in a.cards.iter().enumerate() {
                let x = (index % 2) as u16 * width;
                let y = (index / 2) as u16 * 3;
                let area = Rect::new(options.x + x, options.y + y, width - 2, 2);
                let active = index == a.pos;
                f.render_widget(
                    Block::default().bg(c(if active { "selected" } else { "card" })),
                    area,
                );
                line(
                    f,
                    area,
                    0,
                    Line::styled(
                        format!("{} {}", if active { "›" } else { " " }, item.title),
                        c(if active { "pink" } else { "cyan" }),
                    )
                    .bold(),
                );
                line(
                    f,
                    area,
                    1,
                    Line::styled(format!("  {}", item.meta), c("muted")),
                )
            }
        } else {
            rows(f, a, options)
        }
    } else if matches!(a.page.kind.as_str(), "tree" | "branches" | "tags") {
        rows(f, a, body)
    } else {
        let wrap = Wrap { trim: true };
        let size = |item: &Item| {
            let extra = if item.project.is_some() && !item.body.is_empty() {
                Paragraph::new(item.body.as_str())
                    .wrap(wrap)
                    .line_count(body.width - 4)
                    .min(2)
            } else {
                0
            };
            (4 + extra + usize::from(item.project.as_ref().is_some_and(|i| !i.local.is_empty())))
                .min(body.height as usize) as u16
        };
        let mut start = a.pos;
        let mut used = size(&a.cards[start]);
        while start > a.first && used + size(&a.cards[start - 1]) < body.height {
            start -= 1;
            used += size(&a.cards[start]) + 1
        }
        a.first = start;
        let mut y = 0;
        for (i, item) in a.cards.iter().enumerate().skip(start) {
            let h = size(item);
            if y + h > body.height {
                break;
            }
            let card = Rect::new(body.x, body.y + y, body.width, h);
            let b = if i == a.pos {
                block(a, true)
            } else {
                Block::default()
                    .bg(c("card"))
                    .padding(Padding::new(2, 2, 1, 1))
            };
            let inner = b.inner(card);
            f.render_widget(b, card);
            let (owner, name) = item.title.split_once('/').unwrap_or(("", &item.title));
            let mut title = vec![];
            if !owner.is_empty() {
                title.push(Span::styled(format!("{owner}/"), c("muted")))
            }
            title.push(Span::styled(name, c("text")).bold());
            if let Some(info) = &item.project {
                title.push(Span::styled(
                    format!("    {}", info.visibility),
                    c("lavender"),
                ))
            }
            line(f, inner, 0, Line::from(title));
            let mut base = inner.height.saturating_sub(1);
            if let Some(info) = &item.project
                && !info.local.is_empty()
            {
                line(f, inner, base, Line::styled(&info.local, c("green")));
                base = base.saturating_sub(1)
            }
            if base > 0 {
                line(f, inner, base, Line::styled(&item.meta, c("cyan")))
            }
            if base > 1 {
                f.render_widget(
                    Paragraph::new(item.body.as_str())
                        .fg(c("summary"))
                        .wrap(wrap),
                    Rect::new(inner.x, inner.y + 1, inner.width, base - 1),
                )
            }
            y += h + 1
        }
    }
}
fn rows(f: &mut Frame, a: &App, r: Rect) {
    let c = |k| a.cfg.color(k);
    let step = if r.height as usize >= 2 * a.cards.len() {
        2
    } else {
        1
    };
    let start = (a.pos + 1).saturating_sub(r.height as usize / step);
    for (i, item) in a
        .cards
        .iter()
        .enumerate()
        .skip(start)
        .take(r.height as usize / step)
    {
        let focus = i == a.pos;
        let mut spans = vec![
            Span::styled(if focus { " › " } else { "   " }, c("pink")),
            Span::styled(&item.title, c(if focus { "pink" } else { "text" })).bold(),
        ];
        if r.width as usize > item.title.len() + item.meta.len() + 8 {
            spans.push(Span::styled(format!("    {}", item.meta), c("muted")))
        }
        let mut l = Line::from(spans);
        if focus {
            l = l.bg(c("selected"))
        }
        line(f, r, ((i - start) * step) as u16, l)
    }
}
