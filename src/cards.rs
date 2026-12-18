//! Timeline viewport. Only measure nearby cards, using the same wrapping as the renderer.
use crate::{
    app::App,
    db::Row,
    ui::{ago, badge, date, put},
};
use chrono::Local;
use ratatui::{
    Frame,
    buffer::Buffer,
    layout::Rect,
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Padding, Paragraph, Widget, Wrap},
};

struct Card {
    content: Buffer,
    height: u16,
    padding: u16,
}

fn hash(body: &str) -> Option<&str> {
    body.split_whitespace()
        .find(|s| (7..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_hexdigit()))
}

impl Card {
    fn measure(a: &App, row: &Row, width: u16, limit: u16) -> Self {
        let c = |k| a.cfg.color(k);
        let item = &row.a;
        let padding = if width >= 50 { 2 } else { 1 };
        let inner = width - 2 * (padding + 1);
        let wrap = Wrap { trim: true };
        let title = Paragraph::new(item.title.as_str())
            .style(Style::default().fg(c("text")).bold())
            .wrap(wrap);
        let mut heading = Line::from(badge(a, &item.kind));
        let mut time = Line::default();
        if row.saved {
            time.spans.push(Span::styled("★  ", c("pink")))
        }
        time.spans.push(Span::styled(ago(item.time), c("muted")));
        if !row.read {
            time.spans.push(Span::styled("  ●", c("green")))
        }
        if !item.author.is_empty() {
            let author = Span::styled(
                format!("  @{}", item.author.trim_start_matches('@')),
                c("muted"),
            );
            if heading.width() + author.width() + time.width() < inner as usize {
                heading.spans.push(author)
            }
        }
        let compact = matches!(item.kind.as_str(), "Push" | "Commit" | "Star" | "Fork");
        let mut source = if item.repo.is_empty() {
            row.name.clone()
        } else {
            item.repo.clone()
        };
        if matches!(item.kind.as_str(), "Push" | "Commit")
            && let Some(sha) = hash(&item.body)
        {
            if Span::raw(&source).width() + sha.len().min(8) + 5 > inner as usize {
                source.push('\n');
            } else {
                source.push_str("  ·  ");
            }
            source.push_str(&sha[..sha.len().min(8)]);
        }
        let source = Paragraph::new(source).fg(c("muted")).wrap(wrap);
        let excerpt = if compact {
            String::new()
        } else {
            item.body
                .strip_prefix(item.title.as_str())
                .unwrap_or(&item.body)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        };
        let empty = excerpt.is_empty();
        let summary = Paragraph::new(excerpt).fg(c("summary")).wrap(wrap);

        // Keep the complete title ahead of the excerpt when vertical space is scarce.
        let budget = limit.saturating_sub(3);
        let title_rows = title.line_count(inner).min(budget as usize) as u16;
        let source_rows = source
            .line_count(inner)
            .min(2)
            .min((budget - title_rows) as usize) as u16;
        let left = budget - title_rows - source_rows;
        let summary_rows = if empty {
            0
        } else {
            summary.line_count(inner).min(3).min(left as usize) as u16
        };
        let gap = u16::from(summary_rows > 0 && left > summary_rows);
        let height = 3 + title_rows + source_rows + summary_rows + gap;
        // Wrap each paragraph once. Scrolling reuses the prepared cells until
        // the item, viewport or relative time changes.
        let mut content = Buffer::empty(Rect::new(0, 0, inner, height - 2));
        let tw = inner.min(time.width() as u16);
        heading.render(
            Rect::new(0, 0, inner.saturating_sub(tw + 1), 1),
            &mut content,
        );
        time.render(Rect::new(inner - tw, 0, tw, 1), &mut content);
        for (paragraph, y, rows) in [
            (title, 1, title_rows),
            (summary, 1 + title_rows + gap, summary_rows),
            (source, height - 2 - source_rows, source_rows),
        ] {
            if rows > 0 {
                paragraph.render(Rect::new(0, y, inner, rows), &mut content);
            }
        }
        Self {
            content,
            height,
            padding,
        }
    }

    fn render(&self, f: &mut Frame, a: &App, r: Rect, selected: bool) {
        let c = |key| a.cfg.color(key);
        let bg = c(if selected { "selected" } else { "card" });
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .style(Style::default().bg(bg))
            .border_style(c(if selected { "accent" } else { "divider" }))
            .padding(Padding::horizontal(self.padding));
        let body = block.inner(r);
        f.render_widget(block, r);
        if selected {
            f.render_widget(
                Span::styled("›", c("pink")).bold(),
                Rect::new(r.x, body.y, 1, 1),
            );
        }
        let buf = f.buffer_mut();
        let width = body.width as usize;
        for (y, line) in self.content.content.chunks_exact(width).enumerate() {
            let start = buf.index_of(body.x, body.y + y as u16);
            for (dest, src) in buf.content[start..start + width].iter_mut().zip(line) {
                dest.clone_from(src);
                dest.bg = bg;
            }
        }
    }
}

