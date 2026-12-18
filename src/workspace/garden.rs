//! GitHub contribution dates are civil dates. Never convert cells to local timestamps.
use super::{
    api::{Api, Reply, gh, s},
    *,
};
use chrono::{Datelike, Duration as Days, NaiveDate};
use serde::{Deserialize, Serialize};
use serde_json::Value;
pub type Date = NaiveDate;
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Garden {
    pub cells: Vec<(String, u32, u8)>,
    pub years: Vec<i32>,
    pub total: u64,
    pub counts: [u64; 5],
    pub year: u64,
}
fn counts(v: &Value) -> [u64; 5] {
    [
        "totalCommitContributions",
        "totalIssueContributions",
        "totalPullRequestContributions",
        "totalPullRequestReviewContributions",
        "restrictedContributionsCount",
    ]
    .map(|k| v[k].as_u64().unwrap_or_default())
}
pub fn summary([c, i, p, r, h]: [u64; 5]) -> String {
    format!("Commits {c}   Issues {i}   PRs {p}   Reviews {r}   Restricted {h}")
}
fn parse(date: &str) -> Option<Date> {
    Date::parse_from_str(date, "%Y-%m-%d").ok()
}
impl Garden {
    pub fn from(v: &Value, year: u64) -> Reply<Self> {
        let mut g = Garden {
            year,
            counts: counts(v),
            ..Default::default()
        };
        g.years = v["contributionYears"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|n| n.as_i64().map(|y| y as i32))
            .collect();
        let calendar = &v["contributionCalendar"];
        for w in calendar["weeks"].as_array().into_iter().flatten() {
            for d in w["contributionDays"].as_array().into_iter().flatten() {
                let day = s(d, "date");
                let date = parse(&day).ok_or("Invalid calendar date")?;
                if year != 0 && date.year() as u64 != year {
                    continue;
                }
                let count = d["contributionCount"].as_u64().ok_or("Missing count")? as u32;
                let level = match s(d, "contributionLevel").as_str() {
                    "FIRST_QUARTILE" => 1,
                    "SECOND_QUARTILE" => 2,
                    "THIRD_QUARTILE" => 3,
                    "FOURTH_QUARTILE" => 4,
                    _ => 0,
                };
                g.cells.push((day, count, level));
                g.total += count as u64;
            }
        }
        if g.cells.is_empty() || g.cells.len() > 378 {
            return Err("Contribution calendar unavailable".into());
        }
        if g.total != calendar["totalContributions"].as_u64().unwrap_or_default() {
            return Err("Incomplete GitHub calendar".into());
        }
        Ok(g)
    }
    pub fn index(&self, offset: usize) -> usize {
        self.cells.len().saturating_sub(1 + offset)
    }
    pub fn first(&self) -> Date {
        parse(&self.cells[0].0).unwrap_or(Date::MIN)
    }
    pub fn stats(&self, today: Date) -> (usize, usize, u32, u32, u32) {
        let mut last = None;
        let mut run = 0;
        let mut best = 0;
        let mut current = 0;
        let (mut day, mut week, mut month) = (0, 0, 0);
        let sunday = today - Days::days(today.weekday().num_days_from_sunday() as i64);
        for (value, n, _) in &self.cells {
            let Some(date) = parse(value) else { continue };
            if date > today {
                continue;
            }
            if date == today {
                day = *n
            }
            if date >= sunday {
                week += n
            }
            if date.year() == today.year() && date.month() == today.month() {
                month += n
            }
            if *n == 0 {
                continue;
            }
            run = if last == date.pred_opt() { run + 1 } else { 1 };
            best = best.max(run);
            if date == today || date.succ_opt() == Some(today) {
                current = run
            }
            last = Some(date)
        }
        (current, best, day, week, month)
    }
}
const COUNTS: &str = "totalCommitContributions totalIssueContributions totalPullRequestContributions totalPullRequestReviewContributions restrictedContributionsCount";
async fn query(range: &str, fields: &str) -> Reply<Value> {
    let q = format!(
        "query {{ viewer {{ login name bio repositories(privacy:PUBLIC){{totalCount}} contributionsCollection{range} {{ {COUNTS} {fields} }} }} }}"
    );
    let raw = gh(&["api", "graphql", "-f", &format!("query={q}")]).await?;
    let mut v: Value = serde_json::from_str(&raw).map_err(|_| "Invalid GraphQL response")?;
    Ok(v["data"]["viewer"].take())
}
impl Api {
    pub async fn graph(&self, year: u64) -> Reply<Item> {
        let range = if year == 0 {
            String::new()
        } else {
            let end = if year == chrono::Local::now().year() as u64 {
                chrono::Local::now().format("%Y-%m-%d").to_string()
            } else {
                format!("{year}-12-31")
            };
            format!("(from:\"{year}-01-01T00:00:00Z\",to:\"{end}T23:59:59Z\")")
        };
        let v=query(&range,"contributionYears contributionCalendar{totalContributions weeks{contributionDays{date contributionCount contributionLevel}}}").await?;
        if s(&v, "login") != self.account {
            return Err("Active account changed".into());
        }
        let g = Garden::from(&v["contributionsCollection"], year)?;
        let mut item = Item::new(
            format!("@{}  ·  {}", s(&v, "login"), s(&v, "name")),
            format!("{} public repositories", v["repositories"]["totalCount"]),
            s(&v, "bio"),
            Target::new("repos"),
        );
        item.garden = Some(g);
        Ok(item)
    }
    pub async fn day(&self, date: &str) -> Reply<Vec<Item>> {
        if self.account.is_empty() || parse(date).is_none() {
            return Err("Sign in to load daily activity".into());
        }
        let v=query(&format!("(from:\"{date}T00:00:00Z\", to:\"{date}T23:59:59Z\")"),
        "contributionCalendar{totalContributions} commitContributionsByRepository(maxRepositories:20){repository{nameWithOwner} contributions{totalCount}} issueContributions(first:20){nodes{issue{title number repository{nameWithOwner}}}} pullRequestContributions(first:20){nodes{pullRequest{title number repository{nameWithOwner}}}} pullRequestReviewContributions(first:20){nodes{pullRequest{title number repository{nameWithOwner}}}}").await?;
        if s(&v, "login") != self.account {
            return Err("Active account changed".into());
        }
        let data = &v["contributionsCollection"];
        let n = data["contributionCalendar"]["totalContributions"]
            .as_u64()
            .ok_or("No activity data")?;
        let mut items = vec![Item::new(
            format!("{n} contributions"),
            date,
            summary(counts(data)),
            Target::default(),
        )];
        for x in data["commitContributionsByRepository"]
            .as_array()
            .into_iter()
            .flatten()
        {
            let r = s(&x["repository"], "nameWithOwner");
            items.push(Item::new(
                &r,
                format!("{} commits", x["contributions"]["totalCount"]),
                date,
                Target::new("repo").repo(&r),
            ))
        }
        for (field, key, label, kind) in [
            ("issueContributions", "issue", "Issue", "issue"),
            (
                "pullRequestContributions",
                "pullRequest",
                "Pull request",
                "pr",
            ),
            (
                "pullRequestReviewContributions",
                "pullRequest",
                "Review",
                "pr",
            ),
        ] {
            for row in data[field]["nodes"].as_array().into_iter().flatten() {
                let obj = &row[key];
                let r = s(&obj["repository"], "nameWithOwner");
                if let Some(id) = obj["number"].as_u64() {
                    items.push(Item::new(
                        s(obj, "title"),
                        format!("{label} · {r} #{id}"),
                        date,
                        Target::new(kind).repo(&r).id(id),
                    ))
                }
            }
        }
        Ok(items)
    }
}
impl App {
    pub fn garden(&self) -> Option<&Garden> {
        self.cards
            .first()?
            .garden
            .as_ref()
            .filter(|g| !g.cells.is_empty() && g.cells.len() <= 378)
    }
    pub fn garden_key(&mut self, key: K) -> Option<Option<Target>> {
        if self.focus != 1 || self.page.kind != "hub" || self.pos != 0 {
            return None;
        }
        let g = self.garden()?;
        let max = g.cells.len() - 1;
        match key {
            K::Left => self.offset = (self.offset + 7).min(max),
            K::Right => self.offset = self.offset.saturating_sub(7),
            K::Up => self.offset = (self.offset + 1).min(max),
            K::Down => self.offset = self.offset.saturating_sub(1),
            K::Home => self.offset = max,
            K::End => self.offset = 0,
            K::Char('w') => self.full = !self.full,
            K::Char('Y') => {
                let years = g
                    .years
                    .iter()
                    .map(i32::to_string)
                    .collect::<Vec<_>>()
                    .join("  ");
                self.dialog("Year · 0 rolling");
                self.status = years;
            }
            K::Enter => {
                let (date, count, _) = &g.cells[g.index(self.offset)];
                if self.offline {
                    self.status =
                        format!("{date} · {count} contributions · details require a connection")
                } else {
                    return Some(Some(Target::new("day").path(date)));
                }
            }
            _ => return None,
        }
        Some(None)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn streak_and_today() {
        let mut g = Garden::default();
        for (date, n) in [
            ("2024-12-29", 1),
            ("2024-12-30", 0),
            ("2024-12-31", 4),
            ("2025-01-01", 2),
            ("2025-01-02", 0),
        ] {
            g.cells.push((date.into(), n, 0))
        }
        assert_eq!(g.stats(parse("2025-01-02").unwrap()), (2, 2, 0, 7, 2));
        assert_eq!(g.stats(parse("2025-01-03").unwrap()).0, 0);
        assert_eq!(g.stats(parse("2025-01-01").unwrap()), (2, 2, 2, 7, 2));
    }
}
