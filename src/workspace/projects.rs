//! Project cards and branch-scoped GitHub content. No checkout occurs when browsing.
use super::{
    api::{Api, Reply, s},
    read::enc,
    *,
};
use serde_json::Value;

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Project {
    pub visibility: String,
    pub language: String,
    pub updated: String,
    pub stars: u64,
    pub forks: u64,
    pub branch: String,
    #[serde(skip)]
    pub local: String,
    #[serde(skip)]
    pub latest: String,
    #[serde(skip)]
    pub author: String,
}
impl Project {
    pub fn parse(v: &Value) -> Self {
        let mut p = Self {
            visibility: s(v, "visibility"),
            language: s(v, "language"),
            updated: s(v, "updated_at").chars().take(10).collect(),
            stars: v["stargazers_count"].as_u64().unwrap_or_default(),
            forks: v["forks_count"].as_u64().unwrap_or_default(),
            branch: s(v, "default_branch"),
            ..Self::default()
        };
        if p.visibility.is_empty() {
            p.visibility = if v["private"] == true {
                "private"
            } else {
                "public"
            }
            .into()
        }
        if p.language.is_empty() {
            p.language = "No language".into()
        }
        p
    }
    pub fn stats(&self) -> String {
        format!(
            "{}   ★ {}   ⑂ {} forks   {}",
            self.language, self.stars, self.forks, self.updated
        )
    }
}
pub fn repo(v: &Value) -> Item {
    let name = s(v, "full_name");
    let p = Project::parse(v);
    let mut item = Item::new(
        &name,
        p.stats(),
        s(v, "description"),
        Target::new("repo").repo(&name),
    );
    item.project = Some(p);
    item
}
pub fn catalog(k: &str) -> bool {
    matches!(
        k,
        "repos" | "find" | "stars" | "favorites" | "local" | "recent"
    )
}
pub fn detail(k: &str) -> bool {
    matches!(
        k,
        "repo" | "tree" | "file" | "readme" | "branches" | "tags" | "commits" | "about"
    )
}
pub fn local_summary(path: &std::path::Path) -> String {
    let Some(status) = local::git(
        path,
        &[
            "--no-optional-locks",
            "status",
            "--porcelain",
            "-b",
            "--untracked-files=normal",
        ],
    ) else {
        return "Local".into();
    };
    let mut lines = status.lines();
    let branch = lines
        .next()
        .unwrap_or_default()
        .trim_start_matches("## ")
        .split("...")
        .next()
        .unwrap_or_default();
    format!(
        "Local · {} · {branch}",
        if lines.next().is_some() {
            "dirty"
        } else {
            "clean"
        }
    )
}
pub async fn annotate(paths: Vec<PathBuf>, mut items: Vec<Item>) -> Vec<Item> {
    for path in paths {
        let result = tokio::task::spawn_blocking(move || {
            let origin = local::origin(&path);
            (path, origin)
        })
        .await;
        let Ok((path, Some(origin))) = result else {
            continue;
        };
        if let Some(item) = items
            .iter_mut()
            .find(|it| it.next.repo.eq_ignore_ascii_case(&origin))
            && let Some(p) = &mut item.project
        {
            p.local = tokio::task::spawn_blocking(move || local_summary(&path))
                .await
                .unwrap_or_default();
        }
    }
    items
}
impl Api {
    pub async fn project(&self, t: &Target) -> Reply<Vec<Item>> {
        let r = &t.repo;
        if !local::repo_name(r) {
            return Err("Invalid repository".into());
        }
        let root = format!("repos/{r}");
        let v = self.get(&root).await?;
        let mut info = Project::parse(&v);
        if !t.reference.is_empty() {
            info.branch = t.reference.clone()
        }
        if t.kind == "about" {
            let topics = v["topics"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join("  ·  ");
            let body = format!(
                "{}\n\n{}\n\nTopics   {}\nLicense   {}\nDefault branch   {}\n\n{}\n{}",
                s(&v, "description"),
                info.stats(),
                topics,
                s(&v["license"], "spdx_id"),
                s(&v, "default_branch"),
                s(&v, "homepage"),
                s(&v, "html_url")
            );
            return Ok(vec![Item::new(
                r,
                &info.visibility,
                body,
                Target::default(),
            )]);
        }
        match self
            .get(&format!(
                "{root}/commits?sha={}&per_page=1",
                enc(&info.branch)
            ))
            .await
        {
            Ok(data) if data[0].is_object() => {
                let x = &data[0];
                let a = &x["commit"]["author"];
                info.latest = s(&x["commit"], "message")
                    .lines()
                    .next()
                    .unwrap_or_default()
                    .to_owned();
                info.author = format!(
                    "{}  ·  {}  ·  {}",
                    s(a, "name"),
                    s(a, "date")
                        .replace('T', " ")
                        .trim_end_matches('Z')
                        .to_string()
                        + " UTC",
                    s(x, "sha").chars().take(8).collect::<String>()
                )
            }
            Err(e) => info.latest = format!("Latest commit unavailable · {e}"),
            _ => info.latest = "No commits yet".into(),
        }
        let mut items = vec![];
        for (name, kind, hint) in [
            ("Code", "tree", "Browse folders and files"),
            ("README", "readme", "Read documentation"),
            ("Issues", "issues", "Browse issues and discussions"),
            ("Pull requests", "prs", "Inspect patches and CI"),
            ("Actions", "actions", "View workflows and runs"),
            ("Releases", "releases", "Release notes and downloads"),
            ("About", "about", "Description, topics and license"),
            ("Commits", "commits", "Recent changes"),
            ("Branches", "branches", "Select a branch"),
            ("Tags", "tags", "Version references"),
        ] {
            let mut next = Target::new(kind).repo(r);
            if detail(kind) {
                next.reference = info.branch.clone()
            }
            let mut item = Item::new(name, hint, s(&v, "description"), next);
            if items.is_empty() {
                item.project = Some(info.clone())
            }
            items.push(item)
        }
        Ok(items)
    }
}
