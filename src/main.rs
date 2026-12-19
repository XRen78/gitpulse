use gitpulse::changelog::generate_changelog;
use gitpulse::git::{read_commits, read_file_churn};
use gitpulse::stats::render_stats;
use std::env;
use std::fs;
use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_help();
        return ExitCode::from(2);
    }

    match args[0].as_str() {
        "-h" | "--help" | "help" => {
            print_help();
            ExitCode::SUCCESS
        }
        "-V" | "--version" | "version" => {
            println!("gitpulse {}", VERSION);
            ExitCode::SUCCESS
        }
        "stats" => run_stats(&args[1..]),
        "changelog" => run_changelog(&args[1..]),
        other => {
            eprintln!("Unknown command '{}'. Run 'gitpulse --help'.", other);
            ExitCode::from(2)
        }
    }
}

fn run_stats(args: &[String]) -> ExitCode {
    let mut path = ".".to_string();
    let mut range: Option<String> = None;
    let mut top_n: usize = 10;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--range" | "-r" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("Missing value for --range");
                    return ExitCode::from(2);
                };
                range = Some(v.clone());
            }
            "--top" => {
                i += 1;
                let Some(v) = args.get(i).and_then(|s| s.parse::<usize>().ok()) else {
                    eprintln!("Invalid integer for --top");
                    return ExitCode::from(2);
                };
                top_n = v.max(1);
            }
            flag if flag.starts_with('-') => {
                eprintln!("Unknown flag '{}' for 'stats'", flag);
                return ExitCode::from(2);
            }
            pos => path = pos.to_string(),
        }
        i += 1;
    }

    let commits = match read_commits(&path, range.as_deref()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error: {}", e);
            return ExitCode::from(1);
        }
    };
    let churn = read_file_churn(&path, range.as_deref()).unwrap_or_default();
    print!("{}", render_stats(&commits, &churn, top_n));
    ExitCode::SUCCESS
}

fn run_changelog(args: &[String]) -> ExitCode {
    let mut path = ".".to_string();
    let mut range: Option<String> = None;
    let mut title = "Changelog".to_string();
    let mut out_file: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--range" | "-r" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("Missing value for --range");
                    return ExitCode::from(2);
                };
                range = Some(v.clone());
            }
            "--title" | "-t" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("Missing value for --title");
                    return ExitCode::from(2);
                };
                title = v.clone();
            }
            "--out" | "-o" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("Missing value for --out");
                    return ExitCode::from(2);
                };
                out_file = Some(v.clone());
            }
            flag if flag.starts_with('-') => {
                eprintln!("Unknown flag '{}' for 'changelog'", flag);
                return ExitCode::from(2);
            }
            pos => path = pos.to_string(),
        }
        i += 1;
    }

    let commits = match read_commits(&path, range.as_deref()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error: {}", e);
            return ExitCode::from(1);
        }
    };

    let md = generate_changelog(&commits, &title);
    match out_file {
        Some(p) => {
            if let Err(e) = fs::write(&p, md) {
                eprintln!("Failed to write '{}': {}", p, e);
                return ExitCode::from(2);
            }
            println!("Wrote changelog to '{}'", p);
        }
        None => print!("{}", md),
    }

    ExitCode::SUCCESS
}

fn print_help() {
    println!(
        r#"gitpulse {} — Zero-dependency Git repository analytics and changelog generator.

USAGE:
  gitpulse <COMMAND> [PATH] [OPTIONS]

COMMANDS:
  stats [PATH]           Show commit stats, weekday activity chart, top contributors & file hotspots
    -r, --range <RANGE>    Git revision range (e.g. v1.0.0..HEAD)
    --top <N>              Max rows in top tables (default: 10)

  changelog [PATH]       Generate Keep-a-Changelog Markdown from Conventional Commits
    -r, --range <RANGE>    Git revision range (e.g. v1.0.0..HEAD)
    -t, --title <TITLE>    Changelog heading (default: Changelog)
    -o, --out <FILE>       Write Markdown to file instead of stdout"#,
        VERSION
    );
}
