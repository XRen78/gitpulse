use std::fs;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_gitpulse")
}

#[test]
fn analyzes_temp_git_repo_and_generates_changelog() {
    let dir = std::env::temp_dir().join(format!("gitpulse_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let run_git = |args: &[&str]| {
        let out = Command::new("git")
            .arg("-C")
            .arg(&dir)
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&out.stderr)
        );
    };

    run_git(&["init", "-b", "main"]);
    run_git(&["config", "user.name", "Test Author"]);
    run_git(&["config", "user.email", "test@example.com"]);

    fs::write(dir.join("app.rs"), "fn main() {}\n").unwrap();
    run_git(&["add", "."]);
    run_git(&["commit", "-m", "feat(core): initial bootstrap"]);

    fs::write(dir.join("app.rs"), "fn main() { println!(\"hi\"); }\n").unwrap();
    run_git(&["add", "."]);
    run_git(&["commit", "-m", "fix: print greeting"]);

    // 1. stats
    let stats_out = Command::new(bin())
        .args(["stats", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(stats_out.status.success());
    let stats_txt = String::from_utf8_lossy(&stats_out.stdout);
    assert!(stats_txt.contains("Commits: 2"));
    assert!(stats_txt.contains("Test Author"));
    assert!(stats_txt.contains("app.rs"));

    // 2. changelog
    let cl_out = Command::new(bin())
        .args(["changelog", dir.to_str().unwrap(), "--title", "v0.1.0"])
        .output()
        .unwrap();
    assert!(cl_out.status.success());
    let cl_txt = String::from_utf8_lossy(&cl_out.stdout);
    assert!(cl_txt.contains("# v0.1.0"));
    assert!(cl_txt.contains("## Features"));
    assert!(cl_txt.contains("**core:** initial bootstrap"));
    assert!(cl_txt.contains("## Bug Fixes"));

    let _ = fs::remove_dir_all(&dir);
}
