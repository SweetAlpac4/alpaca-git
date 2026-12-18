use crate::Result;
use chrono::{DateTime, Utc};
use reqwest::Url;

#[derive(Default, Debug)]
pub struct Article {
    pub uid: String,
    pub url: String,
    pub title: String,
    pub author: String,
    pub repo: String,
    pub kind: String,
    pub category: String,
    pub time: i64,
    pub body: String,
}

pub fn web(s: &str) -> Result<Url> {
    let u = Url::parse(s.trim()).map_err(|_| "Invalid feed URL")?;
    if !matches!(u.scheme(), "http" | "https")
        || u.host().is_none()
        || !u.username().is_empty()
        || u.password().is_some()
    {
        return Err("Invalid feed URL".into());
    }
    Ok(u)
}
pub fn clean(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace(char::is_control, "")
}

fn plain(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    let mut hidden = false;
    while let Some((before, after)) = rest.split_once('<') {
        if !hidden {
            out.push_str(before)
        }
        let Some((tag, next)) = after.split_once('>') else {
            rest = &rest[before.len()..];
            break;
        };
        let name = tag
            .split_ascii_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        match name.as_str() {
            "script" | "style" => hidden = true,
            "/script" | "/style" => hidden = false,
            "p" | "/p" | "br" | "br/" | "div" | "/div" | "li" | "blockquote" | "/h1" | "/h2" => {
                out.push('\n')
            }
            _ if !name
                .starts_with(|c: char| c.is_ascii_alphabetic() || matches!(c, '/' | '!' | '?')) =>
            {
                out.push('<');
                out.push_str(tag);
                out.push('>')
            }
            _ => out.push(' '),
        }
        rest = next;
    }
    if !hidden {
        out.push_str(rest)
    }
    html_escape::decode_html_entities(&out)
        .lines()
        .map(clean)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn parse(data: &[u8], url: &str) -> Result<(String, Vec<Article>)> {
    // Reject truncated or deeply nested XML before handing it to recursive feed parsers.
    use quick_xml::events::Event;
    let mut xml = quick_xml::Reader::from_reader(data);
    let mut depth = 0usize;
    let mut buffer = Vec::new();
    loop {
        match xml.read_event_into(&mut buffer)? {
            Event::Start(_) if depth >= 128 => return Err("Feed nesting too deep".into()),
            Event::Start(_) => depth += 1,
            Event::End(_) => depth = depth.checked_sub(1).ok_or("Invalid XML")?,
            Event::Eof if depth != 0 => return Err("Truncated feed".into()),
            Event::Eof => break,
            _ => {}
        }
        buffer.clear();
    }
    let mut builder = feed_rs::parser::Builder::new().base_uri(Some(url));
    let is_github = data.windows(19).any(|s| s == b"tag:github.com,2008");
    if is_github {
        builder = builder.timestamp_parser(|v| {
            DateTime::parse_from_rfc3339(v)
                .or_else(|_| {
                    DateTime::parse_from_str(&v.replace(" UTC", " +0000"), "%Y-%m-%d %H:%M:%S %z")
                })
                .ok()
                .map(|d| d.with_timezone(&Utc))
        });
    }
    let feed = builder.build().parse(data)?;
    let name = feed
        .title
        .map(|t| clean(&plain(&t.content)))
        .unwrap_or_default();
    let mut items = Vec::new();
    for e in feed.entries.into_iter().take(500) {
        let link = e
            .links
            .iter()
            .find(|l| l.rel.as_deref() == Some("alternate"))
            .or(e.links.first());
        let url = link.and_then(|l| web(&l.href).ok());
        let html = e
            .content
            .and_then(|c| c.body)
            .or_else(|| e.summary.map(|s| s.content))
            .unwrap_or_default();
        let mut a = Article {
            uid: e.id,
            url: url.as_ref().map(ToString::to_string).unwrap_or_default(),
            title: e
                .title
                .map(|t| clean(&plain(&t.content)))
                .unwrap_or_default(),
            author: e
                .authors
                .first()
                .or(feed.authors.first())
                .map(|a| clean(&a.name))
                .unwrap_or_default(),
            category: e
                .categories
                .iter()
                .map(|c| clean(&c.term))
                .collect::<Vec<_>>()
                .join(", "),
            time: e
                .published
                .or(e.updated)
                .unwrap_or_else(Utc::now)
                .timestamp(),
            kind: "Article".into(),
            ..Article::default()
        };
        if a.uid.starts_with("tag:github.com,")
            || url.as_ref().and_then(Url::host_str) == Some("github.com") && is_github
        {
            github(&mut a, url.as_ref(), &html)
        } else {
            a.body = plain(&html)
        }
        if a.title.is_empty() {
            a.title = a.body.lines().next().unwrap_or("Untitled").into()
        }
        a.title.truncate(a.title.floor_char_boundary(1024));
        a.body.truncate(a.body.floor_char_boundary(128 * 1024));
        items.push(a);
    }
    Ok((name, items))
}

fn github(a: &mut Article, url: Option<&Url>, html: &str) {
    let path = url.map(|u| u.path().trim_matches('/')).unwrap_or("");
    a.repo = path.split('/').take(2).collect::<Vec<_>>().join("/");
    if a.author.is_empty() {
        a.author = a.title.split_whitespace().next().unwrap_or("").into()
    }
    let id = a
        .uid
        .split(':')
        .next_back()
        .unwrap_or("")
        .split('/')
        .next()
        .unwrap_or("");
    let t = format!("{} {}", id, a.title).to_ascii_lowercase();
    let pr = t.contains("pull request")
        || t.starts_with("pr_")
        || t.contains("pull_request")
        || path.contains("/pull/");
    a.kind = match () {
        _ if t.contains("comment") => "Comment",
        _ if pr && t.contains("merg") => "PR merged",
        _ if pr && t.contains("clos") => "PR closed",
        _ if pr && (t.contains("open") || t.contains("creat")) => "PR opened",
        _ if t.contains("issue") && t.contains("clos") => "Issue closed",
        _ if t.contains("issue") && (t.contains("creat") || t.contains("open")) => "Issue opened",
        _ if t.contains("push") => "Push",
        _ if t.contains("commit") || path.contains("/commit/") => "Commit",
        _ if t.contains("release") || path.contains("/releases/") => "Release",
        _ if t.contains("fork") => "Fork",
        _ if t.contains("starred") || matches!(id, "watch_started" | "star" | "watch") => "Star",
        _ if t.contains("created a repository")
            || t.contains("created repository")
            || matches!(id, "create" | "repo_created" | "create_repo") =>
        {
            "New repo"
        }
        _ => "Activity",
    }
    .into();
    let detail = html.split_once("</relative-time>").map_or(html, |x| x.1);
    a.body = plain(detail);
    if a.kind == "Push" || a.kind == "Commit" {
        if let Some((_, msg)) = detail.split_once("<blockquote>") {
            a.title = clean(&plain(msg.split("</blockquote>").next().unwrap_or(msg)));
        }
    } else if (pr || a.kind.starts_with("Issue"))
        && let Some(title) = a.body.lines().next()
    {
        let number = path
            .rsplit('/')
            .next()
            .filter(|v| !v.is_empty() && v.chars().all(|c| c.is_ascii_digit()));
        a.title = match number {
            Some(n) if !title.contains(&format!("#{n}")) => format!("#{n} {title}"),
            _ => title.into(),
        };
        a.body = a
            .body
            .lines()
            .skip(1)
            .filter(|line| !a.title.starts_with(*line))
            .map(|s| s.trim_start_matches("### "))
            .collect::<Vec<_>>()
            .join("\n");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn github_events() {
        for (id, kind) in [
            ("push", "Push"),
            ("commit", "Commit"),
            ("issue_created", "Issue opened"),
            ("issue_closed", "Issue closed"),
            ("issue_comment", "Comment"),
            ("pr_created", "PR opened"),
            ("pr_merged", "PR merged"),
            ("pr_closed", "PR closed"),
            ("release", "Release"),
            ("repo_created", "New repo"),
            ("watch_started", "Star"),
            ("fork", "Fork"),
            ("other", "Activity"),
        ] {
            let xml = format!(
                r#"<feed xmlns="http://www.w3.org/2005/Atom"><entry><id>tag:github.com,2008:{id}/123</id><updated>2026-12-16 09:54:46 UTC</updated><link href="https://github.com/a/b"/><content type="html">&lt;blockquote&gt;Fix parser&lt;/blockquote&gt;</content></entry></feed>"#
            );
            let a = parse(xml.as_bytes(), "https://github.com/a.atom")
                .unwrap()
                .1
                .remove(0);
            assert_eq!(a.kind, kind);
            assert_eq!(a.repo, "a/b");
            assert_eq!(
                a.time,
                DateTime::parse_from_rfc3339("2026-12-16T09:54:46Z")
                    .unwrap()
                    .timestamp()
            );
            if kind == "Push" {
                assert_eq!(a.title, "Fix parser")
            }
        }
    }
    #[test]
    fn generic() {
        let rss=br#"<rss version="2.0"><channel><title>Test</title><item><title>Hello</title><description><![CDATA[<p>A &amp; B</p>]]></description></item></channel></rss>"#;
        let a = parse(rss, "https://example.org").unwrap().1.remove(0);
        assert_eq!(a.body, "A & B");
        let atom=br#"<feed xmlns="http://www.w3.org/2005/Atom"><entry><title>Hello</title><link href="/post"/></entry></feed>"#;
        let a = parse(atom, "https://example.org").unwrap().1.remove(0);
        assert_eq!(a.kind, "Article");
        assert_eq!(a.url, "https://example.org/post");
        assert!(parse(b"<rss><channel><item>", "https://example.org").is_err());
        assert!(parse(b"broken", "https://example.org").is_err());
    }
}
