use std::process::Command;

#[derive(Debug, Clone)]
pub struct Commit {
    pub hash: String,
    pub short_hash: String,
    pub author: String,
    pub date_iso: String,
    pub weekday: String,
    pub subject: String,
}

pub fn read_commits(repo_path: &str, range: Option<&str>) -> Result<Vec<Commit>, String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(repo_path).arg("log");
    if let Some(r) = range {
        cmd.arg(r);
    }
    // Use ASCII unit separator (0x1f) between fields and record separator (0x1e) between commits
    cmd.arg("--date=format:%Y-%m-%d|%a")
        .arg("--pretty=format:%H%x1f%h%x1f%an%x1f%ad%x1f%s%x1e");

    let out = cmd
        .output()
        .map_err(|e| format!("Failed to execute git: {}", e))?;

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!("git log failed: {}", stderr.trim()));
    }

    let text = String::from_utf8_lossy(&out.stdout);
    let mut commits = Vec::new();
    for raw in text.split('\x1e') {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parts: Vec<&str> = trimmed.split('\x1f').collect();
        if parts.len() < 5 {
            continue;
        }
        let (date_iso, weekday) = parts[3]
            .split_once('|')
            .unwrap_or((parts[3], "Unknown"));
        commits.push(Commit {
            hash: parts[0].to_string(),
            short_hash: parts[1].to_string(),
            author: parts[2].to_string(),
            date_iso: date_iso.to_string(),
            weekday: weekday.to_string(),
            subject: parts[4].to_string(),
        });
    }

    Ok(commits)
}

pub fn read_file_churn(repo_path: &str, range: Option<&str>) -> Result<Vec<(String, usize)>, String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(repo_path).arg("log");
    if let Some(r) = range {
        cmd.arg(r);
    }
    cmd.arg("--name-only").arg("--pretty=format:");

    let out = cmd
        .output()
        .map_err(|e| format!("Failed to execute git: {}", e))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!("git log --name-only failed: {}", stderr.trim()));
    }

    let mut counts = std::collections::HashMap::<String, usize>::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let f = line.trim();
        if !f.is_empty() {
            *counts.entry(f.to_string()).or_insert(0) += 1;
        }
    }

    let mut items: Vec<(String, usize)> = counts.into_iter().collect();
    items.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    Ok(items)
}
