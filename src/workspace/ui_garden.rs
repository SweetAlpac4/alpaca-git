use super::*;
use chrono::{Datelike, Duration, Local};
use ratatui::style::Color;
// Distinct heights encode activity even when a terminal overrides the foreground.
const LEVELS: [(&str, Color); 5] = [
    ("·", Color::Rgb(145, 140, 170)),
    ("▁", Color::Rgb(99, 170, 170)),
    ("▂", Color::Rgb(114, 198, 168)),
    ("▃", Color::Rgb(160, 224, 163)),
    ("▄", Color::Rgb(220, 247, 173)),
];

fn level(index: u8) -> (&'static str, Color) {
    LEVELS[usize::from(index).min(LEVELS.len() - 1)]
}

fn activity_mark(index: u8) -> Span<'static> {
    let (symbol, color) = level(index);
    Span::styled(symbol, color)
}

fn chart(f: &mut Frame, r: Rect, a: &App, g: &garden::Garden) -> u16 {
    if r.height < 2 {
        return 0;
    }
    let c = |k| a.cfg.color(k);
    let card = c("card");
    let header = c("selected");
    let stripe = match (card, header) {
        (Color::Rgb(r, g, b), Color::Rgb(hr, hg, hb)) => {
            Color::Rgb(r.midpoint(hr), g.midpoint(hg), b.midpoint(hb))
        }
        _ => header,
    };
    let pad = g.first().weekday().num_days_from_sunday() as usize;
    let n = (pad + g.cells.len()).div_ceil(7);
    let selected = g.index(a.offset);
    let week = (selected + pad) / 7;
    let step = if r.width as usize >= n * 2 + 5 { 2 } else { 1 };
    let visible = ((r.width as usize - 5) / step).min(n);
    // Keep one glyph per date, even when only a window of weeks fits.
    let days = usize::from(r.height - 1).min(7);
    let first_day = ((selected + pad) % 7 + 1).saturating_sub(days);
    let bands = if a.full {
        ((r.height as usize + 1) / 9)
            .max(1)
            .min(n.div_ceil(visible))
    } else {
        1
    };
    let start = (week + visible * bands / 2)
        .min(n)
        .saturating_sub(visible * bands);
    for band in 0..bands {
        let first = start + visible * band;
        let columns = visible.min(n - first);
        let data_width = columns * step;
        let table = Rect {
            width: (5 + data_width) as u16,
            ..r
        };
        let mut month = String::from("     ");
        let mut last = 0;
        for j in 0..columns {
            let i = (first + j) * 7;
            let date = g.first() + Duration::days(i as i64 - pad as i64);
            let label_at = (j * step).min(data_width.saturating_sub(3));
            if (date.day() <= 7 || j == 0) && (last == 0 || label_at > last) && data_width >= 3 {
                month.push_str(&" ".repeat(label_at - last));
                month.push_str(&date.format("%b").to_string());
                last = label_at + 3;
            }
        }
        let y = (band * 9) as u16;
        line(f, table, y, Line::styled(month, c("lavender")).bg(header));
        for (day, label) in ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
            .iter()
            .enumerate()
            .skip(first_day)
            .take(days)
        {
            let mut cells = vec![Span::styled(format!("{label}  "), c("muted"))];
            for j in first..first + columns {
                let ix = (j * 7 + day).checked_sub(pad);
                let cell = if let Some(i) = ix
                    && let Some((_, _, intensity)) = g.cells.get(i)
                {
                    if i == selected {
                        Span::styled("◆", c("pink")).bold()
                    } else {
                        activity_mark(*intensity)
                    }
                } else {
                    Span::raw(" ")
                };
                cells.push(cell);
                if step == 2 {
                    cells.push(Span::raw(" "))
                }
            }
            line(
                f,
                table,
                y + 1 + (day - first_day) as u16,
                Line::from(cells).bg(if day % 2 == 1 { stripe } else { card }),
            );
        }
    }
    ((bands - 1) * 9 + 1 + days) as u16
}

