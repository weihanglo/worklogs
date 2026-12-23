use std::fs;
use std::process::{Command, Output};

fn stats(input: &str, args: &[&str]) -> Output {
    let dir = std::env::temp_dir().join(format!(
        "worklogs-{}-{}",
        std::process::id(),
        std::thread::current().name().unwrap()
    ));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("daily.md");
    fs::write(&path, input).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_worklog-stats"))
        .arg(&path)
        .args(args)
        .output()
        .unwrap();
    fs::remove_file(path).unwrap();
    fs::remove_dir(dir).unwrap();
    output
}

#[test]
fn counts_distinct_targets_through_the_last_day_of_february() {
    let output = stats(
        "# Daily worklogs

## 2024-03-01

* PR submissions
  * Created https://github.com/example/tool/pull/2

## 2024-02-29

* PR reviews
  * Merged https://github.com/example/tool/pull/1#review

## 2024-02-28

* PR reviews
  * Commented https://github.com/example/tool/pull/1#comment
* PR submissions
  * Updated private pull request
",
        &["--from", "2024-02-28", "--to", "2024-02"],
    );
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("* 2 days logged"));
    assert!(stdout.contains("* 1 PRs authored"));
    assert!(stdout.contains("* 1 PRs reviewed"));
    assert!(stdout.contains("example/tool: 2"));
}

#[test]
fn rejects_unknown_actions_even_outside_the_requested_range() {
    let output = stats(
        "# Daily worklogs

## 2024-01-02

* PR reviews
  * Commented https://github.com/example/tool/pull/1
  * Commmented https://github.com/example/tool/pull/2
* Unknown category
  * Updated https://github.com/example/tool/pull/3
",
        &["--from", "2025", "--to", "2025"],
    );
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("daily.md:7:"), "{stderr}");
    assert!(stderr.contains("Commmented"), "{stderr}");
}
