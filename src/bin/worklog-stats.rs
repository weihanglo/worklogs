//! # Worklog Statistics Tool
//!
//! Summarize daily worklog entries or export them as CSV.
//!
//! ## Usage
//!
//! ```console
//! # Current year stats
//! cargo run --bin worklog-stats -- worklogs/daily.md
//!
//! # Specific date range
//! cargo run --bin worklog-stats -- worklogs/daily.md --from 2025-01 --to 2025-03
//!
//! # Export to CSV
//! cargo run --bin worklog-stats -- worklogs/daily.md --csv output.csv
//!
//! # Combine options
//! cargo run --bin worklog-stats -- worklogs/daily.md --from 2025 --to 2025 --csv output.csv
//! ```
//!
//! ## Date Formats
//!
//! - `2025` — full year (2025-01-01 to 2025-12-31)
//! - `2025-07` — full month (2025-07-01 to 2025-07-31)
//! - `2025-07-15` — specific date

use std::collections::{HashMap, HashSet};
use std::env;
use std::error;
use std::fmt;
use std::fmt::Display;
use std::fs::File;
use std::io::Write as _;
use std::process;
use worklogs::daily::{self, Kind};

type BoxResult<T> = Result<T, Box<dyn error::Error>>;

#[derive(Debug)]
struct Error(String);

impl Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "error: {}", self.0)
    }
}

impl error::Error for Error {}

fn error(msg: String) -> Box<Error> {
    Box::new(Error(msg))
}

fn normalize_date(s: &str, is_end: bool) -> Option<String> {
    let date = match s.len() {
        4 if is_end => format!("{s}-12-31"),
        4 => format!("{s}-01-01"),
        7 if is_end => format!("{s}-{}", daily::month_length(s)?),
        7 => format!("{s}-01"),
        10 => s.to_owned(),
        _ => return None,
    };
    daily::is_date(&date).then_some(date)
}

fn extract_repo(url: &str) -> Option<String> {
    if let Some(rest) = url.strip_prefix("https://github.com/") {
        let parts: Vec<&str> = rest.split('/').collect();
        if parts.len() >= 2 {
            return Some(format!("{}/{}", parts[0], parts[1]));
        }
    }
    None
}

#[derive(Default)]
struct Args {
    input: Option<String>,
    from: Option<String>,
    to: Option<String>,
    csv: Option<String>,
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args::default();
    let mut argv: Vec<String> = env::args().skip(1).collect();

    // Parse flags
    while !argv.is_empty() {
        let arg = &argv[0];
        if arg == "--from" {
            argv.remove(0);
            args.from = Some(argv.remove(0));
        } else if arg == "--to" {
            argv.remove(0);
            args.to = Some(argv.remove(0));
        } else if arg == "--csv" {
            argv.remove(0);
            args.csv = Some(argv.remove(0));
        } else if arg.starts_with('-') {
            return Err(format!("unknown flag: {arg}"));
        } else {
            args.input = Some(argv.remove(0));
        }
    }

    Ok(args)
}

fn current_year() -> String {
    if let Ok(date) = std::process::Command::new("date").arg("+%Y").output()
        && let Ok(year_str) = std::str::from_utf8(&date.stdout)
    {
        return year_str.trim().to_string();
    }
    "2025".to_string()
}

fn print_usage() {
    eprintln!(
        r#"Worklog Statistics Tool

Usage:
    worklog-stats <input.md> [--from DATE] [--to DATE] [--csv OUTPUT]

Options:
    --from DATE    Start date (default: current year start)
    --to DATE      End date (default: current year end)
    --csv OUTPUT   Export to CSV file instead of printing stats

Date formats:
    2025           Full year (2025-01-01 to 2025-12-31)
    2025-07        Full month (2025-07-01 to 2025-07-31)
    2025-07-15     Specific date

Examples:
    cargo run --bin worklog-stats -- worklogs/daily.md
    cargo run --bin worklog-stats -- worklogs/daily.md --from 2025-01 --to 2025-06
    cargo run --bin worklog-stats -- worklogs/daily.md --csv output.csv
    cargo run --bin worklog-stats -- worklogs/daily.md --from 2025 --csv 2025.csv"#
    );
}