pub(super) fn draw(f: &mut Frame, a: &App, r: Rect, g: &garden::Garden) {
    let c = |k| a.cfg.color(k);
    let h = r.height;
    let wide = r.width >= 92;
    let mut context = r;
    if r.width >= 122 && a.focus == 0 {
        let [s, t] = Layout::horizontal([Length(22), Fill(1)]).areas(r);
        side(f, a, s);
        context = t
    } else if a.focus == 0 {
        side(f, a, r);
        return;
    }
    let selected = g.index(a.offset);
    let (date, count, _) = &g.cells[selected];
    let (current, best, today, week, month) = g.stats(Local::now().date_naive());
    let year = if g.year == 0 {
        "Last 12 months".into()
    } else {
        g.year.to_string()
    };
    let card_h = if a.full {
        h
    } else {
        h.min(if wide { 17 } else { 19 })
    };
    let [card, rest] = Layout::vertical([Length(card_h), Fill(1)]).areas(context);
    let block = Block::default()
        .padding(Padding::horizontal(if card.width >= 62 { 2 } else { 1 }))
        .bg(c("card"));
    let inner = block.inner(card);
    f.render_widget(block, card);
    let top = u16::from(card_h >= 15 && !a.full);
    let title = if inner.width < 54 {
        format!("Garden   {}   {year}", g.total)
    } else {
        format!(
            "Contribution Garden    {} contributions   ·   {year}",
            g.total
        )
    };
    line(f, inner, top, Line::styled(title, c("green")).bold());
    if inner.width >= 100 && a.cfg.mascot {
        line(
            f,
            Rect::new(inner.right() - 16, inner.y, 16, inner.height),
            top,
            Line::styled("⚘  =^･ω･^=  ", c("cat")).right_aligned(),
        );
    }
    let start = top + 1 + u16::from(card_h >= 15 && !a.full);
    let available = card_h.saturating_sub(start + 1);
    let chart_h = if a.full { available } else { available.min(8) };
    let area = Rect::new(inner.x, inner.y + start, inner.width, chart_h);
    let bars = area.width >= 90;
    let bw = if bars { 26 } else { 0 };
    let view = Rect {
        width: area.width - bw,
        ..area
    };
    let used = chart(f, view, a, g);
    if bars {
        let b = Rect::new(view.right(), view.y, 26, area.height);
        line(f, b, 0, Line::styled("Last 7 days", c("lavender")).bold());
        let days = &g.cells[g.cells.len().saturating_sub(7)..];
        let max = days.iter().map(|v| v.1).max().unwrap_or(1).max(1);
        for (i, (date, n, l)) in days.iter().enumerate() {
            let Ok(day) = date.parse::<garden::Date>() else {
                continue;
            };
            let bar = "▰".repeat(((*n as u64 * 14).div_ceil(max as u64)) as usize);
            line(
                f,
                b,
                (i + 1) as u16,
                Line::from(vec![
                    Span::styled(format!("{}  ", day.format("%a")), c("muted")),
                    Span::styled(format!("{bar:14}"), level(*l).1),
                    Span::styled(format!("{n:>5}"), c("text")),
                ]),
            )
        }
    }
    let y = start
        + used.max(if bars { chart_h.min(8) } else { 0 })
        + u16::from(card_h >= 16 && !a.full);
    let mut selection =
        vec![Span::styled(format!("◆ {date}   {count} contributions"), c("pink")).bold()];
    if inner.width >= 65 || selection[0].width() + 11 <= usize::from(inner.width) {
        let labeled = inner.width >= 65;
        selection.push(if labeled {
            Span::styled("     0  ", c("muted"))
        } else {
            Span::raw("  ")
        });
        for i in 0..LEVELS.len() {
            if i > 0 {
                selection.push(Span::raw(" "));
            }
            selection.push(activity_mark(i as u8));
        }
        if labeled {
            selection.push(Span::styled("  High", c("muted")));
        }
    }
    line(f, inner, y, Line::from(selection));
    let metrics = if g.year == 0 {
        format!("Today {today}   Week {week}   Month {month}")
    } else {
        format!("Year {}", g.year)
    };
    let streak = if g.year == 0 || g.year == Local::now().year() as u64 {
        format!("Streak {current}d   Longest {best}d")
    } else {
        format!("Longest {best}d")
    };
    let narrow = inner.width < 68;
    line(
        f,
        inner,
        y + 1,
        Line::styled(
            if narrow {
                metrics
            } else {
                format!("{metrics}     {streak}")
            },
            c("text"),
        ),
    );
    if narrow {
        line(f, inner, y + 2, Line::styled(streak, c("green")))
    }
    let splits = garden::summary(g.counts);
    let yy = y + 2 + u16::from(narrow);
    if yy < inner.height {
        f.render_widget(
            Paragraph::new(splits)
                .fg(c("muted"))
                .wrap(Wrap { trim: true }),
            Rect::new(inner.x, inner.y + yy, inner.width, inner.height - yy),
        )
    }
    if rest.height < 2 {
        return;
    }
    let avatar = &a.cards[0];
    line(
        f,
        rest,
        0,
        Line::styled(
            format!(" {}    {}    {}", avatar.title, avatar.meta, avatar.body),
            c("muted"),
        ),
    );
    let columns = if rest.width >= 99 { 2 } else { 1 };
    let rows = (rest.height.saturating_sub(1) / 3).max(1) as usize;
    let start = ((a.pos.saturating_sub(1) / columns + 1).saturating_sub(rows)) * columns + 1;
    for (i, item) in a.cards.iter().enumerate().skip(start).take(rows * columns) {
        let w = rest.width / columns as u16;
        let y = 1 + ((i - start) / columns * 3) as u16;
        let r = Rect::new(
            rest.x + ((i - start) % columns) as u16 * w,
            rest.y + y,
            w - 1,
            2.min(rest.height - y),
        );
        let active = i == a.pos;
        f.render_widget(
            Block::default().bg(c(if active { "selected" } else { "card" })),
            r,
        );
        line(
            f,
            r,
            0,
            Line::styled(
                format!("  {}", item.meta),
                c(if active { "pink" } else { "cyan" }),
            ),
        );
        line(
            f,
            r,
            1,
            Line::styled(
                format!("{} {}", if active { "›" } else { " " }, item.title),
                c("text"),
            )
            .bold(),
        )
    }
}
