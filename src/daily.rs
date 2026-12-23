//! Daily worklog Markdown shared by the repository commands.

use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    IssueTriage,
    RfcReview,
    FcpReview,
    PrReview,
    PrSubmission,
    Discussion,
    Research,
}

impl FromStr for Kind {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let kind = match s {
            "Issue triages" => Kind::IssueTriage,
            "RFC reviews" => Kind::RfcReview,
            "FCP reviews" => Kind::FcpReview,
            "PR reviews" => Kind::PrReview,
            "PR submissions" => Kind::PrSubmission,
            "Discussions" => Kind::Discussion,
            "Researches" => Kind::Research,
            _ => return Err(format!("Unrecognizable kind `{s}`")),
        };
        Ok(kind)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Closed,
    Commented,
    Created,
    Merged,
    Tracked,
    Updated,
    Mentored,
    Moderated,
}

impl FromStr for Action {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let action = match s {
            "Closed" => Action::Closed,
            "Commented" => Action::Commented,
            "Created" => Action::Created,
            "Merged" => Action::Merged,
            "Tracked" => Action::Tracked,
            "Updated" => Action::Updated,
            "Mentored" => Action::Mentored,
            "Moderated" => Action::Moderated,
            _ => return Err(format!("Unrecognizable action `{s}`")),
        };
        Ok(action)
    }
}

#[derive(Debug)]
pub struct Day<'a> {
    pub date: &'a str,
    /// One-based heading line in the original Markdown, including blank lines.
    pub line: usize,
    pub entries: Vec<Entry<'a>>,
}

#[derive(Debug)]
pub struct Entry<'a> {
    pub kind: Kind,
    pub action: Action,
    /// A URL, Markdown link, or description of work without a public link.
    pub target: &'a str,
}

impl Entry<'_> {
    pub fn canonical_target(&self) -> &str {
        self.target
            .rsplit_once('#')
            .map_or(self.target, |(url, _)| url)
    }
}

/// Number of days in a YYYY-MM calendar month.
pub fn month_length(text: &str) -> Option<u8> {
    let (year, month) = text.split_once('-')?;
    if year.len() != 4 || !year.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let year = year.parse::<u16>().ok()?;
    match month {
        "01" | "03" | "05" | "07" | "08" | "10" | "12" => Some(31),
        "04" | "06" | "09" | "11" => Some(30),
        "02" if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => Some(29),
        "02" => Some(28),
        _ => None,
    }
}

pub fn is_date(text: &str) -> bool {
    let Some((month, day)) = text.rsplit_once('-') else {
        return false;
    };
    let Some(last) = month_length(month) else {
        return false;
    };
    day.len() == 2
        && day.bytes().all(|b| b.is_ascii_digit())
        && day.parse::<u8>().is_ok_and(|d| (1..=last).contains(&d))
}

fn validate_target(target: &str) -> Result<(), &'static str> {
    if target.is_empty() || target.trim() != target {
        return Err("expected a nonempty target after the action");
    }
    let url = if let Some(link) = target.strip_prefix('[') {
        let (label, url) = link
            .strip_suffix(')')
            .and_then(|s| s.split_once("]("))
            .ok_or("expected a Markdown link")?;
        if label.is_empty() {
            return Err("expected a link label");
        }
        url
    } else if target.starts_with("http") {
        // Some older links have a parenthesized event name after the URL.
        match target.split_once(' ') {
            Some((url, note)) if note.starts_with('(') && note.ends_with(')') => url,
            _ => target,
        }
    } else {
        // Private work and research may have only a description.
        if target
            .split_once(' ')
            .is_some_and(|(first, _)| first.parse::<Action>().is_ok())
        {
            return Err("expected one action per entry");
        }
        return Ok(());
    };
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .ok_or("expected an HTTP or HTTPS link")?;
    if rest.is_empty()
        || rest.starts_with(['/', '?', '#'])
        || rest.contains(char::is_whitespace)
        || rest.contains("://")
    {
        return Err("expected one URL per entry");
    }
    Ok(())
}

fn parse_entry(kind: Kind, text: &str) -> Result<Entry<'_>, String> {
    let (action, target) = text
        .strip_prefix("  * ")
        .and_then(|s| s.split_once(' '))
        .ok_or("expected an indented `  * Action target` entry")?;
    let action = action.parse::<Action>()?;
    validate_target(target)?;
    Ok(Entry {
        kind,
        action,
        target,
    })
}

/// Parse the complete log in newest-first order. A malformed entry fails the
/// whole operation, including when it lies outside a requested reporting range.
pub fn parse<'a>(source: &str, input: &'a str) -> Result<Vec<Day<'a>>, String> {
    let mut lines = input.lines().enumerate().map(|(i, line)| (i + 1, line));
    if lines.next() != Some((1, "# Daily worklogs")) {
        return Err(format!("{source}:1: expected `# Daily worklogs`"));
    }
    if lines.next() != Some((2, "")) {
        return Err(format!("{source}:2: expected a blank line after the title"));
    }

    let mut lines = lines.filter(|(_, text)| !text.is_empty()).peekable();
    let mut days: Vec<Day<'_>> = Vec::new();
    while let Some((line, heading)) = lines.next() {
        let date = heading
            .strip_prefix("## ")
            .filter(|s| is_date(s))
            .ok_or_else(|| format!("{source}:{line}: expected a valid `## YYYY-MM-DD` heading"))?;
        if let Some(previous) = days.last()
            && date >= previous.date
        {
            return Err(format!(
                "{source}:{line}: {date} must be earlier than {}",
                previous.date
            ));
        }
        let mut entries: Vec<Entry<'_>> = Vec::new();
        while let Some((n, label)) = lines.next_if(|(_, l)| !l.starts_with("## ")) {
            let kind = label
                .strip_prefix("* ")
                .ok_or_else(|| format!("{source}:{n}: expected a category starting with `* `"))?
                .parse::<Kind>()
                .map_err(|e| format!("{source}:{n}: {e}"))?;
            if entries.iter().any(|entry| entry.kind == kind) {
                return Err(format!("{source}:{n}: duplicate category `{label}`"));
            }
            let start = entries.len();
            while let Some((i, text)) = lines.next_if(|(_, l)| !l.starts_with(['#', '*'])) {
                let entry = parse_entry(kind, text).map_err(|e| format!("{source}:{i}: {e}"))?;
                entries.push(entry);
            }
            if entries.len() == start {
                return Err(format!("{source}:{n}: category has no entries"));
            }
        }
        if entries.is_empty() {
            return Err(format!("{source}:{line}: {date} has no entries"));
        }
        days.push(Day {
            date,
            line,
            entries,
        });
    }
    if days.is_empty() {
        return Err(format!("{source}:3: expected a daily heading"));
    }
    Ok(days)
}
