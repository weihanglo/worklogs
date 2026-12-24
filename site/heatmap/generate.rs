use std::fmt::Write as _;
use std::path::Path;
use std::{fs, io};

use worklogs::daily::Kind;

use crate::model::Year;

pub(super) const ENTRY: super::Entry = super::Entry {
    slug: "heatmap",
    title: "Contribution heatmap",
    preview: "preview.svg",
    assets: &["style.css", "activity.js", "heatmap.js"],
    generate,
};

// Fixed lower bounds keep colors comparable across years.
const SCALE: &[(usize, &str)] = &[
    (0, "#ebedf0"),
    (1, "#9be9a8"),
    (3, "#40c463"),
    (5, "#30a14e"),
    (8, "#216e39"),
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
    let offset = calendar.first_weekday();
    let weeks = (offset + calendar.days.len()).div_ceil(7);
    let width = 96 + weeks * 18;
    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} 272" font-family="system-ui,sans-serif" font-size="14" fill="#1f2328">
<rect width="100%" height="100%" fill="#ffffff"/>
<text x="26" y="43" font-size="22" font-weight="600">{total} {entries} in {year}</text>
<text x="26" y="244" fill="#59636e">{active} active {label}</text>
<text x="26" y="119">Mon</text>
<text x="26" y="155">Wed</text>
<text x="26" y="191">Fri</text>
"##
    );
    let months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    for (index, day) in calendar.days.iter().enumerate() {
        let slot = index + offset;
        let x = 72 + (slot / 7) * 18;
        let y = 89 + (slot % 7) * 18;
        if day.day == 1 {
            let month = months[usize::from(day.month) - 1];
            writeln!(svg, r#"<text x="{x}" y="78">{month}</text>"#).unwrap();
        }
        let count = day.entries.len();
        let (_, color) = SCALE.iter().rev().find(|(min, _)| count >= *min).unwrap();
        square(&mut svg, x, y, color);
    }
    let legend = width - 156;
    writeln!(svg, r#"<text x="{}" y="244">Less</text>"#, legend - 39).unwrap();
    for (i, (_, color)) in SCALE.iter().enumerate() {
        square(&mut svg, legend + i * 18, 231, color);
    }
    writeln!(svg, r#"<text x="{}" y="244">More</text>"#, legend + 96).unwrap();
    svg.push_str("</svg>\n");
    svg
}

fn square(svg: &mut String, x: usize, y: usize, color: &str) {
    writeln!(
        svg,
        r#"<rect x="{x}" y="{y}" width="15" height="15" rx="3" fill="{color}" stroke="black" stroke-opacity=".06"/>"#
    )
    .unwrap();
}
