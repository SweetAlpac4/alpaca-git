//! Parse only the selected document. Keep source separate for edits and external pagers.
use super::*;
use ansi_to_tui::IntoText;
use pulldown_cmark::{
    CodeBlockKind, Event as E, HeadingLevel, Options, Parser, Tag as T, TagEnd as End,
};
use ratatui::{
    style::{Style, Stylize},
    text::{Line, Span},
};
use reqwest::Url;
use std::process::Stdio;
use tokio::io::AsyncWriteExt;

#[derive(Default)]
pub struct Document {
    pub lines: Vec<Line<'static>>,
    pub links: Vec<(String, bool)>,
    blocks: Vec<Code>,
}
struct Code {
    start: usize,
    len: usize,
    language: String,
    filename: String,
    source: String,
}
impl Document {
    fn code(&mut self, language: String, filename: String, source: String, cfg: &Config) {
        let start = self.lines.len();
        self.lines.extend(
            source
                .lines()
                .map(|s| Line::styled(s.to_owned(), cfg.color("green")).bg(cfg.color("card"))),
        );
        if self.blocks.len() < 8 && source.len() < 131072 && !source.is_empty() {
            self.blocks.push(Code {
                start,
                len: self.lines.len() - start,
                language,
                filename,
                source,
            })
        }
    }
    fn url(&mut self, t: &Target, raw: &str, image: bool) -> String {
        let branch = if t.reference.is_empty() {
            "HEAD"
        } else {
            &t.reference
        };
        let host = if image {
            format!("https://raw.githubusercontent.com/{}/{branch}/", t.repo)
        } else {
            format!("https://github.com/{}/blob/{branch}/", t.repo)
        };
        let Ok(base) = Url::parse(&host) else {
            return String::new();
        };
        let base = if t.kind == "file" {
            base.join(&t.path).unwrap_or(base)
        } else {
            base
        };
        let Ok(url) = base.join(raw) else {
            return String::new();
        };
        if !matches!(url.scheme(), "http" | "https")
            || !url.username().is_empty()
            || url.password().is_some()
            || url.as_str().len() > 2048
            || raw.chars().any(char::is_control)
        {
            return String::new();
        }
        self.links.push((url.into(), image));
        format!(" [{}]", self.links.len())
    }
}
fn flush(doc: &mut Document, line: &mut Line<'static>) {
    if !line.spans.is_empty() {
        doc.lines.push(std::mem::take(line))
    }
}
fn gap(doc: &mut Document) {
    if doc.lines.last().is_some_and(|l| !l.spans.is_empty()) {
        doc.lines.push(Line::default())
    }
}
fn table(doc: &mut Document, from: usize) {
    let rows = &mut doc.lines[from..];
    let mut widths = Vec::<usize>::new();
    for row in rows.iter() {
        for (i, col) in row.spans.iter().enumerate() {
            if i == widths.len() {
                widths.push(0)
            }
            widths[i] = widths[i].max(col.width().min(35))
        }
    }
    for row in rows {
        for (i, col) in row.spans.iter_mut().enumerate() {
            let pad = widths[i].saturating_sub(col.width());
            col.content.to_mut().push_str(&" ".repeat(pad));
            if i + 1 < widths.len() {
                col.content.to_mut().push_str("  │  ")
            }
        }
    }
}
fn render(cfg: &Config, t: &Target, source: &str, name: &str) -> Document {
    let mut doc = Document::default();
    let src = source
        .replace('\r', "")
        .replace('\t', "    ")
        .replace('\x1b', "");
    if t.kind == "file"
        && !name.to_lowercase().ends_with(".md")
        && !name.to_lowercase().ends_with(".markdown")
    {
        doc.code(String::new(), name.into(), src, cfg);
        return doc;
    }
    let c = |key| cfg.color(key);
    let mut style = Style::default().fg(c("text"));
    let mut stack = Vec::new();
    let mut lists = Vec::new();
    let mut line = Line::default();
    let mut links = Vec::new();
    let mut code = None::<(String, String)>;
    let mut quote = 0;
    let mut start = 0;
    let mut cell = None::<String>;
    let mut head = false;
    let opts = Options::ENABLE_TABLES
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_GFM;
    for e in Parser::new_ext(&src, opts) {
        match e {
            E::Start(tag) => {
                stack.push(style);
                match tag {
                    T::Heading { level, .. } => {
                        flush(&mut doc, &mut line);
                        gap(&mut doc);
                        let (prefix, key) = match level {
                            HeadingLevel::H1 => ("◆  ", "pink"),
                            HeadingLevel::H2 => ("▌ ", "lavender"),
                            _ => ("› ", "cyan"),
                        };
                        style = style.bold().fg(c(key));
                        line.push_span(Span::styled(prefix, style))
                    }
                    T::Strong => style = style.bold(),
                    T::Emphasis => style = style.italic(),
                    T::Strikethrough => style = style.crossed_out(),
                    T::BlockQuote(_) => {
                        quote += 1;
                        style = style.fg(c("summary")).italic()
                    }
                    T::Paragraph if quote > 0 => line.push_span(Span::styled("│ ", c("cyan"))),
                    T::List(n) => {
                        flush(&mut doc, &mut line);
                        lists.push(n)
                    }
                    T::Item => {
                        flush(&mut doc, &mut line);
                        let prefix = "  ".repeat(lists.len().saturating_sub(1).min(16));
                        let marker = if let Some(Some(n)) = lists.last_mut() {
                            let label = format!("{n}. ");
                            *n += 1;
                            label
                        } else {
                            "• ".into()
                        };
                        line.push_span(Span::styled(prefix + &marker, c("cyan")))
                    }
                    T::Link { dest_url, .. } => {
                        links.push(doc.url(t, &dest_url, false));
                        style = style.fg(c("cyan")).underlined()
                    }
                    T::Image { dest_url, .. } => {
                        links.push(doc.url(t, &dest_url, true));
                        style = style.fg(c("cat"));
                        line.push_span(Span::styled("▧ Image  ", style))
                    }
                    T::CodeBlock(kind) => {
                        flush(&mut doc, &mut line);
                        let lang = match kind {
                            CodeBlockKind::Fenced(v) => {
                                v.split_whitespace().next().unwrap_or_default().to_string()
                            }
                            _ => String::new(),
                        };
                        doc.lines.push(Line::styled(
                            format!("╭─ {}", if lang.is_empty() { "code" } else { &lang }),
                            c("muted"),
                        ));
                        code = Some((lang, String::new()))
                    }
                    T::Table(_) => {
                        flush(&mut doc, &mut line);
                        start = doc.lines.len()
                    }
                    T::TableHead => head = true,
                    T::TableCell => cell = Some(String::new()),
                    _ => {}
                }
            }
            E::End(end) => {
                style = stack.pop().unwrap_or_default();
                match end {
                    End::Paragraph | End::Heading(_) => {
                        flush(&mut doc, &mut line);
                        if lists.is_empty() {
                            gap(&mut doc)
                        }
                    }
                    End::BlockQuote(_) => quote -= 1,
                    End::Item => flush(&mut doc, &mut line),
                    End::List(_) => {
                        lists.pop();
                        if lists.is_empty() {
                            gap(&mut doc)
                        }
                    }
                    End::Link | End::Image => {
                        line.push_span(Span::styled(links.pop().unwrap_or_default(), c("cyan")))
                    }
                    End::CodeBlock => {
                        if let Some((lang, text)) = code.take() {
                            doc.code(lang, String::new(), text, cfg)
                        }
                        doc.lines.push(Line::styled("╰────────", c("divider")));
                        gap(&mut doc)
                    }
                    End::TableCell => line.push_span(Span::styled(
                        cell.take().unwrap_or_default(),
                        if head {
                            style.bold().fg(c("lavender"))
                        } else {
                            style
                        },
                    )),
                    End::TableHead | End::TableRow => {
                        flush(&mut doc, &mut line);
                        head = false
                    }
                    End::Table => {
                        table(&mut doc, start);
                        gap(&mut doc)
                    }
                    _ => {}
                }
            }
            E::Text(ref v) | E::Code(ref v) => {
                if let Some((_, s)) = &mut code {
                    s.push_str(v)
                } else if let Some(s) = &mut cell {
                    s.push_str(v)
                } else {
                    line.push_span(Span::styled(
                        v.to_string(),
                        if matches!(e, E::Code(_)) {
                            style.fg(c("cat")).bg(c("card"))
                        } else {
                            style
                        },
                    ))
                }
            }
            E::Rule => {
                flush(&mut doc, &mut line);
                doc.lines.push(Line::styled("─".repeat(32), c("divider")));
                gap(&mut doc)
            }
            E::TaskListMarker(on) => {
                line.spans.pop();
                line.push_span(Span::styled(if on { "☑  " } else { "☐  " }, c("green")))
            }
            E::HardBreak => flush(&mut doc, &mut line),
            E::SoftBreak => line.push_span(" "),
            E::Html(html) | E::InlineHtml(html) => {
                for tag in html.split('<').skip(1) {
                    let attr = |name: &str| {
                        tag.split_once(name)
                            .and_then(|(_, s)| s.split_once('"'))
                            .map(|x| x.0)
                            .unwrap_or("")
                    };
                    if tag.starts_with("img ") {
                        let index = doc.url(t, attr("src=\""), true);
                        line.push_span(Span::styled(
                            format!("▧ Image  {}{index}", attr("alt=\"")),
                            c("cat"),
                        ))
                    }
                    if tag.starts_with("br") || tag.starts_with("/p") {
                        flush(&mut doc, &mut line)
                    }
                    if let Some((_, text)) = tag.split_once('>')
                        && !text.trim().is_empty()
                    {
                        line.push_span(Span::styled(text.trim().to_string(), style))
                    }
                }
            }
            _ => {}
        }
    }
    flush(&mut doc, &mut line);
    doc
}
async fn highlight(block: Code) -> Option<(usize, Vec<Line<'static>>)> {
    let exe = if std::path::Path::new("/usr/bin/batcat").exists() {
        "batcat"
    } else {
        "bat"
    };
    let mut cmd = tokio::process::Command::new(exe);
    cmd.env_remove("NO_COLOR")
        .env("BAT_CONFIG_PATH", "/dev/null")
        .args([
            "--paging=never",
            "--style=plain",
            "--theme=Dracula",
            "--color=always",
            "--wrap=never",
        ]);
    if !block.language.is_empty() {
        cmd.arg(format!("--language={}", block.language));
    } else {
        cmd.arg(format!("--file-name={}", block.filename));
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .ok()?;
    let mut input = child.stdin.take()?;
    let (write, out) = tokio::join!(
        async move { input.write_all(block.source.as_bytes()).await },
        child.wait_with_output()
    );
    write.ok()?;
    let out = out.ok()?;
    if !out.status.success() {
        return None;
    }
    let lines = out.stdout.into_text().ok()?.lines;
    (lines.len() == block.len).then_some((block.start, lines))
}
#[derive(Default)]
pub struct Reader {
    pub doc: Document,
    pub link: usize,
    key: Option<(u64, usize)>,
    job: Option<tokio::task::JoinHandle<()>>,
}
impl App {
    pub fn prepare(&mut self) {
        let key = (self.generation, self.pos);
        if self.reader.key == Some(key) {
            return;
        }
        if let Some(job) = self.reader.job.take() {
            job.abort()
        }
        self.reader = Reader::default();
        if !matches!(
            self.page.kind.as_str(),
            "readme"
                | "file"
                | "issue"
                | "pr"
                | "comments"
                | "reviews"
                | "inline"
                | "releases"
                | "issues"
                | "prs"
                | "overview"
        ) {
            return;
        }
        let Some(item) = self.selected() else { return };
        let mut doc = render(&self.cfg, &self.page, &item.body, &item.title);
        let blocks = std::mem::take(&mut doc.blocks);
        self.reader.doc = doc;
        self.reader.key = Some(key);
        if !blocks.is_empty() {
            let tx = self.tx.clone();
            self.reader.job = Some(tokio::spawn(async move {
                let mut patches = vec![];
                for block in blocks {
                    if let Ok(Some(lines)) =
                        tokio::time::timeout(Duration::from_secs(3), highlight(block)).await
                    {
                        patches.push(lines)
                    }
                }
                if !patches.is_empty() {
                    let _ = tx.send(Message::Styled(key, patches));
                }
            }))
        }
    }
}
impl Reader {
    pub fn active(&self) -> bool {
        self.key.is_some()
    }
    pub fn apply(&mut self, key: (u64, usize), patches: Vec<(usize, Vec<Line<'static>>)>) {
        if self.key == Some(key) {
            for (start, lines) in patches {
                if let Some(dest) = self.doc.lines.get_mut(start..start + lines.len()) {
                    dest.clone_from_slice(&lines)
                }
            }
        }
    }
    pub fn choice(&self) -> Option<&(String, bool)> {
        self.doc.links.get(self.link)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn markdown_blocks() {
        let doc = render(
            &Config::parse("").unwrap(),
            &Target::new("readme").repo("owner/project"),
            "# Guide\n\n**Bold** and *italic* with `code`\n\n- [x] Ready\n\n> Quote\n\n|A|B|\n|-|-|\n|1|2|\n\n[Docs](https://example.org) ![Cat](cat.png) [bad](javascript:bad)\n\n---\n\n~~~rust\nfn main(){}\n~~~",
            "README.md",
        );
        let output = doc
            .lines
            .iter()
            .map(Line::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            output.contains("☑")
                && output.contains('│')
                && output.contains("Cat")
                && !output.contains("**")
        );
        assert_eq!(doc.links.len(), 2);
        assert_eq!(doc.blocks.len(), 1);
    }
}

// OSC 8 is emitted only over a fixed, reserved label, never through a Ratatui cell.
pub fn link_overlay(a: &App, r: ratatui::layout::Rect) -> std::io::Result<()> {
    use std::io::Write;
    if a.dialog != "Links" || r.width < 28 || r.height < 10 {
        return Ok(());
    }
    let Some((url, _)) = a.reader.choice() else {
        return Ok(());
    };
    let x = (r.width - r.width.min(76)) / 2 + 3;
    let y = (r.height - (r.height - 2).min(8)) / 2 + 2;
    let mut out = std::io::stdout().lock();
    write!(
        out,
        "\x1b7\x1b[{y};{x}H\x1b]8;;{url}\x1b\\\x1b[4mOpen link\x1b[0m\x1b]8;;\x1b\\\x1b8"
    )?;
    out.flush()
}
pub async fn download(url: &str, api: &api::Api, page: &Target) -> api::Reply<Vec<u8>> {
    let url = Url::parse(url).map_err(|_| "Invalid image URL")?;
    if url.scheme() != "https"
        || !matches!(
            url.host_str(),
            Some(
                "raw.githubusercontent.com"
                    | "github.com"
                    | "user-images.githubusercontent.com"
                    | "avatars.githubusercontent.com"
                    | "camo.githubusercontent.com"
                    | "private-user-images.githubusercontent.com"
            )
        )
    {
        return Err("Image host unsupported · use the link".into());
    }
    let reference = if page.reference.is_empty() {
        "HEAD"
    } else {
        &page.reference
    };
    let prefix = format!("/{}/{reference}/", page.repo);
    if !api.account.is_empty()
        && url.host_str() == Some("raw.githubusercontent.com")
        && local::repo_name(&page.repo)
        && let Some(file) = url.path().strip_prefix(&prefix)
    {
        use base64::Engine;
        let v = api
            .get(&format!(
                "repos/{}/contents/{file}?ref={}",
                page.repo,
                read::enc(reference)
            ))
            .await?;
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(api::s(&v, "content").replace('\n', ""))
            .map_err(|_| "Invalid image")?;
        return validate_image(bytes);
    }
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|_| "Image client unavailable")?;
    let mut response = client
        .get(url)
        .send()
        .await
        .map_err(|_| "Image unavailable")?;
    if !response.status().is_success() {
        return Err("Image unavailable · try the link".into());
    }
    let mut data = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| "Incomplete image")? {
        if data.len() + chunk.len() > 4 * 1024 * 1024 {
            return Err("Image above 4 MiB limit".into());
        }
        data.extend_from_slice(&chunk)
    }
    validate_image(data)
}
fn validate_image(data: Vec<u8>) -> api::Reply<Vec<u8>> {
    if !data.starts_with(b"\x89PNG\r\n\x1a\n") && !data.starts_with(b"\xff\xd8\xff") {
        return Err("Only PNG and JPEG previews are enabled".into());
    }
    Ok(data)
}
pub fn show_image(bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    let mut child = Command::new("kitten")
        .args([
            "icat",
            "--stdin=yes",
            "--hold",
            "--transfer-mode=stream",
            "--loop=1",
        ])
        .stdin(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let wrote = child.stdin.take().unwrap().write_all(bytes);
    if !child.wait()?.success() || wrote.is_err() {
        return Err("Kitty graphics unavailable · use alt text or link".into());
    }
    Ok(())
}