#[derive(Default)]
pub struct Viewport {
    first: usize,
    bounds: Rect,
    minute: i64,
    cards: std::collections::HashMap<usize, Card>,
}

impl Viewport {
    pub fn clear(&mut self) {
        self.cards.clear()
    }
}

pub fn render(f: &mut Frame, a: &mut App, area: Rect) {
    let dates = area.height >= 7;
    // Cache only the visible cards and their immediate neighbours. A time change
    // invalidates relative labels on the next input, without scheduling a redraw.
    let mut viewport = std::mem::take(&mut a.viewport);
    let minute = Local::now().timestamp() / 60;
    let resized = viewport.bounds != area;
    if resized || viewport.minute != minute {
        viewport.clear();
        viewport.bounds = area;
        viewport.minute = minute;
    }
    let day = |i: usize| date(a.rows[i].a.time).date_naive();
    let mut height = |i: usize| {
        viewport
            .cards
            .entry(i)
            .or_insert_with(|| {
                Card::measure(a, &a.rows[i], area.width, area.height - u16::from(dates))
            })
            .height
    };
    let mut start = a.pos;
    let mut end = a.pos + 1;
    let mut used = height(start) + u16::from(dates);
    // Preserve the top anchor until the next selection no longer fits.
    while start > 0 && (start > viewport.first || resized) {
        let extra = height(start - 1) + 1 + u16::from(dates && day(start) != day(start - 1));
        if used + extra > area.height {
            break;
        }
        used += extra;
        start -= 1;
    }
    while end < a.rows.len() {
        let extra = height(end) + 1 + u16::from(dates && day(end) != day(end - 1));
        if used + extra > area.height {
            break;
        }
        used += extra;
        end += 1;
    }
    viewport
        .cards
        .retain(|i, _| *i >= start.saturating_sub(1) && *i <= end);
    let today = Local::now().date_naive();
    let mut y = 0;
    for i in start..end {
        let card = &viewport.cards[&i];
        if dates && (i == start || day(i) != day(i - 1)) {
            let label = match (today - day(i)).num_days() {
                0 => "Today".into(),
                1 => "Yesterday".into(),
                _ => day(i).format("%a, %d %b %Y").to_string(),
            };
            put(
                f,
                area,
                y,
                Line::styled(format!("  {label}"), a.cfg.color("lavender")),
            );
            y += 1;
        }
        let rect = Rect::new(area.x, area.y + y, area.width, card.height);
        card.render(f, a, rect, i == a.pos);
        y += rect.height + 1;
    }
    viewport.first = start;
    a.viewport = viewport;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Config, Db, Result, parse::Article, ui};
    use ratatui::{Terminal, backend::TestBackend};
    use std::{path::Path, sync::mpsc};

    fn app() -> Result<App> {
        let cfg = Config::parse("github_username=''")?;
        let mut db = Db::open(Path::new(":memory:"), &cfg)?;
        db.add("https://example.org/feed", "Example")?;
        let long_title = "with a long headline that wraps across multiple lines in a narrow pane";
        let items = (0..14)
            .map(|i| Article {
                title: format!("Story {i} {long_title}"),
                uid: i.to_string(),
                body: "A detailed excerpt with enough text to exercise wrapping.".into(),
                time: 100 - i,
                kind: if i % 2 == 0 { "Article" } else { "Push" }.into(),
                ..Article::default()
            })
            .collect();
        db.store(1, Some(("News".into(), items)), "", "", &cfg)?;
        App::new(db, cfg, true, mpsc::channel().0)
    }

    #[test]
    fn wrap_and_density() -> Result<()> {
        let mut a = app()?;
        let height = |i: usize, w| Card::measure(&a, &a.rows[i], w, 40).height;
        assert!(height(0, 35) > height(0, 90));
        assert!(height(0, 60) > height(1, 60));
        let mut terminal = Terminal::new(TestBackend::new(44, 25))?;
        let frame = terminal.draw(|f| ui::render(f, &mut a))?;
        let text = frame
            .buffer
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(text.contains("narrow pane"));
        assert!(!text.contains('…'));
        Ok(())
    }

    #[test]
    fn viewport_tracks_selection_and_preserves_transparency() -> Result<()> {
        let mut a = app()?;
        for (width, height) in [(137, 34), (54, 16), (25, 8), (80, 25), (112, 40)] {
            let mut terminal = Terminal::new(TestBackend::new(width, height))?;
            for i in (0..a.rows.len()).chain((0..a.rows.len()).rev()) {
                a.pos = i;
                let frame = terminal.draw(|f| ui::render(f, &mut a))?;
                let selected = a.cfg.color("selected");
                assert!(
                    frame
                        .buffer
                        .content
                        .iter()
                        .any(|c| c.bg == selected && c.symbol() == "S")
                );
                assert_eq!(frame.buffer[(0, 0)].bg, ratatui::style::Color::Reset);
                assert!(a.viewport.first <= i);
                assert!(a.viewport.cards.len() <= height as usize / 4 + 2);
            }
        }
        Ok(())
    }
}
