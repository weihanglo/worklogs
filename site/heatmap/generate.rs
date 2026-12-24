use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;
use std::{fs, io};

use worklogs::daily::{self, Day, Kind};

pub(super) const ENTRY: super::Entry = super::Entry {
    slug: "heatmap",
    title: "Contribution heatmap",
    preview: "preview.svg",
    assets: &["style.css", "heatmap.js"],
    generate,
};

// Fixed lower bounds keep colors comparable across years and filters.
const SCALE: &[(usize, &str)] = &[
    (0, "#2b3b52"),
    (1, "#694b82"),
    (2, "#ae4978"),
    (4, "#eb5e64"),
    (6, "#ff965b"),
    (9, "#ffda80"),
];

fn generate(days: &[Day<'_>], dir: &Path) -> io::Result<()> {
    fs::write(dir.join(ENTRY.preview), preview(days))?;
    // A classic script works from a local file as well as under a Pages subpath.
    let mut data = String::from("const scale = [\n");
    for (min, color) in SCALE {
        writeln!(data, r#"[{min},"{color}"],"#).unwrap();
    }
    data.push_str("];\nconst days = {\n");
    for day in days {
        writeln!(data, r#""{}":["#, day.date).unwrap();
        for entry in &day.entries {
            let kind = match entry.kind {
                Kind::IssueTriage => "Issue triage",
                Kind::RfcReview => "RFC reviews",
                Kind::FcpReview => "FCP reviews",
                Kind::PrReview => "PR reviews",
                Kind::PrSubmission => "PR submissions",
                Kind::Discussion => "Discussions",
                Kind::Research => "Research",
            };
            let url = public_link(entry.target).unwrap_or_default();
            writeln!(
                data,
                r#"["{kind}","{:?}","{}"],"#,
                entry.action,
                url.escape_default()
            )
            .unwrap();
        }
        data.push_str("],\n");
    }
    data.push_str("};\n");
    fs::write(dir.join("data.js"), data)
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

fn preview(days: &[Day<'_>]) -> String {
    let year = &days[0].date[..4];
    let counts: HashMap<_, _> = days
        .iter()
        .take_while(|day| day.date.starts_with(year))
        .map(|day| (day.date, day.entries.len()))
        .collect();
    let total: usize = counts.values().sum();
    let entries = if total == 1 { "entry" } else { "entries" };
    let active = counts.len();
    let label = if active == 1 { "day" } else { "days" };
    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1056 528" font-family="system-ui,sans-serif">
<rect width="1056" height="528" fill="#152438"/>
<text x="39" y="74" fill="#fff9ee" font-size="48" font-weight="700">{year}</text>
<text x="1016" y="68" fill="#fff9ee" text-anchor="end" font-size="22">{total} {entries} · {active} active {label}</text>
<g fill="#c2cedd" text-anchor="middle" font-size="15">
"##
    );
    for d in 1..=31 {
        writeln!(svg, r#"<text x="{}" y="119">{d}</text>"#, 73 + d * 30).unwrap();
    }
    for (i, month) in [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ]
    .iter()
    .enumerate()
    {
        let y = 138 + i * 30;
        writeln!(svg, r#"<text x="54" y="{}">{month}</text>"#, y + 18).unwrap();
        let ym = format!("{year}-{:02}", i + 1);
        for d in 1..=daily::month_length(&ym).unwrap() {
            let date = format!("{ym}-{d:02}");
            let count = counts.get(date.as_str()).copied().unwrap_or(0);
            let (_, color) = SCALE.iter().rev().find(|(min, _)| count >= *min).unwrap();
            let x = 90 + (usize::from(d) - 1) * 30;
            writeln!(
                svg,
                r#"<rect x="{x}" y="{y}" width="26" height="26" rx="5" fill="{color}"/>"#
            )
            .unwrap();
        }
    }
    svg.push_str("</g></svg>\n");
    svg
}

#[test]
fn preview_uses_only_the_latest_year() {
    let source = "# Daily worklogs

## 2024-02-29

* PR reviews
  * Commented private note

## 2023-12-31

* PR reviews
  * Merged https://github.com/example/tool/pull/1
";
    let days = daily::parse("daily.md", source).unwrap();
    let svg = preview(&days);
    assert!(svg.contains("1 entry · 1 active day"));
    assert!(!svg.contains("private note"));
    assert_eq!(svg.matches("<rect x=").count(), 366);
    assert_eq!(preview(&days[1..]).matches("<rect x=").count(), 365);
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