fn main() -> BoxResult<()> {
    let args = parse_args().map_err(error)?;

    let input = match args.input {
        Some(p) => p,
        None => {
            print_usage();
            process::exit(1);
        }
    };

    // Default to current year
    let year = current_year();
    let from_str = args.from.unwrap_or_else(|| year.clone());
    let to_str = args.to.unwrap_or_else(|| year.clone());

    let start_date = normalize_date(&from_str, false)
        .ok_or_else(|| error(format!("invalid date: {from_str}")))?;
    let end_date =
        normalize_date(&to_str, true).ok_or_else(|| error(format!("invalid date: {to_str}")))?;

    eprintln!("Parsing: {input}");
    eprintln!("Range: {start_date} to {end_date}");

    let content = std::fs::read_to_string(&input)?;
    let days = daily::parse(&input, &content)?;
    let filtered: Vec<_> = days
        .iter()
        .filter(|day| day.date >= start_date.as_str() && day.date <= end_date.as_str())
        .flat_map(|day| day.entries.iter().map(|entry| (day.date, entry)))
        .collect();

    if filtered.is_empty() {
        eprintln!("No entries found in range");
        process::exit(1);
    }

    // CSV mode
    if let Some(csv_path) = args.csv {
        let mut output = File::create(&csv_path)?;
        for (date, entry) in &filtered {
            writeln!(
                output,
                "{date},{:?},{:?},{},{}",
                entry.kind,
                entry.action,
                entry.target,
                entry.canonical_target()
            )?;
        }
        eprintln!("Written: {csv_path} ({} records)", filtered.len());
        return Ok(());
    }

    // Stats mode
    let mut days: HashSet<&str> = HashSet::new();
    let mut contributions: HashSet<&str> = HashSet::new();
    let mut reviews: HashSet<&str> = HashSet::new();
    let mut triage: HashSet<&str> = HashSet::new();
    let mut fcp: HashSet<&str> = HashSet::new();
    let mut rfc: HashSet<&str> = HashSet::new();
    let mut repos: HashSet<String> = HashSet::new();
    let mut repo_counts: HashMap<String, usize> = HashMap::new();

    for (date, entry) in filtered {
        days.insert(date);
        let target = entry.canonical_target();

        if let Some(repo) = extract_repo(target) {
            *repo_counts.entry(repo.clone()).or_default() += 1;
            if entry.kind == Kind::PrSubmission {
                repos.insert(repo);
            }
        }

        match entry.kind {
            Kind::PrSubmission => {
                contributions.insert(target);
            }
            Kind::PrReview => {
                reviews.insert(target);
            }
            Kind::IssueTriage => {
                triage.insert(target);
            }
            Kind::FcpReview => {
                fcp.insert(target);
            }
            Kind::RfcReview => {
                rfc.insert(target);
            }
            _ => {}
        }
    }

    // Print stats
    println!("* {} days logged", days.len());
    println!("* {} PRs authored", contributions.len());
    println!("* {} PRs reviewed", reviews.len());
    println!("* {} issues triaged", triage.len());
    if !fcp.is_empty() || !rfc.is_empty() {
        println!("* {} FCPs, {} RFCs reviewed", fcp.len(), rfc.len());
    }
    println!("* Contributed to {} repositories", repos.len());

    // Top repos
    if !repo_counts.is_empty() {
        let mut repo_list: Vec<_> = repo_counts.iter().collect();
        repo_list.sort_by(|a, b| b.1.cmp(a.1));
        println!("\nTop repositories:");
        for (repo, count) in repo_list.iter().take(5) {
            println!("  * {repo}: {count}");
        }
    }

    Ok(())
}
