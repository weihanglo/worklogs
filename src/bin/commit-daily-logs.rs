//! Commit the oldest uncommitted daily worklog block with jj.
//!
//! Usage:
//!   commit-daily-logs [--commit]
//!
//! Behavior:
//! - Finds the oldest uncommitted date block after the latest "log:" commit.
//! - Reconstructs worklogs/daily.md as @- plus the target block, commits it,
//!   then restores the full content into the working copy.
//! - Changes outside worklogs/daily.md stay in the working copy.
//! - The working copy is snapshotted up front, so any mid-run failure is
//!   recoverable via `jj op restore`.

use std::env;
use std::error;
use std::fmt;
use std::fmt::Display;
use std::fs;
use std::process;
use std::process::Command;
use std::process::Stdio;
use worklogs::daily;

type BoxResult<T> = Result<T, Box<dyn error::Error>>;

const DAILY_PATH: &str = "worklogs/daily.md";

#[derive(Debug)]
struct Error(String);

impl Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "error: {}", self.0)
    }
}

impl error::Error for Error {}

fn error(msg: impl Into<String>) -> Box<Error> {
    Box::new(Error(msg.into()))
}

fn jj(args: &[&str]) -> BoxResult<String> {
    let output = Command::new("jj")
        .arg("--quiet")
        .args(args)
        .stdout(Stdio::piped())
        .output()?;
    if !output.status.success() {
        return Err(error(format!("command failed: jj {}", args.join(" "))));
    }
    Ok(String::from_utf8(output.stdout)?)
}

fn main() -> BoxResult<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let mut dry_run = true;
    if args.len() > 1 {
        eprintln!("Usage: commit-daily-logs [--commit]");
        process::exit(1);
    }
    if let Some(flag) = args.first() {
        if flag == "--commit" {
            dry_run = false;
        } else {
            eprintln!("Usage: commit-daily-logs [--commit]");
            process::exit(1);
        }
    }

    // Snapshot the working copy so the full content lands in the operation
    // log before this script touches the file.
    jj(&["status"])?;

    let changed = jj(&["diff", "-r", "@", "--name-only"])?;
    let disallowed = changed
        .lines()
        .filter(|path| *path != DAILY_PATH)
        .collect::<Vec<_>>();
    if !disallowed.is_empty() {
        eprintln!("warning: working copy has changes outside {DAILY_PATH} (left uncommitted):");
        for path in disallowed {
            eprintln!("  {path}");
        }
    }

    let last_subject = jj(&[
        "log",
        "--no-graph",
        "-r",
        r#"latest(::@ & subject(glob:"log: ????-??-??"))"#,
        "-T",
        "description.first_line()",
    ])?;

    if last_subject.trim().is_empty() {
        return Err(error("no prior \"log: YYYY-MM-DD\" commit found"));
    }
    let last_date = last_subject
        .split_whitespace()
        .nth(1)
        .ok_or_else(|| error(format!("failed to parse commit subject: {last_subject}")))?
        .to_string();

    let base_content = jj(&["file", "show", "-r", "@-", DAILY_PATH])?;
    let current_content = fs::read_to_string(DAILY_PATH)?;

    daily::parse("@-:worklogs/daily.md", &base_content)?;
    let days = daily::parse(DAILY_PATH, &current_content)?;
    let last_pos = days
        .iter()
        .position(|day| day.date == last_date)
        .ok_or_else(|| {
            error(format!(
                "last log date not found in {DAILY_PATH}: {last_date}"
            ))
        })?;

    if last_pos == 0 {
        eprintln!("no new dates to commit (last log: {last_date})");
        return Ok(());
    }

    let target = &days[last_pos - 1];
    let block_start = target.line - 1;
    let block_end = days[last_pos].line - 1;
    // Retain the original Markdown, including line endings and blank lines.
    let block: String = current_content
        .split_inclusive('\n')
        .skip(block_start)
        .take(block_end - block_start)
        .collect();

    if dry_run {
        println!("dry-run: would commit log: {}", target.date);
        println!("dry-run: block lines {}..{}", block_start + 1, block_end);
        print!("{block}");
        return Ok(());
    }

    println!("commit log: {}", target.date);
    println!("block lines {}..{}", block_start + 1, block_end);
    print!("{block}");
    let mut new_content = base_content;
    let header_len = new_content
        .split_inclusive('\n')
        .take(2)
        .map(str::len)
        .sum();
    new_content.insert_str(header_len, &block);
    daily::parse(DAILY_PATH, &new_content)?;

    // jj has no index: write the target content, let `jj commit` snapshot
    // and split it out by path, then restore the full file. Restore happens
    // before error propagation so the working copy never keeps a truncated
    // daily.md.
    fs::write(DAILY_PATH, &new_content)?;
    let message = format!("log: {}", target.date);
    let commit_result = jj(&["commit", DAILY_PATH, "-m", &message]);
    fs::write(DAILY_PATH, &current_content)?;
    commit_result?;
    // Snapshot the restored content into the new working-copy commit.
    jj(&["status"])?;

    Ok(())
}
