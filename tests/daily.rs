use worklogs::daily::{self, Action, Kind};

#[test]
fn parses_historical_entries_and_preserves_source_lines() {
    let input = "# Daily worklogs

## 2024-02-29

* Issue triages
  * Moderated https://github.com/example/tool/issues/1#comment
* PR reviews
  * Commented private pull request
  * Merged https://github.com/example/tool/pull/2 (meeting)

## 2024-02-28

* Discussions
  * Created [topic [nested]](https://example.org/topic)
* Researches
  * Tracked compile time
";
    let days = daily::parse("daily.md", input).unwrap();
    assert_eq!(days.len(), 2);
    assert_eq!((days[0].date, days[0].line), ("2024-02-29", 3));
    assert_eq!((days[1].date, days[1].line), ("2024-02-28", 11));
    let entries = &days[0].entries;
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[0].kind, Kind::IssueTriage);
    assert_eq!(entries[0].action, Action::Moderated);
    assert_eq!(
        entries[0].canonical_target(),
        "https://github.com/example/tool/issues/1"
    );
    assert_eq!(entries[1].target, "private pull request");
    assert_eq!(days[1].entries[1].kind, Kind::Research);
}

#[test]
fn rejects_invalid_structure_at_the_source_line() {
    let header = "# Daily worklogs\n\n## 2024-01-01\n\n";
    for (body, line) in [
        ("", 3),
        ("* PR reviews", 5),
        ("* Unknown category\n  * Created note", 5),
        ("  * Created note", 5),
        ("* PR reviews\n * Commented note", 6),
        ("* PR reviews\n  * Commented ", 6),
        ("* PR reviews\n  * https://example.org", 6),
        ("* PR reviews\n  * Commented Merged https://example.org", 6),
        (
            "* PR reviews\n  * Merged https://one.org/1https://two.org/2",
            6,
        ),
        (
            "* PR reviews\n  * Commented [unfinished](https://example.org",
            6,
        ),
        (
            "* PR reviews\n  * Commented note\n* PR reviews\n  * Merged note",
            7,
        ),
        ("* PR reviews\n  * Commented note\n\n## 2024-01-01", 8),
        ("* PR reviews\n  * Commented note\n\n## 2024-01-02", 8),
        (
            "* PR reviews\n  * Commented note\n\n## 2023-01-02\n  * Created note",
            9,
        ),
    ] {
        let input = format!("{header}{body}");
        let error = daily::parse("daily.md", &input).unwrap_err();
        assert!(
            error.starts_with(&format!("daily.md:{line}:")),
            "{body}: {error}"
        );
    }
}

#[test]
fn validates_calendar_dates() {
    assert!(daily::is_date("2000-02-29"));
    for date in [
        "1900-02-29",
        "2023-02-29",
        "2024-04-31",
        "2024-13-01",
        "2024-01-00",
        "2024-1-10",
    ] {
        assert!(!daily::is_date(date), "{date}");
    }
}
