//! Calendar data shared by the gallery renderers.

use worklogs::daily::{self, Action, Kind};

pub struct Year {
    pub year: String,
    pub days: Vec<Day>,
}

pub struct Day {
    pub month: u8,
    pub day: u8,
    pub entries: Vec<Contribution>,
}

pub struct Contribution {
    pub kind: Kind,
    pub action: Action,
    pub url: Option<String>,
}

/// Years run newest first. Each includes every calendar day in date order.
pub fn parse(input: &str) -> Result<Vec<Year>, String> {
    let log = daily::parse("worklogs/daily.md", input)?;
    Ok(log
        .chunk_by(|a, b| a.date[..4] == b.date[..4])
        .map(Year::from_log)
        .collect())
}

impl Year {
    fn from_log(log: &[daily::Day<'_>]) -> Self {
        let year = &log[0].date[..4];
        let mut dates = log.iter().rev().peekable();
        let mut days = Vec::new();
        for month in 1..=12 {
            let ym = format!("{year}-{month:02}");
            for day in 1..=daily::month_length(&ym).unwrap() {
                let date = format!("{ym}-{day:02}");
                let entries = dates
                    .next_if(|item| item.date == date)
                    .into_iter()
                    .flat_map(|item| &item.entries)
                    .map(Contribution::from)
                    .collect();
                days.push(Day {
                    month,
                    day,
                    entries,
                });
            }
        }
        Self {
            year: year.to_owned(),
            days,
        }
    }

    pub fn total(&self) -> usize {
        self.days.iter().map(|day| day.entries.len()).sum()
    }

    pub fn active_days(&self) -> usize {
        self.days
            .iter()
            .filter(|day| !day.entries.is_empty())
            .count()
    }

    /// Weekday of January 1, counting from Sunday (0).
    pub fn first_weekday(&self) -> usize {
        // January 1 of year 1 was a Monday. Each intervening year shifts
        // the weekday by one, plus another day for each leap year.
        let years = self.year.parse::<i32>().unwrap() - 1;
        let leaps = years.div_euclid(4) - years.div_euclid(100) + years.div_euclid(400);
        (1 + years + leaps).rem_euclid(7) as usize
    }
}

impl From<&daily::Entry<'_>> for Contribution {
    fn from(entry: &daily::Entry<'_>) -> Self {
        Self {
            kind: entry.kind,
            action: entry.action,
            url: public_link(entry.target),
        }
    }
}

// Notes, Markdown labels and URLs on unrecognized hosts stay out of the artifact.
fn public_link(target: &str) -> Option<String> {
    let url = if let Some(link) = target.strip_prefix('[') {
        link.strip_suffix(')')?.rsplit_once("](")?.1
    } else {
        target.split_whitespace().next()?
    };
    let address = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let address = address.split('?').next()?;
    let (host, _) = address.split_once('/')?;
    match host {
        "github.com"
        | "rust-lang.zulipchat.com"
        | "internals.rust-lang.org"
        | "users.rust-lang.org"
        | "blog.rust-lang.org"
        | "www.reddit.com"
        | "youtrack.jetbrains.com" => Some(format!("https://{address}")),
        _ => None,
    }
}

#[test]
fn calendar_keeps_empty_days_and_counts_unlinked_work() {
    let log = "# Daily worklogs

## 2024-02-29

* PR reviews
  * Commented private note
  * Merged https://github.com/example/tool/pull/1

## 2023-12-31

* Issue triages
  * Closed https://github.com/example/tool/issues/2
";
    let years = parse(log).unwrap();
    assert_eq!(years.len(), 2);
    let latest = &years[0];
    assert_eq!(latest.year, "2024");
    assert_eq!(latest.total(), 2);
    assert_eq!(latest.active_days(), 1);
    assert_eq!(latest.days.len(), 366);
    assert_eq!(years[1].days.len(), 365);
    let leap_day = &latest.days[59];
    assert_eq!((leap_day.month, leap_day.day), (2, 29));
    assert_eq!(leap_day.entries[0].kind, Kind::PrReview);
    assert_eq!(leap_day.entries[0].action, Action::Commented);
    assert_eq!(leap_day.entries[0].url, None);
    assert_eq!(
        leap_day.entries[1].url.as_deref(),
        Some("https://github.com/example/tool/pull/1")
    );
}

#[test]
fn publish_only_known_links_without_notes_or_queries() {
    assert_eq!(
        public_link("[private label](http://github.com/example/tool/pull/1#review)").as_deref(),
        Some("https://github.com/example/tool/pull/1#review")
    );
    assert_eq!(
        public_link("https://internals.rust-lang.org/t/topic?u=user (note)").as_deref(),
        Some("https://internals.rust-lang.org/t/topic")
    );
    for target in [
        "private note",
        "https://github.com.example.org/internal",
        "https://github.com@internal.example.org/project",
    ] {
        assert_eq!(public_link(target), None);
    }
}

#[test]
fn january_first_counts_gregorian_leap_years() {
    for (year, weekday) in [
        ("1901", 2), // 1900 was not a leap year.
        ("2001", 1), // 2000 was a leap year.
        ("2023", 0),
        ("2028", 6),
    ] {
        let log =
            format!("# Daily worklogs\n\n## {year}-01-01\n\n* PR reviews\n  * Commented note\n");
        let years = parse(&log).unwrap();
        assert_eq!(years[0].first_weekday(), weekday, "{year}");
    }
}
