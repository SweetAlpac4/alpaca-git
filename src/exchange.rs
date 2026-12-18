use crate::{Result, db::Db, parse::web};
use quick_xml::{Reader, XmlVersion, escape::escape, events::Event};
use std::{fs, path::Path};

fn outlines(xml: &str) -> Result<Vec<(String, String)>> {
    let mut doc = Reader::from_str(xml);
    let mut feeds = Vec::new();
    let mut root = false;
    loop {
        match doc.read_event()? {
            Event::Start(t) if t.name().as_ref() == b"opml" => root = true,
            Event::Start(t) | Event::Empty(t) if t.name().as_ref() == b"outline" => {
                let (mut url, mut name) = (String::new(), String::new());
                for a in t.attributes() {
                    let a = a?;
                    let value = a.normalized_value(XmlVersion::default())?.into_owned();
                    match a.key.as_ref() {
                        b"xmlUrl" | b"xmlurl" => url = value,
                        b"title" => name = value,
                        b"text" if name.is_empty() => name = value,
                        _ => {}
                    }
                }
                if !url.is_empty() {
                    feeds.push((url, name))
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if !root {
        return Err("Invalid OPML".into());
    }
    Ok(feeds)
}
fn newsboat(input: &str) -> Vec<(String, String)> {
    input
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            let url = line.split_whitespace().next()?;
            if !url.starts_with("http") {
                return None;
            }
            let name = line
                .split_once("\"~")
                .and_then(|(_, s)| s.split('"').next())
                .or_else(|| line.split_whitespace().find_map(|x| x.strip_prefix('~')))
                .unwrap_or("");
            Some((url.into(), name.into()))
        })
        .collect()
}
fn export(db: &Db) -> Result<String> {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<opml version=\"2.0\"><head><title>Alpaca Feed</title></head><body>\n",
    );
    for f in db.feeds()? {
        xml.push_str(&format!(
            "  <outline type=\"rss\" text=\"{}\" xmlUrl=\"{}\"/>\n",
            escape(&f.name),
            escape(&f.url)
        ));
    }
    xml.push_str("</body></opml>\n");
    Ok(xml)
}
pub fn run(db: &mut Db, action: &str, path: &Path) -> Result<()> {
    if action == "--export-opml" {
        use std::io::Write;
        let xml = export(db)?;
        fs::File::create_new(path)?.write_all(xml.as_bytes())?;
        return Ok(());
    }
    let input = fs::read_to_string(path)?;
    let entries = if action == "--import-opml" {
        outlines(&input)?
    } else {
        newsboat(&input)
    };
    let mut count = 0;
    let tx = db.0.unchecked_transaction()?;
    for (url, name) in entries {
        if web(&url).is_ok() {
            count += db.add(&url, &name)?;
        }
    }
    tx.commit()?;
    println!("{count} subscriptions added");
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn imports() {
        let urls =
            newsboat("# ignore\nhttps://example.org/feed \"~Hello World\" news\nquery:test\n");
        assert_eq!(urls[0].1, "Hello World");
        let db = Db::open(
            Path::new(":memory:"),
            &crate::config::Config::parse("github_username=''").unwrap(),
        )
        .unwrap();
        db.add("https://example.org/?a=1&b=2", "A & B").unwrap();
        let entries = outlines(&export(&db).unwrap()).unwrap();
        assert_eq!(
            entries[0],
            ("https://example.org/?a=1&b=2".into(), "A & B".into())
        );
    }
}
