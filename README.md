# gitpulse

[![Release](https://img.shields.io/github/v/release/XRen78/gitpulse?style=flat-square&color=58a6ff)](https://github.com/XRen78/gitpulse/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-green?style=flat-square)](./LICENSE)
[![Rust](https://img.shields.io/badge/Rust-zero--deps-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)

**Zero-dependency Rust CLI** for instant Git repository analytics (contributors, weekday activity chart, file churn hotspots) and Conventional Commits Markdown changelog generation.

```text
$ gitpulse stats
Commits: 184  |  Authors: 4  |  Active days: 62  |  Span: 2026-01-12 -> 2026-12-19

Activity by Weekday:
  Mon     38  ########################
  Tue     31  ####################
  Wed     34  #####################
  Thu     29  ##################
  Fri     27  #################
  Sat     15  #########
  Sun     10  ######

Top 4 Contributors:
    112 ( 60.9%)  XRen78
     44 ( 23.9%)  Alice
     28 ( 15.2%)  Bob
```

## Installation

Download a prebuilt binary from [Releases](https://github.com/XRen78/gitpulse/releases), or build from source:

```bash
cargo install --git https://github.com/XRen78/gitpulse
```

## Examples

```bash
# Show analytics for the current Git repository
gitpulse stats

# Analyze a specific release range
gitpulse stats . --range v1.0.0..HEAD --top 15

# Generate Keep-a-Changelog Markdown from Conventional Commits
gitpulse changelog . --range v1.0.0..HEAD --title "v1.1.0" --out CHANGELOG.md
```

## Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md).

## License

MIT — see [LICENSE](./LICENSE).
