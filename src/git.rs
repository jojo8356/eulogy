use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use std::collections::HashSet;
use std::process::Command;

#[derive(Debug, Clone)]
pub struct GitInfo {
    pub birth_date: Option<DateTime<Utc>>,
    pub death_date: DateTime<Utc>,
    pub original_author: Option<String>,
    pub contributors: Vec<String>,
    pub commit_count: usize,
    pub last_modified: Option<DateTime<Utc>>,
    pub renamed_count: usize,
    pub age_days: Option<i64>,
    pub last_deletion_commit: Option<String>,
}

pub fn extract(path: &str) -> Result<GitInfo> {
    let in_repo = Command::new("git")
        .args(["rev-parse", "--is-inside-work-tree"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if !in_repo {
        let now = Utc::now();
        return Ok(GitInfo {
            birth_date: None,
            death_date: now,
            original_author: None,
            contributors: vec![],
            commit_count: 0,
            last_modified: None,
            renamed_count: 0,
            age_days: None,
            last_deletion_commit: None,
        });
    }

    let log_output = Command::new("git")
        .args([
            "log",
            "--all",
            "--follow",
            "--diff-filter=AMRD",
            "--format=%H|%an|%aI",
            "--",
            path,
        ])
        .output()
        .context("git log failed")?;

    let log_str = String::from_utf8_lossy(&log_output.stdout);
    let entries: Vec<(String, String, DateTime<Utc>)> = log_str
        .lines()
        .filter_map(|line| {
            let parts: Vec<&str> = line.splitn(3, '|').collect();
            if parts.len() != 3 {
                return None;
            }
            let date = DateTime::parse_from_rfc3339(parts[2]).ok()?.with_timezone(&Utc);
            Some((parts[0].to_string(), parts[1].to_string(), date))
        })
        .collect();

    let commit_count = entries.len();
    let mut contributors_set: HashSet<String> = HashSet::new();
    for (_, a, _) in &entries {
        contributors_set.insert(a.clone());
    }
    let contributors: Vec<String> = contributors_set.into_iter().collect();

    let original_author = entries.last().map(|(_, a, _)| a.clone());
    let birth_date = entries.last().map(|(_, _, d)| *d);
    let last_modified = entries.first().map(|(_, _, d)| *d);

    let renamed_output = Command::new("git")
        .args([
            "log",
            "--all",
            "--follow",
            "--name-status",
            "--format=",
            "--",
            path,
        ])
        .output()
        .ok();
    let renamed_count = renamed_output
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .filter(|l| l.starts_with('R'))
                .count()
        })
        .unwrap_or(0);

    let last_deletion_commit = Command::new("git")
        .args([
            "log",
            "--all",
            "--diff-filter=D",
            "-1",
            "--format=%H",
            "--",
            path,
        ])
        .output()
        .ok()
        .and_then(|o| {
            let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
            if s.is_empty() {
                None
            } else {
                Some(s)
            }
        });

    let death_date = Utc::now();
    let age_days = birth_date.map(|b| (death_date - b).num_days());

    Ok(GitInfo {
        birth_date,
        death_date,
        original_author,
        contributors,
        commit_count,
        last_modified,
        renamed_count,
        age_days,
        last_deletion_commit,
    })
}
