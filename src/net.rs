use crate::{
    db::Feed,
    parse::{self, Article},
};
use reqwest::{Client, header::*};
use std::time::{Duration, SystemTime};

pub struct Update {
    pub data: Option<(String, Vec<Article>)>,
    pub etag: String,
    pub modified: String,
}
pub struct Failure(pub &'static str, pub i64);

pub async fn fetch(client: &Client, feed: &Feed) -> Result<Update, Failure> {
    let fail = |msg| Failure(msg, 30 << feed.failures.min(7));
    let mut req = client.get(&feed.url);
    if !feed.etag.is_empty() {
        req = req.header(IF_NONE_MATCH, &feed.etag)
    }
    if !feed.modified.is_empty() {
        req = req.header(IF_MODIFIED_SINCE, &feed.modified)
    }
    let mut res = req
        .send()
        .await
        .map_err(|_| fail("Offline · network error"))?;
    let header = |key: &str| {
        res.headers()
            .get(key)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_owned()
    };
    let mut update = Update {
        data: None,
        etag: header("etag"),
        modified: header("last-modified"),
    };
    match res.status().as_u16() {
        304 => return Ok(update),
        429 | 403
            if res.status().as_u16() == 429
                || header("x-ratelimit-remaining") == "0"
                || !header("retry-after").is_empty() =>
        {
            let retry = header("retry-after");
            let seconds = retry
                .parse()
                .ok()
                .or_else(|| {
                    httpdate::parse_http_date(&retry)
                        .ok()?
                        .duration_since(SystemTime::now())
                        .ok()
                        .map(|d| d.as_secs() as i64)
                })
                .or_else(|| {
                    header("x-ratelimit-reset")
                        .parse::<i64>()
                        .ok()?
                        .checked_sub(chrono::Utc::now().timestamp())
                })
                .unwrap_or(300);
            return Err(Failure("Rate limited", seconds.clamp(1, 86400)));
        }
        401 | 403 => return Err(fail("Authentication error")),
        404 | 410 => return Err(fail("Invalid feed URL · not found")),
        200 => {}
        _ => return Err(fail("HTTP error")),
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = res
        .chunk()
        .await
        .map_err(|_| fail("Offline · interrupted"))?
    {
        if bytes.len() + chunk.len() > 4 * 1024 * 1024 {
            return Err(fail("Feed exceeds 4 MiB"));
        }
        bytes.extend(chunk);
    }
    let url = res.url().to_string();
    update.data = Some(
        tokio::task::spawn_blocking(move || parse::parse(&bytes, &url).ok())
            .await
            .ok()
            .flatten()
            .ok_or_else(|| fail("Parsing error"))?,
    );
    Ok(update)
}

pub fn client() -> reqwest::Result<Client> {
    Client::builder()
        .user_agent("Alpaca-Feed/0.1")
        .timeout(Duration::from_secs(20))
        .pool_max_idle_per_host(1)
        .build()
}
