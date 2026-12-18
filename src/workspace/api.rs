use super::*;
use serde_json::Value;
use std::process::Stdio;
use tokio::{process::Command, time::timeout};

pub type Reply<T> = std::result::Result<T, String>;
pub async fn gh(args: &[&str]) -> Reply<String> {
    let mut cmd = Command::new("gh");
    cmd.args(args)
        .env("GH_HOST", "github.com")
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_PAGER", "cat")
        .env_remove("GH_DEBUG")
        .stdin(Stdio::null())
        .kill_on_drop(true);
    let result = timeout(Duration::from_secs(25), cmd.output())
        .await
        .map_err(|_| "GitHub timeout")?
        .map_err(|_| "gh unavailable")?;
    if !result.status.success() {
        let err = String::from_utf8_lossy(&result.stderr);
        return Err(if err.contains("401") || err.contains("login") {
            "Authentication required / expired"
        } else if err.contains("rate limit") {
            "GitHub rate limited"
        } else if err.contains("403") {
            "Permission denied"
        } else if err.contains("404") {
            "Not found or no access"
        } else {
            "GitHub request failed"
        }
        .into());
    }
    if result.stdout.len() > 6_000_000 {
        return Err("Response too large".into());
    }
    Ok(String::from_utf8_lossy(&result.stdout).into_owned())
}
pub async fn identity() -> Reply<String> {
    let name = gh(&["api", "user", "--jq", ".login"])
        .await?
        .trim()
        .to_string();
    if !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        Ok(name)
    } else {
        Err("Invalid GitHub account".into())
    }
}
#[derive(Clone)]
pub struct Api {
    pub client: reqwest::Client,
    pub account: String,
    pub public: String,
}
impl Api {
    pub async fn get(&self, path: &str) -> Reply<Value> {
        let raw = if self.account.is_empty() {
            let res = self
                .client
                .get(format!("https://api.github.com/{path}"))
                .send()
                .await
                .map_err(|_| "Offline")?;
            match res.status().as_u16() {
                200 => {}
                403 | 429 => return Err("Rate limited or private".into()),
                _ => return Err("Public resource unavailable".into()),
            }
            let bytes = res.bytes().await.map_err(|_| "Offline")?;
            if bytes.len() > 6_000_000 {
                return Err("Response too large".into());
            }
            String::from_utf8_lossy(&bytes).into_owned()
        } else {
            gh(&["api", path]).await?
        };
        serde_json::from_str(&raw).map_err(|_| "Invalid GitHub response".into())
    }
    pub async fn load(&self, t: &Target) -> Reply<Vec<Item>> {
        match t.kind.as_str() {
            "hub" => {
                if !self.account.is_empty()
                    && let Ok(profile) = self.graph().await
                {
                    return Ok(vec![profile]);
                }
                let v = self
                    .get(
                        if self.account.is_empty() {
                            format!("users/{}", self.public)
                        } else {
                            "user".into()
                        }
                        .as_str(),
                    )
                    .await?;
                Ok(vec![Item::new(
                    format!("@{}", s(&v, "login")),
                    s(&v, "name"),
                    format!(
                        "{}\n\n{} public repositories · {} followers",
                        s(&v, "bio"),
                        v["public_repos"],
                        v["followers"]
                    ),
                    Target::new("repos"),
                )])
            }
            _ => self.browse(t).await,
        }
    }
}
pub fn s(v: &Value, key: &str) -> String {
    v[key]
        .as_str()
        .unwrap_or_default()
        .chars()
        .filter(|c| !c.is_control() || *c == '\n')
        .collect()
}
