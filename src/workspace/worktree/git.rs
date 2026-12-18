//! Porcelain v2 is NUL-delimited. Display names never become pathspecs.
use std::{
    ffi::{OsStr, OsString},
    os::unix::ffi::OsStringExt,
    path::Path,
    process::Stdio,
};
use tokio::{
    io::{AsyncRead, AsyncReadExt},
    process::Command,
};
pub type Reply<T> = Result<T, String>;
pub fn clean(data: &[u8]) -> String {
    String::from_utf8_lossy(data)
        .chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .collect()
}
async fn limited(mut stream: impl AsyncRead + Unpin, limit: u64) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    (&mut stream)
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .await?;
    if bytes.len() > limit as usize {
        tokio::io::copy(&mut stream, &mut tokio::io::sink()).await?;
    }
    Ok(bytes)
}
async fn command(path: &Path, args: &[impl AsRef<OsStr>], patch: bool) -> Reply<Vec<u8>> {
    let mut cmd = Command::new("git");
    // stash internally passes Git pathspec magic when cleaning untracked files.
    if args
        .first()
        .is_some_and(|v| matches!(v.as_ref().to_str(), Some("add" | "rm" | "restore" | "diff")))
    {
        cmd.arg("--literal-pathspecs");
    }
    cmd.current_dir(path)
        .args([
            "--no-pager",
            "-c",
            "color.ui=false",
            "-c",
            "maintenance.auto=false",
            "-c",
            "gc.auto=0",
            "-c",
            "http.lowSpeedLimit=1",
            "-c",
            "http.lowSpeedTime=45",
        ])
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let mut child = cmd.spawn().map_err(|e| e.to_string())?;
    let limit = if patch { 262144 } else { 4194304 };
    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    let (status, mut data, err) =
        tokio::try_join!(child.wait(), limited(stdout, limit), limited(stderr, 8192))
            .map_err(|e| e.to_string())?;
    if !status.success()
        && !(patch && status.code() == Some(1) && args.iter().any(|a| a.as_ref() == "--no-index"))
    {
        let msg = clean(&err);
        let reason = msg
            .lines()
            .find(|s| !s.is_empty() && !s.contains("://") && !s.contains('@'))
            .unwrap_or("Git failed · check permissions and remote");
        return Err(reason.chars().take(220).collect());
    }
    if data.len() > limit as usize {
        if !patch {
            return Err("Large repository · use L for Advanced Mode".into());
        }
        data.extend_from_slice(b"\n[Preview limited to 256 KiB]");
    }
    Ok(data)
}
pub async fn text(p: &Path, args: &[&str]) -> Reply<String> {
    command(p, args, false)
        .await
        .map(|b| clean(&b).trim_end().into())
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    pub group: usize,
    pub code: char,
    pub path: OsString,
    pub old: Option<OsString>,
}
impl File {
    pub fn label(&self) -> String {
        let display = |p: &OsString| {
            let mut out = String::new();
            for c in p.to_string_lossy().chars() {
                if c.is_control() {
                    out.extend(c.escape_default())
                } else {
                    out.push(c)
                }
            }
            out
        };
        let name = display(&self.path);
        if let Some(old) = &self.old {
            format!("{} → {name}", display(old))
        } else {
            name
        }
    }
    pub fn paths(&self) -> impl Iterator<Item = &OsString> {
        self.old.iter().chain(std::iter::once(&self.path))
    }
}
#[derive(Default)]
pub struct State {
    pub head: String,
    pub branch: String,
    pub upstream: String,
    pub ahead: usize,
    pub behind: usize,
    pub stash: usize,
    pub files: Vec<File>,
    pub commits: Vec<Commit>,
}
pub struct Commit {
    pub oid: String,
    pub author: String,
    pub when: String,
    pub title: String,
    pub mark: &'static str,
}
pub fn parse_status(data: &[u8]) -> Reply<State> {
    let mut s = State::default();
    let mut rows = data.split(|b| *b == 0).filter(|v| !v.is_empty());
    while let Some(row) = rows.next() {
        if row.starts_with(b"# ") {
            let line = clean(row);
            let mut v = line.split_whitespace().skip(1);
            let key = v.next().unwrap_or_default();
            let value = v.next().unwrap_or_default();
            match key {
                "branch.oid" if value != "(initial)" => s.head = value.into(),
                "branch.head" => s.branch = value.into(),
                "branch.upstream" => s.upstream = value.into(),
                "branch.ab" => {
                    s.ahead = value.parse().unwrap_or(0);
                    s.behind = v
                        .next()
                        .unwrap_or_default()
                        .trim_start_matches('-')
                        .parse()
                        .unwrap_or(0)
                }
                "stash" => s.stash = value.parse().unwrap_or(0),
                _ => {}
            }
            continue;
        }
        let fields = match row[0] {
            b'1' => 9,
            b'2' => 10,
            b'u' => 11,
            b'?' => 2,
            _ => continue,
        };
        let path = row
            .splitn(fields, |b| *b == b' ')
            .nth(fields - 1)
            .ok_or("Malformed status")?;
        let old = if row[0] == b'2' {
            Some(OsString::from_vec(
                rows.next().ok_or("Missing rename")?.to_vec(),
            ))
        } else {
            None
        };
        let mut add = |group, code| {
            s.files.push(File {
                group,
                code,
                path: OsString::from_vec(path.to_vec()),
                old: if code == 'R' { old.clone() } else { None },
            })
        };
        match row[0] {
            b'?' => add(2, '?'),
            b'u' => add(3, '!'),
            _ => {
                for (i, &code) in row[2..4].iter().enumerate() {
                    if code != b'.' {
                        add(i, code as char)
                    }
                }
            }
        }
    }
    s.files.sort_by_key(|f| f.group);
    Ok(s)
}
pub async fn status(p: &Path) -> Reply<State> {
    parse_status(
        &command(
            p,
            &[
                "status",
                "--porcelain=v2",
                "--branch",
                "--show-stash",
                "--untracked-files=all",
                "-z",
            ],
            false,
        )
        .await?,
    )
}
pub async fn load(p: &Path) -> Reply<State> {
    let mut s = status(p).await?;
    if s.head.is_empty() {
        return Ok(s);
    }
    let raw = command(
        p,
        &[
            "log",
            "-80",
            "-z",
            "--format=%H%x00%an%x00%ar%x00%s",
            &s.head,
            "--",
        ],
        false,
    )
    .await?;
    let local = if s.ahead > 0 {
        text(
            p,
            &["rev-list", "-80", &s.head, "--not", "@{upstream}", "--"],
        )
        .await?
    } else {
        String::new()
    };
    let fields = raw.split(|b| *b == 0).collect::<Vec<_>>();
    for row in fields.chunks_exact(4) {
        let oid = clean(row[0]);
        let mark = if s.upstream.is_empty() {
            "Local"
        } else if local.lines().any(|h| h == oid) {
            "Unpushed"
        } else {
            "Synced"
        };
        s.commits.push(Commit {
            oid,
            author: clean(row[1]),
            when: clean(row[2]),
            title: clean(row[3]),
            mark,
        })
    }
    Ok(s)
}
pub fn args(words: &[&str]) -> Vec<OsString> {
    words.iter().map(OsString::from).collect()
}
pub async fn patch(p: &Path, argv: &[OsString]) -> Reply<String> {
    let data = command(p, argv, true).await?;
    Ok(if data.is_empty() {
        "No textual changes".into()
    } else {
        clean(&data)
    })
}
pub struct Plan {
    pub label: String,
    pub preview: String,
    pub argv: Vec<OsString>,
    pub guard: Option<(Vec<OsString>, Vec<u8>)>,
}
impl Plan {
    pub fn new(label: &str, description: impl Into<String>, argv: Vec<OsString>) -> Self {
        Self {
            label: label.into(),
            preview: description.into(),
            argv,
            guard: None,
        }
    }
    pub async fn guard(mut self, p: &Path, check: Vec<OsString>) -> Reply<Self> {
        let output = command(p, &check, false).await?;
        self.guard = Some((check, output));
        Ok(self)
    }
    pub async fn execute(&self, p: &Path) -> Reply<()> {
        if let Some((check, expected)) = &self.guard
            && command(p, check, false).await? != *expected
        {
            return Err("Selection changed · refresh and review again".into());
        }
        command(p, &self.argv, false).await.map(|_| ())
    }
}
pub async fn commit(p: &Path) -> Reply<Plan> {
    let guard = args(&["diff", "--cached", "--raw", "--no-abbrev", "-z"]);
    let mut plan = Plan::new("Commit", "", args(&["commit", "-m"]))
        .guard(p, guard)
        .await?;
    if plan.guard.as_ref().unwrap().1.is_empty() {
        return Err("Stage changes before committing".into());
    }
    let author = text(p, &["var", "GIT_AUTHOR_IDENT"]).await?;
    let stat = text(
        p,
        &[
            "diff",
            "--cached",
            "--stat",
            "--no-ext-diff",
            "--no-textconv",
        ],
    )
    .await?;
    plan.preview = format!(
        "{}>\n\n{stat}",
        author.split('>').next().unwrap_or_default()
    );
    Ok(plan)
}
pub async fn remote(p: &Path, label: &str) -> Reply<Plan> {
    let s = status(p).await?;
    if s.branch.starts_with('(') && label != "Fetch" {
        return Err("Switch to a branch first".into());
    }
    let branch = format!("refs/heads/{}", s.branch);
    let info = text(
        p,
        &[
            "for-each-ref",
            "--format=%(upstream:remotename) %(upstream:remoteref)",
            &branch,
        ],
    )
    .await?;
    let (remote, target) = info
        .lines()
        .next()
        .and_then(|s| s.split_once(' '))
        .unwrap_or(("origin", &branch));
    if remote.starts_with('-') || !target.starts_with("refs/heads/") {
        return Err("Choose a branch in Advanced Mode".into());
    }
    let url = if label == "Push" {
        text(p, &["remote", "get-url", "--push", remote]).await?
    } else {
        text(p, &["remote", "get-url", remote]).await?
    };
    let safe = if let Ok(mut u) = reqwest::Url::parse(&url) {
        let _ = u.set_username("");
        let _ = u.set_password(None);
        u.set_query(None);
        u.set_fragment(None);
        u.to_string()
    } else {
        url.rsplit('@').next().unwrap_or_default().to_string()
    };
    let mut preview = format!("{label} · {remote}\n{safe}\n{} → {target}", s.branch);
    let argv = match label {
        "Push" => {
            if safe.contains("github.com") {
                let account = super::super::api::identity()
                    .await
                    .unwrap_or_else(|_| "unavailable".into());
                preview += &format!(
                    "\ngh account · {account}\nGit uses your configured SSH or credential helper."
                );
            }
            args(&[
                "push",
                "--no-force",
                "--set-upstream",
                remote,
                &format!("{branch}:{target}"),
            ])
        }
        "Pull" => {
            preview += "\nFast-forward only";
            args(&["pull", "--ff-only", remote, target])
        }
        _ => args(&["fetch", remote]),
    };
    Plan::new(label, preview, argv)
        .guard(p, args(&["status", "--porcelain=v2", "-z", "--branch"]))
        .await
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nul_paths_and_both_sides() {
        let raw=b"# branch.oid (initial)\0# branch.head trunk\0# branch.ab +3 -2\0# stash 1\01 MM N... 100644 100644 100644 abc abc spaced file\02 R. N... 100644 100644 100644 abc abc R100 new\0old\0? :[g]*\xff\0";
        let s = parse_status(raw).unwrap();
        assert!(s.head.is_empty());
        assert_eq!((s.ahead, s.behind, s.stash), (3, 2, 1));
        assert_eq!(s.files.len(), 4);
        assert_eq!(s.files[0].path, "spaced file");
        assert_eq!(s.files[1].paths().count(), 2);
        assert_eq!(s.files[2].group, 1);
        assert_eq!(s.files[3].path.clone().into_vec(), b":[g]*\xff");
    }
}
