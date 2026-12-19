use crate::git::Commit;
use std::collections::{BTreeSet, HashMap};

pub fn render_stats(commits: &[Commit], churn: &[(String, usize)], top_n: usize) -> String {
    if commits.is_empty() {
        return "No commits found.\n".into();
    }

    let mut authors = HashMap::<&str, usize>::new();
    let mut days = BTreeSet::<&str>::new();
    let mut weekdays = HashMap::<&str, usize>::new();

    for c in commits {
        *authors.entry(&c.author).or_insert(0) += 1;
        days.insert(&c.date_iso);
        *weekdays.entry(&c.weekday).or_insert(0) += 1;
    }

    let first_date = commits.last().map(|c| c.date_iso.as_str()).unwrap_or("-");
    let latest_date = commits.first().map(|c| c.date_iso.as_str()).unwrap_or("-");

    let mut out = String::new();
    out.push_str(&format!(
        "Commits: {}  |  Authors: {}  |  Active days: {}  |  Span: {} -> {}\n\n",
        commits.len(),
        authors.len(),
        days.len(),
        first_date,
        latest_date
    ));

    // Weekday distribution
    let order = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let max_wd = order
        .iter()
        .map(|d| *weekdays.get(d).unwrap_or(&0))
        .max()
        .unwrap_or(1)
        .max(1);

    out.push_str("Activity by Weekday:\n");
    for day in order {
        let count = *weekdays.get(day).unwrap_or(&0);
        let bar_len = ((count as f64 / max_wd as f64) * 24.0).round() as usize;
        let bar = if count > 0 {
            "#".repeat(bar_len.max(1))
        } else {
            String::new()
        };
        out.push_str(&format!("  {}  {:>5}  {}\n", day, count, bar));
    }

    // Top authors
    let mut author_list: Vec<(&str, usize)> = authors.into_iter().collect();
    author_list.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));

    out.push_str(&format!("\nTop {} Contributors:\n", top_n.min(author_list.len())));
    for (name, count) in author_list.into_iter().take(top_n) {
        let pct = (count as f64 / commits.len() as f64) * 100.0;
        out.push_str(&format!("  {:>5} ({:>5.1}%)  {}\n", count, pct, name));
    }

    if !churn.is_empty() {
        out.push_str(&format!("\nTop {} File Hotspots (most touched):\n", top_n.min(churn.len())));
        for (file, count) in churn.iter().take(top_n) {
            out.push_str(&format!("  {:>5}x  {}\n", count, file));
        }
    }

    out
}
