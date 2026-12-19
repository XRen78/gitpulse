# gitpulse

**Zero-dependency Rust CLI** for instant Git repository analytics (contributors, weekday activity chart, file churn hotspots) and Conventional Commits Markdown changelog generation.

## Features

- **Zero external crate dependencies** — pure Rust `std`, single fast binary.
- **`gitpulse stats`** — commit count, active days, date span, weekday ASCII activity chart, top contributors with percentages, and most-modified file churn hotspots.
- **`gitpulse changelog`** — groups Conventional Commits (`feat`, `fix`, `perf`, `refactor`, `docs`, breaking changes `!`) into clean Keep-a-Changelog Markdown.

## Quickstart

```bash
cargo build --release
```

### Examples

```bash
# Show analytics for the current Git repository
gitpulse stats

# Analyze a specific release range
gitpulse stats . --range v1.0.0..HEAD --top 15

# Generate Markdown release notes for a tag range
gitpulse changelog . --range v1.0.0..HEAD --title "v1.1.0" --out CHANGELOG.md
```

## Running Tests

```bash
cargo test
```

## License

MIT — see [LICENSE](./LICENSE).
