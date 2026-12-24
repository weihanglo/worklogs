use std::path::Path;
use std::{fs, io};

use worklogs::daily::{self, Day};

#[path = "../../site/heatmap/generate.rs"]
mod heatmap;

struct Entry {
    slug: &'static str,
    title: &'static str,
    preview: &'static str,
    assets: &'static [&'static str],
    generate: fn(&[Day<'_>], &Path) -> io::Result<()>,
}

const ENTRIES: &[Entry] = &[heatmap::ENTRY];

fn main() -> io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("worklogs/daily.md");
    let input = fs::read_to_string(&path)?;
    build(&input, &root.join("target/pages"))
}

fn build(input: &str, output: &Path) -> io::Result<()> {
    let days = daily::parse("worklogs/daily.md", input)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;

    let site = Path::new(env!("CARGO_MANIFEST_DIR")).join("site");
    // A removed entry must disappear from the next build, even when building locally.
    if output.exists() {
        fs::remove_dir_all(output)?;
    }
    fs::create_dir_all(output)?;
    fs::copy(site.join("style.css"), output.join("style.css"))?;

    let mut cards = String::new();
    for entry in ENTRIES {
        let slug = entry.slug;
        let preview = entry.preview;
        let title = entry.title;
        let dir = output.join(slug);
        fs::create_dir(&dir)?;
        (entry.generate)(&days, &dir)?;

        // Generators and their inputs can live alongside an entry without going public.
        for file in ["index.html"].iter().chain(entry.assets) {
            let path = Path::new(slug).join(file);
            fs::copy(site.join(&path), output.join(&path)).map_err(|err| {
                io::Error::new(
                    err.kind(),
                    format!("could not copy {} ({err})", path.display()),
                )
            })?;
        }
        cards.push_str(&format!(
            r#"<a class="card" href="{slug}/index.html">
  <img src="{slug}/{preview}" alt="">
  <span>{title} <span aria-hidden="true">↗</span></span>
</a>
"#
        ));
    }
    let index = fs::read_to_string(site.join("index.html"))?.replace("<!-- entries -->", &cards);
    fs::write(output.join("index.html"), index)
}

#[test]
fn invalid_log_preserves_previous_build() -> io::Result<()> {
    let output = std::env::temp_dir().join(format!("worklogs-site-{}", std::process::id()));
    fs::create_dir(&output)?;
    let previous = output.join("previous");
    fs::write(&previous, "previous build")?;

    let error = build("bad input", &output).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(fs::read_to_string(previous)?, "previous build");
    fs::remove_dir_all(output)
}
