use crate::git::Commit;

#[derive(Debug, Default)]
struct Groups<'a> {
    breaking: Vec<&'a Commit>,
    features: Vec<&'a Commit>,
    fixes: Vec<&'a Commit>,
    perf: Vec<&'a Commit>,
    refactor: Vec<&'a Commit>,
    docs: Vec<&'a Commit>,
    other: Vec<&'a Commit>,
}

pub fn generate_changelog(commits: &[Commit], title: &str) -> String {
    let mut g = Groups::default();

    for c in commits {
        let subj = c.subject.trim();
        let lower = subj.to_ascii_lowercase();

        if let Some((prefix, _rest)) = subj.split_once(':') {
            let is_breaking = prefix.ends_with('!');
            let kind = prefix
                .trim_end_matches('!')
                .split('(')
                .next()
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase();

            if is_breaking {
                g.breaking.push(c);
            }
            match kind.as_str() {
                "feat" => g.features.push(c),
                "fix" => g.fixes.push(c),
                "perf" => g.perf.push(c),
                "refactor" => g.refactor.push(c),
                "docs" => g.docs.push(c),
                _ => g.other.push(c),
            }
        } else if lower.starts_with("merge ") {
            continue;
        } else {
            g.other.push(c);
        }
    }

    let mut out = format!("# {}\n\n", title);
    push_section(&mut out, "Breaking Changes", &g.breaking);
    push_section(&mut out, "Features", &g.features);
    push_section(&mut out, "Bug Fixes", &g.fixes);
    push_section(&mut out, "Performance", &g.perf);
    push_section(&mut out, "Refactoring", &g.refactor);
    push_section(&mut out, "Documentation", &g.docs);
    push_section(&mut out, "Other Changes", &g.other);

    out
}

fn push_section(out: &mut String, heading: &str, items: &[&Commit]) {
    if items.is_empty() {
        return;
    }
    out.push_str(&format!("## {}\n\n", heading));
    for c in items {
        let clean = strip_conventional_prefix(&c.subject);
        out.push_str(&format!("- {} (`{}` — {})\n", clean, c.short_hash, c.author));
    }
    out.push('\n');
}

fn strip_conventional_prefix(subject: &str) -> String {
    if let Some((prefix, rest)) = subject.split_once(':') {
        let trimmed_prefix = prefix.trim_end_matches('!');
        if let Some(scope_start) = trimmed_prefix.find('(') {
            if let Some(scope_end) = trimmed_prefix.find(')') {
                let scope = &trimmed_prefix[scope_start + 1..scope_end];
                return format!("**{}:** {}", scope, rest.trim());
            }
        }
        return rest.trim().to_string();
    }
    subject.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_conventional_commits_into_markdown() {
        let commits = vec![
            Commit {
                hash: "1111111".into(),
                short_hash: "1111111".into(),
                author: "Alice".into(),
                date_iso: "2026-12-19".into(),
                weekday: "Sat".into(),
                subject: "feat(auth)!: switch to OAuth2 PKCE".into(),
            },
            Commit {
                hash: "2222222".into(),
                short_hash: "2222222".into(),
                author: "Bob".into(),
                date_iso: "2026-12-19".into(),
                weekday: "Sat".into(),
                subject: "fix: handle empty config file".into(),
            },
        ];
        let md = generate_changelog(&commits, "Changelog");
        assert!(md.contains("## Breaking Changes"));
        assert!(md.contains("## Features"));
        assert!(md.contains("**auth:** switch to OAuth2 PKCE"));
        assert!(md.contains("## Bug Fixes"));
        assert!(md.contains("handle empty config file"));
    }
}
