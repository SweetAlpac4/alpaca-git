use super::*;
use chrono::{Datelike, Duration, Local};
use ratatui::style::Color;
const GREEN: [Color; 5] = [
    Color::Rgb(61, 68, 82),
    Color::Rgb(68, 106, 99),
    Color::Rgb(80, 146, 121),
    Color::Rgb(119, 191, 149),
    Color::Rgb(189, 237, 184),
];

fn chart(f: &mut Frame, r: Rect, a: &App, g: &garden::Garden) {
    let c = |k| a.cfg.color(k);
    let pad = g.first().weekday().num_days_from_sunday() as usize;
    let n = (pad + g.cells.len()).div_ceil(7);
    let selected = g.index(a.offset);
    let week = (selected + pad) / 7;
    let step = if r.width as usize >= n * 2 + 5 { 2 } else { 1 };
    let visible = ((r.width as usize - 5) / step).min(n);
    // Two days per cell on short split panes when expanding the calendar.
    if a.full && visible < n && (r.height as usize) < n.div_ceil(visible) * 9 - 1 {
        let columns = r.width as usize - 1;
        let bands = n.div_ceil(columns);
        let available = (r.height as usize / 5).max(1);
        let from = (week / columns + 1).saturating_sub(available);
        for band in from..(from + available).min(bands) {
            let first = band * columns;
            let y = ((band - from) * 5) as u16;
            let date = g.first() + Duration::days((first * 7).saturating_sub(pad) as i64);
            line(
                f,
                r,
                y,
                Line::styled(date.format("%d %b %Y").to_string(), c("muted")),
            );
            for day in 0..4 {
                let mut spans = Vec::new();
                for j in first..(first + columns).min(n) {
                    let color = |offset: usize| {
                        if offset == 7 {
                            return c("card");
                        }
                        let Some(i) = (j * 7 + offset).checked_sub(pad) else {
                            return c("card");
                        };
                        if i == selected {
                            return c("pink");
                        }
                        g.cells
                            .get(i)
                            .map_or(c("card"), |v| GREEN[(v.2 as usize).min(4)])
                    };
                    spans.push(Span::styled("▀", color(day * 2)).bg(color(day * 2 + 1)))
                }
                line(f, r, y + day as u16 + 1, Line::from(spans))
            }
        }
        return;
    }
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
        let mut month = String::from("     ");
        let mut last = 0;
        for j in 0..visible.min(n - first) {
            let i = (first + j) * 7;
            let date = g.first() + Duration::days(i as i64 - pad as i64);
            if (date.day() <= 7 || j == 0)
                && (last == 0 || j * step > last)
                && j * step + 3 <= visible * step
            {
                month.push_str(&" ".repeat(j * step - last));
                month.push_str(&date.format("%b").to_string());
                last = j * step + 3;
            }
        }
        let y = (band * 9) as u16;
        line(f, r, y, Line::styled(month, c("muted")));
        for (day, label) in ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
            .iter()
            .enumerate()
        {
            let mut cells = vec![Span::styled(format!("{label}  "), c("muted"))];
            for j in first..first + visible {
                let ix = (j * 7 + day).checked_sub(pad);
                let cell = if let Some(i) = ix
                    && let Some((_, _, level)) = g.cells.get(i)
                {
                    if i == selected {
                        Span::styled("◆", c("pink")).bold()
                    } else {
                        Span::styled("■", GREEN[(*level as usize).min(4)])
                    }
                } else {
                    Span::raw(" ")
                };
                cells.push(cell);
                if step == 2 {
                    cells.push(Span::raw(" "))
                }
            }
            line(f, r, y + 1 + day as u16, Line::from(cells))
        }
    }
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
    let chart_h = if a.full {
        card_h.saturating_sub(start + 1)
    } else {
        8
    };
    let area = Rect::new(
        inner.x,
        inner.y + start,
        inner.width,
        chart_h.min(card.height.saturating_sub(start)),
    );
    let bars = area.width >= 90;
    let bw = if bars { 26 } else { 0 };
    let view = Rect {
        width: area.width - bw,
        ..area
    };
    chart(f, view, a, g);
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
                    Span::styled(format!("{bar:14}"), GREEN[(*l as usize).min(4)]),
                    Span::styled(format!("{n:>5}"), c("text")),
                ]),
            )
        }
    }
    let y = start
        + (if a.full && inner.width >= 59 {
            8
        } else {
            chart_h
        })
        + u16::from(card_h >= 16 && !a.full);
    let mut selection =
        vec![Span::styled(format!("◆ {date}   {count} contributions"), c("pink")).bold()];
    if inner.width >= 65 {
        selection.push(Span::styled("     Less  ", c("muted")));
        for color in GREEN {
            selection.push(Span::styled("■ ", color))
        }
        selection.push(Span::styled(" More", c("muted")));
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
