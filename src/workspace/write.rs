//! A proposal is inert until the explicit confirmation key. Never pass prose to a shell.
use super::*;
use serde_json::{Value, json};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    os::unix::fs::OpenOptionsExt,
    process::Stdio,
};
use tokio::io::AsyncWriteExt;

enum Operation {
    Request(&'static str, String, Value),
    Switch(String),
    Checkout(String, u64, PathBuf),
    Clone(String, PathBuf),
    Download(String, PathBuf),
}
pub struct Plan {
    account: String,
    pub preview: String,
    op: Operation,
}
fn file(dir: &std::path::Path) -> PathBuf {
    dir.join(format!("draft-{}.md", std::process::id()))
}
fn editor(a: &App, initial: &str) -> Result<String> {
    let path = file(&a.store.dir);
    let mut f = OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&path)?;
    let result = (|| -> Result<String> {
        f.write_all(initial.as_bytes())?;
        drop(f);
        let editor = env::var("EDITOR").unwrap_or_else(|_| "nvim".into());
        let mut parts = editor.split_whitespace();
        let mut cmd = Command::new(parts.next().ok_or("Empty EDITOR")?);
        if !cmd.args(parts).arg(&path).status()?.success() {
            return Err("Editor cancelled".into());
        }
        let text = fs::read_to_string(&path)?;
        if text.trim().is_empty() || text.trim() == initial.trim() {
            return Err("Draft unchanged".into());
        }
        Ok(text.trim().to_string())
    })();
    fs::remove_file(path)?;
    result
}
pub fn source(a: &App) -> Result<()> {
    let path = file(&a.store.dir);
    let item = a.selected().ok_or("Select a file")?;
    let mut f = OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&path)?;
    let result = (|| -> Result<()> {
        f.write_all(item.body.as_bytes())?;
        drop(f);
        let mut cmd = if a.page.kind == "files" && std::path::Path::new("/usr/bin/delta").exists() {
            Command::new("delta")
        } else {
            let mut bat = Command::new(if std::path::Path::new("/usr/bin/batcat").exists() {
                "batcat"
            } else {
                "bat"
            });
            bat.arg("--paging=always")
                .arg(format!("--file-name={}", item.title));
            bat
        };
        cmd.arg(&path).status()?;
        Ok(())
    })();
    fs::remove_file(path)?;
    result
}
fn payload(action: &str, text: &str) -> Result<Value> {
    match action {
        "New issue" | "Edit issue" => {
            let (title, body) = text.split_once('\n').unwrap_or((text, ""));
            Ok(json!({"title":title,"body":body.trim()}))
        }
        "New PR" => {
            let mut lines = text.splitn(4, '\n');
            let title = lines.next().unwrap_or_default();
            let head = lines.next().ok_or("Line 2 must be head branch")?;
            let base = lines.next().ok_or("Line 3 must be base branch")?;
            if [head, base, title].iter().any(|s| s.trim().is_empty()) {
                return Err("Expected title, head, base and body".into());
            }
            Ok(
                json!({"title":title,"head":head,"base":base,"body":lines.next().unwrap_or_default()}),
            )
        }
        "Dispatch" => {
            let v: Value =
                serde_json::from_str(text).map_err(|_| "Expected JSON ref and inputs")?;
            if !v["ref"].is_string() || !v["inputs"].is_object() {
                return Err("Expected ref and inputs".into());
            }
            Ok(json!({"ref":v["ref"],"inputs":v["inputs"]}))
        }
        "Review" => Ok(json!({"event":"COMMENT","body":text})),
        _ => Ok(json!({"body":text})),
    }
}
impl Plan {
    pub fn build(a: &App, action: &str) -> Result<Self> {
        if a.offline || a.checking {
            return Err("Connect first".into());
        }
        let account = a.api.account.clone();
        if account.is_empty() && !matches!(action, "Switch account" | "Clone" | "Download") {
            return Err("Sign in using gh first".into());
        }
        let mut t = a.page.clone();
        if matches!(action, "Mark read" | "Download" | "Clone") {
            t = a.selected().ok_or("Choose an item")?.next.clone()
        }
        let r = &t.repo;
        let n = t.id;
        if action != "Switch account" && !local::repo_name(r) {
            return Err("Select a repository first".into());
        }
        let root = format!("repos/{r}");
        let op = match action {
            "Switch account" => {
                let name = a.input.trim();
                if name.is_empty()
                    || name.starts_with('-')
                    || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                {
                    return Err("Invalid login".into());
                }
                Operation::Switch(name.into())
            }
            "Clone" => {
                let dest = env::current_dir()?.join(r.split('/').next_back().unwrap());
                if dest.exists() {
                    return Err("Clone destination already exists".into());
                }
                Operation::Clone(r.clone(), dest)
            }
            "Checkout" => {
                let path = a
                    .store
                    .paths()
                    .into_iter()
                    .find(|p| local::origin(p).as_ref() == Some(r))
                    .ok_or("No matching local worktree")?;
                Operation::Checkout(r.clone(), n, path)
            }
            "Download" if matches!(t.kind.as_str(), "archive" | "asset") => {
                let (path, name) = if t.kind == "archive" {
                    (
                        format!("{root}/actions/artifacts/{n}/zip"),
                        format!("artifact-{n}.zip"),
                    )
                } else {
                    (format!("{root}/releases/assets/{n}"), t.path.clone())
                };
                if name.is_empty()
                    || name == "."
                    || name == ".."
                    || name.contains('/')
                    || name.contains(char::is_control)
                {
                    return Err("Unsafe filename".into());
                }
                Operation::Download(path, env::current_dir()?.join(name))
            }
            "Mark read" => {
                let thread = t.path.parse::<u64>()?;
                Operation::Request(
                    "PATCH",
                    format!("notifications/threads/{thread}"),
                    Value::Null,
                )
            }
            "Close" | "Reopen" => Operation::Request(
                "PATCH",
                format!("{root}/issues/{n}"),
                json!({"state":if action=="Close"{"closed"}else{"open"}}),
            ),
            "Merge" => Operation::Request(
                "PUT",
                format!("{root}/pulls/{n}/merge"),
                json!({"merge_method":"merge"}),
            ),
            "Cancel run" | "Rerun failed" => Operation::Request(
                "POST",
                format!(
                    "{root}/actions/runs/{n}/{}",
                    if action == "Cancel run" {
                        "cancel"
                    } else {
                        "rerun-failed-jobs"
                    }
                ),
                Value::Null,
            ),
            "New issue" | "Edit issue" | "New PR" | "Comment" | "Review" | "Dispatch" => {
                let mut seed = String::new();
                let path = match action {
                    "New issue" => "issues".into(),
                    "Edit issue" => {
                        let item = a.cards.first().ok_or("Load issue first")?;
                        let author = item.body.split_whitespace().next().unwrap_or("");
                        if author != format!("@{account}") {
                            return Err("Only your own issues can be edited".into());
                        }
                        seed = format!(
                            "{}\n\n{}",
                            item.title.split_once(' ').map_or("", |v| v.1),
                            item.body
                                .split_once("\n\n")
                                .and_then(|(_, s)| s.rsplit_once("\n\n"))
                                .map_or("", |v| v.0)
                        );
                        format!("issues/{n}")
                    }
                    "New PR" => {
                        seed = "Title\nhead-branch\nbase-branch\n\nDescription".into();
                        "pulls".into()
                    }
                    "Dispatch" => {
                        seed = "{\n  \"ref\": \"main\",\n  \"inputs\": {}\n}".into();
                        format!("actions/workflows/{n}/dispatches")
                    }
                    "Review" => format!("pulls/{n}/reviews"),
                    _ => format!("issues/{n}/comments"),
                };
                let text = editor(a, &seed)?;
                Operation::Request(
                    if action == "Edit issue" {
                        "PATCH"
                    } else {
                        "POST"
                    },
                    format!("{root}/{path}"),
                    payload(action, &text)?,
                )
            }
            _ => return Err("Action unavailable here".into()),
        };
        let detail = match &op {
            Operation::Request(method, endpoint, body) => format!(
                "{method} {endpoint}\n\n{}",
                if body.is_null() {
                    String::new()
                } else {
                    serde_json::to_string_pretty(body)?
                }
            ),
            Operation::Switch(name) => format!("Change active gh account globally to @{name}"),
            Operation::Checkout(_, id, p) => {
                format!("Switch local worktree {} to PR #{id}", p.display())
            }
            Operation::Clone(_, p) => format!("Clone into {}", p.display()),
            Operation::Download(path, p) => format!("{path}\nSave to {}", p.display()),
        };
        let preview = format!(
            "{action}  ·  @{}\n{r}\n{detail}",
            if account.is_empty() {
                "public"
            } else {
                &account
            }
        );
        Ok(Self {
            account,
            preview,
            op,
        })
    }
    pub async fn send(self) -> api::Reply<bool> {
        let switched = matches!(self.op, Operation::Switch(_));
        if !self.account.is_empty() && api::identity().await? != self.account {
            return Err("Account changed · cancelled".into());
        }
        let mut cmd = tokio::process::Command::new("gh");
        let mut body = None;
        let mut partial = None;
        match self.op {
            Operation::Switch(name) => {
                cmd.args([
                    "auth",
                    "switch",
                    "--hostname",
                    "github.com",
                    "--user",
                    &name,
                ]);
            }
            Operation::Request(method, path, data) => {
                cmd.args(["api", "-X", method, &path]);
                if !data.is_null() {
                    cmd.args(["--input", "-"]);
                    body = Some(data.to_string());
                }
            }
            Operation::Checkout(repo, id, path) => {
                cmd.current_dir(path)
                    .args(["pr", "checkout", &id.to_string(), "--repo", &repo]);
            }
            Operation::Clone(repo, dest) => {
                if self.account.is_empty() {
                    cmd = tokio::process::Command::new("git");
                    cmd.args(["clone", "--", &format!("https://github.com/{repo}.git")]);
                } else {
                    cmd.args(["repo", "clone", &repo]);
                }
                cmd.arg(dest);
            }
            Operation::Download(path, dest) => {
                let f = OpenOptions::new()
                    .mode(0o600)
                    .create_new(true)
                    .write(true)
                    .open(&dest)
                    .map_err(|_| "Cannot create destination")?;
                if self.account.is_empty() {
                    cmd = tokio::process::Command::new("curl");
                    cmd.args([
                        "-fsSL",
                        "-H",
                        "Accept: application/octet-stream",
                        &format!("https://api.github.com/{path}"),
                    ]);
                } else {
                    cmd.args(["api", "-H", "Accept: application/octet-stream", &path]);
                }
                cmd.stdout(f);
                partial = Some(dest);
            }
        }
        if partial.is_none() {
            cmd.stdout(Stdio::null());
        }
        cmd.env("GH_HOST", "github.com")
            .env_remove("GH_DEBUG")
            .env("GH_PROMPT_DISABLED", "1")
            .env("GIT_TERMINAL_PROMPT", "0")
            .stderr(Stdio::null())
            .kill_on_drop(true);
        let mut child = cmd
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|_| "Command unavailable")?;
        if let Some(mut stdin) = child.stdin.take()
            && let Some(data) = body
        {
            stdin
                .write_all(data.as_bytes())
                .await
                .map_err(|_| "Unable to send request")?
        }
        let result = child.wait().await;
        if !result.is_ok_and(|s| s.success()) {
            if let Some(p) = partial {
                let _ = fs::remove_file(p);
            }
            return Err("Action failed · verify permissions, target and current state".into());
        }
        Ok(switched)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bodies() {
        assert_eq!(payload("Review", "Text").unwrap()["event"], "COMMENT");
        assert!(payload("New PR", "Only title").is_err());
        assert_eq!(
            payload("New PR", "Title\nfeature\nmain\nNote").unwrap()["head"],
            "feature"
        );
        assert!(payload("Dispatch", "{}").is_err());
    }
}
