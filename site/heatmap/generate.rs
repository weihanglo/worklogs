use std::fmt::Write as _;
use std::path::Path;
use std::{fs, io};

use worklogs::daily::Kind;

use crate::model::Year;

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

fn generate(years: &[Year], dir: &Path) -> io::Result<()> {
    fs::write(dir.join(ENTRY.preview), preview(&years[0]))?;
    // A classic script works from a local file as well as under a Pages subpath.
    let mut data = String::from("const scale = [\n");
    for (min, color) in SCALE {
        writeln!(data, r#"[{min},"{color}"],"#).unwrap();
    }
    data.push_str("];\nconst days = {\n");
    for year in years {
        for day in &year.days {
            writeln!(data, r#""{}-{:02}-{:02}":["#, year.year, day.month, day.day).unwrap();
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
                let url = entry.url.as_deref().unwrap_or_default();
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
    }
    data.push_str("};\n");
    fs::write(dir.join("data.js"), data)
}

fn preview(calendar: &Year) -> String {
    let year = &calendar.year;
    let total = calendar.total();
    let entries = if total == 1 { "entry" } else { "entries" };
    let active = calendar.active_days();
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
    }
    for day in &calendar.days {
        let count = day.entries.len();
        let (_, color) = SCALE.iter().rev().find(|(min, _)| count >= *min).unwrap();
        let x = 90 + (usize::from(day.day) - 1) * 30;
        let y = 138 + (usize::from(day.month) - 1) * 30;
        writeln!(
            svg,
            r#"<rect x="{x}" y="{y}" width="26" height="26" rx="5" fill="{color}"/>"#
        )
        .unwrap();
    }
    svg.push_str("</g></svg>\n");
    svg
}
