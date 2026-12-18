//! GitHub resources mapped into the same card / detail model as the Hub.
use super::{
    api::{Api, Reply, gh, s},
    *,
};
use base64::Engine;
use serde_json::Value as V;

fn rows(v: &V) -> &[V] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
fn num(v: &V, key: &str) -> u64 {
    v[key].as_u64().unwrap_or(0)
}
fn plain(title: impl Into<String>, meta: impl Into<String>, text: impl Into<String>) -> Item {
    Item::new(title, meta, text, Target::default())
}
pub(super) fn enc(v: &str) -> String {
    {
        let mut url = reqwest::Url::parse("https://github.com/").unwrap();
        url.query_pairs_mut().append_pair("q", v);
        url.query().unwrap()[2..].replace("+", "%20")
    }
}
fn state(v: &V) -> String {
    if v["conclusion"].is_string() {
        s(v, "conclusion")
    } else {
        s(v, "status")
    }
}
fn duration(v: &V, from: &str, to: &str) -> String {
    let Ok(start) = chrono::DateTime::parse_from_rfc3339(&s(v, from)) else {
        return String::new();
    };
    let end = if v["status"] == "completed" {
        chrono::DateTime::parse_from_rfc3339(&s(v, to))
            .ok()
            .map(|d| d.timestamp())
    } else {
        Some(chrono::Utc::now().timestamp())
    };
    end.map(|d| format!("{}s", (d - start.timestamp()).max(0)))
        .unwrap_or_default()
}
fn ticket(v: &V, kind: &str) -> Item {
    let r = s(v, "repository_url")
        .trim_start_matches("https://api.github.com/repos/")
        .to_string();
    let id = num(v, "number");
    let labels = rows(&v["labels"])
        .iter()
        .map(|l| s(l, "name"))
        .collect::<Vec<_>>()
        .join(" · ");
    Item::new(
        format!("#{id} {}", s(v, "title")),
        format!("{}  ·  {r}", s(v, "state")),
        format!(
            "@{}    {labels}\n\n{}\n\n{}",
            s(&v["user"], "login"),
            s(v, "body"),
            s(v, "html_url")
        ),
        Target::new(kind).repo(&r).id(id),
    )
}
pub fn tracked(value: &str) -> Option<Target> {
    let (r, id) = value.trim().split_once('#')?;
    if !local::repo_name(r) {
        return None;
    }
    let n = id.parse().ok()?;
    (n > 0).then(|| Target::new("issue").repo(r).id(n))
}
pub fn issue_key(t: &Target) -> String {
    format!("{}#{}", t.repo, t.id)
}
const GRAPH: &str = "query { viewer { login name bio repositories(privacy:PUBLIC){totalCount} contributionsCollection { contributionCalendar { totalContributions weeks { contributionDays { weekday contributionCount } } } } } }";
impl Api {
    pub async fn graph(&self) -> Reply<Item> {
        let raw = gh(&["api", "graphql", "-f", &format!("query={GRAPH}")]).await?;
        let data: V = serde_json::from_str(&raw).map_err(|_| "Invalid contribution response")?;
        let v = &data["data"]["viewer"];
        let cal = &v["contributionsCollection"]["contributionCalendar"];
        let mut grid = vec![String::new(); 7];
        let weeks = rows(&cal["weeks"]);
        if weeks.is_empty() {
            return Err("No contribution calendar".into());
        }
        for w in &weeks[weeks.len().saturating_sub(32)..] {
            for (i, line) in grid.iter_mut().enumerate() {
                let day = rows(&w["contributionDays"])
                    .iter()
                    .find(|d| num(d, "weekday") == i as u64);
                line.push(match day.map(|v| num(v, "contributionCount")) {
                    None => ' ',
                    Some(0) => '·',
                    Some(1) => '░',
                    Some(2..=4) => '▒',
                    Some(5..=8) => '▓',
                    _ => '█',
                });
            }
        }
        let heat = grid
            .iter()
            .zip(["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"])
            .map(|(row, label)| format!("{label}  {row}"))
            .collect::<Vec<_>>()
            .join("\n");
        Ok(Item::new(
            format!("@{}  ·  {}", s(v, "login"), s(v, "name")),
            format!(
                "{} contributions · last 12 months",
                cal["totalContributions"]
            ),
            format!(
                "{}\n\nLast 32 weeks\n{heat}\n\n· none   ░ 1   ▒ 2–4   ▓ 5–8   █ 9+\n\n{} public repositories",
                s(v, "bio"),
                v["repositories"]["totalCount"]
            ),
            Target::new("repos"),
        ))
    }
    pub async fn browse(&self, t: &Target) -> Reply<Vec<Item>> {
        let r = &t.repo;
        let n = t.id;
        let k = t.kind.as_str();
        let root = format!("repos/{r}");
        let link = |kind: &str| {
            let mut next = Target::new(kind).repo(r);
            next.reference = t.reference.clone();
            next
        };
        let reference = if t.reference.is_empty() {
            String::new()
        } else {
            format!("?ref={}", enc(&t.reference))
        };
        let user = if self.account.is_empty() {
            &self.public
        } else {
            &self.account
        };
        let mut out = vec![];
        match k {
            "overview" => {
                for (view, count) in [
                    ("issues", 3),
                    ("prs", 3),
                    ("inbox", 3),
                    ("actions", 2),
                    ("activity", 3),
                ] {
                    let mut dest = Target::new(view);
                    if view == "actions" {
                        dest.repo = r.to_string()
                    }
                    if view == "issues" || view == "prs" {
                        dest.path = "is:open".into()
                    }
                    match Box::pin(self.browse(&dest)).await {
                        Ok(mut list) => {
                            if view == "inbox" {
                                list.retain(|i| i.meta.starts_with("Unread"))
                            }
                            if view == "actions" {
                                list.retain(|i| i.next.kind == "run")
                            }
                            if list.is_empty() {
                                out.push(Item::new("No items", view, "Open module", dest))
                            } else {
                                out.extend(list.into_iter().take(count))
                            }
                        }
                        Err(msg) => out.push(Item::new(msg, view, "Enter to retry", dest)),
                    }
                }
            }
            "repos" | "stars" | "find" => {
                let url = if k == "find" {
                    format!("search/repositories?q={}", enc(&t.path))
                } else if k == "stars" {
                    format!("users/{user}/starred?per_page=80")
                } else if self.account.is_empty() {
                    format!("users/{user}/repos?sort=updated&per_page=80")
                } else {
                    "user/repos?sort=updated&per_page=80".into()
                };
                let v = self.get(&url).await?;
                let list = if k == "find" { &v["items"] } else { &v };
                out.extend(rows(list).iter().map(projects::repo))
            }
            "repo" | "about" => return self.project(t).await,
            "readme" | "file" => {
                let path = if k == "readme" {
                    "readme".into()
                } else {
                    format!(
                        "contents/{}",
                        t.path.split('/').map(enc).collect::<Vec<_>>().join("/")
                    )
                };
                let v = self.get(&format!("{root}/{path}{reference}")).await?;
                let body = decode(&v)?;
                out.push(plain(s(&v, "name"), r, body))
            }
            "tree" => {
                let p = t.path.split('/').map(enc).collect::<Vec<_>>().join("/");
                let v = self.get(&format!("{root}/contents/{p}{reference}")).await?;
                for x in rows(&v) {
                    let folder = x["type"] == "dir";
                    out.push(Item::new(
                        format!("{}  {}", if folder { "▸" } else { "▫" }, s(x, "name")),
                        if folder {
                            "Folder".into()
                        } else {
                            format!("{} bytes", num(x, "size"))
                        },
                        s(x, "path"),
                        link(if folder { "tree" } else { "file" }).path(s(x, "path")),
                    ))
                }
            }
            "branches" | "tags" | "commits" | "releases" => {
                let suffix = if k == "commits" && !t.reference.is_empty() {
                    format!("&sha={}", enc(&t.reference))
                } else {
                    String::new()
                };
                let v = self.get(&format!("{root}/{k}?per_page=60{suffix}")).await?;
                for x in rows(&v) {
                    match k {
                        "branches" => {
                            let name = s(x, "name");
                            let mut dest = Target::new("repo").repo(r);
                            dest.reference = name.clone();
                            out.push(Item::new(
                                &name,
                                if name == t.reference {
                                    "Current"
                                } else {
                                    "Branch"
                                },
                                s(&x["commit"], "sha"),
                                dest,
                            ));
                        }
                        "commits" => out.push(plain(
                            s(&x["commit"], "message")
                                .lines()
                                .next()
                                .unwrap_or("Commit"),
                            format!(
                                "{}  ·  {}",
                                s(x, "sha").chars().take(8).collect::<String>(),
                                s(&x["commit"]["author"], "name")
                            ),
                            format!("{}\n{}", s(x, "sha"), s(&x["commit"], "message")),
                        )),
                        "releases" => {
                            out.push(plain(s(x, "tag_name"), s(x, "name"), s(x, "body")));
                            for asset in rows(&x["assets"]) {
                                out.push(Item::new(
                                    s(asset, "name"),
                                    "Release asset",
                                    format!("{} bytes · D download", num(asset, "size")),
                                    link("asset").id(num(asset, "id")).path(s(asset, "name")),
                                ))
                            }
                        }
                        _ => out.push(plain(s(x, "name"), k, s(&x["commit"], "sha"))),
                    }
                }
            }
            "issues" | "prs" => {
                let kind = if k == "prs" { "pr" } else { "issue" };
                let scope = if r.is_empty() {
                    format!("author:{user}")
                } else {
                    format!("repo:{r}")
                };
                let q = enc(&format!("is:{kind} {scope} {}", t.path));
                let v = self
                    .get(&format!("search/issues?q={q}&sort=updated&per_page=60"))
                    .await?;
                out.extend(rows(&v["items"]).iter().map(|v| ticket(v, kind)))
            }
            "issue" | "pr" => {
                let v = self.get(&format!("{root}/issues/{n}")).await?;
                let mut card = ticket(&v, k);
                card.next = Target::default();
                out.push(card);
                let mut tabs = vec![("Conversation", "comments")];
                if k == "pr" {
                    tabs.extend([
                        ("Changed files and patches", "files"),
                        ("Reviews", "reviews"),
                        ("Inline comments", "inline"),
                        ("CI checks", "checks"),
                    ])
                }
                for (title, kind) in tabs {
                    out.push(Item::new(
                        title,
                        format!("{r} #{n}"),
                        "Enter to inspect",
                        link(kind).id(n),
                    ))
                }
            }
            "comments" | "reviews" | "inline" | "files" | "checks" => {
                let mut path = match k {
                    "comments" => format!("issues/{n}/comments"),
                    "inline" => format!("pulls/{n}/comments"),
                    "checks" => {
                        let pr = self.get(&format!("{root}/pulls/{n}")).await?;
                        format!("commits/{}/check-runs", s(&pr["head"], "sha"))
                    }
                    _ => format!("pulls/{n}/{k}"),
                };
                path.push_str("?per_page=100");
                let v = self.get(&format!("{root}/{path}")).await?;
                for x in rows(if k == "checks" { &v["check_runs"] } else { &v }) {
                    out.push(match k {
                        "files" => plain(
                            s(x, "filename"),
                            format!("+{}   -{}", x["additions"], x["deletions"]),
                            x["patch"].as_str().unwrap_or("No patch supplied"),
                        ),
                        "checks" => plain(s(x, "name"), state(x), s(x, "details_url")),
                        _ => plain(
                            format!("@{}  {}", s(&x["user"], "login"), s(x, "state")),
                            format!("{} {}", s(x, "path"), s(x, "created_at")),
                            s(x, "body"),
                        ),
                    })
                }
            }
            "actions" | "workflows" | "runs" | "run" | "artifacts" => return self.actions(t).await,
            "activity" => {
                for x in rows(&self.get(&format!("users/{user}/events/public")).await?) {
                    let name = s(&x["repo"], "name");
                    out.push(Item::new(
                        &name,
                        s(x, "type"),
                        s(x, "created_at"),
                        Target::new("repo").repo(&name),
                    ))
                }
            }
            "job" => {
                let job = self.get(&format!("{root}/actions/jobs/{n}")).await?;
                let status = state(&job);
                let mut body = String::new();
                for step in rows(&job["steps"]) {
                    body += &format!("{}  {}\n", state(step), s(step, "name"))
                }
                if job["status"] == "completed" && !self.account.is_empty() {
                    body.push_str("\n");
                    match gh(&["run", "view", "--repo", r, "--job", &n.to_string(), "--log"]).await
                    {
                        Ok(log) => body.extend(
                            log.chars()
                                .filter(|c| !c.is_control() || *c == '\n' || *c == '\t'),
                        ),
                        Err(e) => body.push_str(&e),
                    }
                } else {
                    body.push_str("\nWatch steps with w. Full logs require gh after completion.")
                }
                out.push(plain(s(&job, "name"), status, body))
            }
            "inbox" => {
                if self.account.is_empty() {
                    return Err("Inbox requires gh authentication".into());
                }
                for v in rows(&self.get("notifications?all=true&per_page=80").await?) {
                    let sub = &v["subject"];
                    let repo = s(&v["repository"], "full_name");
                    let id = s(sub, "url")
                        .rsplit('/')
                        .next()
                        .and_then(|n| n.parse().ok())
                        .unwrap_or(0);
                    let dest = match sub["type"].as_str() {
                        Some("Issue") => "issue",
                        Some("PullRequest") => "pr",
                        Some("CheckSuite" | "WorkflowRun") => "actions",
                        _ => "repo",
                    };
                    let next = Target::new(dest).repo(&repo).id(id).path(s(v, "id"));
                    out.push(Item::new(
                        s(sub, "title"),
                        format!(
                            "{} · {}",
                            if v["unread"] == true {
                                "Unread"
                            } else {
                                "Read"
                            },
                            s(v, "reason")
                        ),
                        format!("{repo}\n{}\n{}", s(sub, "type"), s(v, "updated_at")),
                        next,
                    ));
                }
            }
            _ => return Err("Choose a repository first".into()),
        }
        Ok(out)
    }
    async fn actions(&self, t: &Target) -> Reply<Vec<Item>> {
        let r = &t.repo;
        if r.is_empty() {
            return Err("Select a repository in Repositories, then Actions".into());
        }
        let root = format!("repos/{r}/actions");
        let mut list = vec![];
        let next = |k: &str| Target::new(k).repo(r);
        let n = t.id;
        let (path, key) = match t.kind.as_str() {
            "workflows" => ("workflows".into(), "workflows"),
            "run" => (format!("runs/{n}/jobs"), "jobs"),
            "artifacts" => (format!("runs/{n}/artifacts"), "artifacts"),
            "runs" => (format!("workflows/{n}/runs"), "workflow_runs"),
            _ => ("runs".into(), "workflow_runs"),
        };
        if t.kind == "actions" {
            list.push(Item::new(
                "Workflows",
                r,
                "Select a workflow to view its history.",
                next("workflows"),
            ))
        }
        if t.kind == "run" {
            list.push(Item::new(
                "Artifacts",
                format!("Run {n}"),
                "Download available archives.",
                next("artifacts").id(n),
            ))
        }
        let v = self.get(&format!("{root}/{path}?per_page=60")).await?;
        for x in rows(&v[key]) {
            let id = num(x, "id");
            list.push(match key {
                "workflows" => Item::new(
                    s(x, "name"),
                    s(x, "state"),
                    s(x, "path"),
                    next("runs").id(id),
                ),
                "jobs" => {
                    let mut body = String::new();
                    for step in rows(&x["steps"]) {
                        body += &format!(
                            "{}  {}  {}\n",
                            state(step),
                            s(step, "name"),
                            duration(step, "started_at", "completed_at")
                        )
                    }
                    Item::new(
                        s(x, "name"),
                        format!(
                            "{}  ·  {}",
                            state(x),
                            duration(x, "started_at", "completed_at")
                        ),
                        body,
                        next("job").id(id),
                    )
                }
                "artifacts" => Item::new(
                    s(x, "name"),
                    if x["expired"] == true {
                        "Expired"
                    } else {
                        "D download"
                    },
                    format!("{} bytes", x["size_in_bytes"]),
                    next("archive").id(id).path(s(x, "name")),
                ),
                _ => Item::new(
                    s(x, "display_title"),
                    format!(
                        "{} · {} · {}",
                        state(x),
                        s(x, "head_branch"),
                        duration(x, "run_started_at", "updated_at")
                    ),
                    format!(
                        "{}\n{}\n{}",
                        s(x, "name"),
                        s(x, "created_at"),
                        s(x, "html_url")
                    ),
                    next("run").id(id),
                ),
            });
        }
        Ok(list)
    }
}
fn decode(v: &V) -> Reply<String> {
    let data = base64::engine::general_purpose::STANDARD
        .decode(s(v, "content").replace('\n', ""))
        .map_err(|_| "Invalid file")?;
    if data.is_empty() && num(v, "size") > 0 {
        return Err("File exceeds inline preview limit".into());
    }
    let text = String::from_utf8(data).map_err(|_| "Binary file")?;
    Ok(text
        .chars()
        .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
        .collect())
}
