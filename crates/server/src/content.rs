//! The lab's words: `content/site.toml` and one Markdown file per project.
//!
//! A project file is TOML front matter between `+++` lines, then the body:
//!
//! ```text
//! +++
//! title = "oink"
//! kicker = "EEG viewer"
//! summary = "One or two sentences for the card."
//! +++
//! The longer write-up, in Markdown.
//! ```
//!
//! Files are named `NN-slug.md`; the number sets the order on the home page.

use serde::Deserialize;

#[derive(rust_embed::Embed)]
#[folder = "$CARGO_MANIFEST_DIR/../../content"]
struct Content;

#[derive(Deserialize, Clone)]
pub struct Meta {
    pub title: String,
    /// A few words saying what kind of thing this is.
    pub kicker: String,
    /// The blurb on the home page.
    pub summary: String,
    /// Which of the lab's threads this belongs to.
    #[serde(default)]
    pub thread: String,
    #[serde(default)]
    pub repo: Option<String>,
    #[serde(default)]
    pub demo: Option<String>,
    /// What the `demo` link says, when it is not a demo (a leaderboard, say). Defaults to "Live demo".
    #[serde(default)]
    pub demo_label: Option<String>,
    /// File name under `static/media/`.
    #[serde(default)]
    pub media: Option<String>,
    #[serde(default)]
    pub media_alt: String,
    /// Shown under the picture on the project's own page, not on its card.
    #[serde(default)]
    pub media_caption: Option<String>,
    /// `cover` (default) crops to the window; `contain` shows the whole image on white,
    /// `dark` on near-black; `natural` lets the image set the window's shape.
    #[serde(default)]
    pub fit: Option<String>,
    /// Shown on the home page with a window. Others appear in the index only.
    #[serde(default)]
    pub featured: bool,
    /// A trained model: listed on the Models shelf of the home page, ahead of the software.
    #[serde(default)]
    pub model: bool,
    /// Left out of the site entirely: no card, no page, no index entry. The file stays
    /// so the project can come back by deleting this line.
    #[serde(default)]
    pub hidden: bool,
}

pub struct Project {
    pub slug: String,
    pub meta: Meta,
    /// Rendered Markdown body.
    pub html: String,
}

impl Project {
    /// The route of this project's own page, without a trailing slash.
    pub fn page(&self) -> String {
        format!("/work/{}", self.slug)
    }
}

#[derive(Deserialize, Clone)]
pub struct Person {
    pub name: String,
    pub role: String,
    /// Palette of this person's pig. See `crates/pig`.
    pub pig: String,
    #[serde(default)]
    pub lead: bool,
    #[serde(default)]
    pub link: Option<String>,
}

#[derive(Deserialize, Clone)]
pub struct Thread {
    pub key: String,
    pub name: String,
    /// Shown in the row of threads under the lab's introduction.
    #[serde(default)]
    pub text: String,
    /// False keeps a thread as a label on its projects without a column of its own.
    #[serde(default = "yes")]
    pub listed: bool,
}

fn yes() -> bool {
    true
}

#[derive(Deserialize, Clone)]
pub struct Lab {
    pub name: String,
    pub long_name: String,
    pub place: String,
    pub tagline: String,
    pub about: Vec<String>,
    pub github: String,
    #[serde(default)]
    pub email: Option<String>,
    /// Palette of the lab's own pig: the hero, the nav mark, the icon.
    #[serde(default = "default_pig")]
    pub pig: String,
    /// Where the built site will be published, such as
    /// `https://example.org` or `https://example.github.io/lab`.
    #[serde(default)]
    pub url: Option<String>,
}

fn default_pig() -> String {
    pig::POSTER.name.to_string()
}

#[derive(Deserialize, Clone)]
pub struct Site {
    pub lab: Lab,
    pub threads: Vec<Thread>,
    pub people: Vec<Person>,
}

pub struct Library {
    pub site: Site,
    pub projects: Vec<Project>,
    /// Finished pages published as they are: `content/pages/a/b.html` is served at `/a/b`.
    pub pages: Vec<(String, Vec<u8>)>,
}

/// A picture in the notes, written as a fenced `picture` block.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Picture {
    /// File name under `static/media/`.
    file: String,
    alt: String,
    caption: Option<String>,
}

fn picture(source: &str) -> Result<String, String> {
    let picture: Picture = toml::from_str(source).map_err(|e| format!("picture: {}", e.message()))?;
    if picture.file.contains(['/', '"']) {
        return Err(format!(
            "picture \"{}\": give a file name in static/media/",
            picture.file
        ));
    }
    Ok(maud::html! {
        figure.pic {
            // The address is moved to the file's cache-forever URL when the page is drawn.
            img src={ "/media/" (picture.file) } alt=(picture.alt) loading="lazy" decoding="async";
            @if let Some(caption) = picture.caption.filter(|caption| !caption.trim().is_empty()) {
                figcaption { (caption) }
            }
        }
    }
    .into_string())
}

/// A page of our own shown inside the notes, written as a fenced `frame` block.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Frame {
    /// Address of a page in `content/pages/`, such as `/work/bucket/map`.
    page: String,
    /// Width over height, such as "11 / 9".
    ratio: String,
    /// What the page shows, for people who cannot see it.
    title: String,
    caption: Option<String>,
}

fn frame(source: &str) -> Result<String, String> {
    let frame: Frame = toml::from_str(source).map_err(|e| format!("frame: {}", e.message()))?;
    let route = frame.page.trim_end_matches('/').trim_start_matches('/');
    if !frame.page.starts_with('/') || Content::get(&format!("pages/{route}.html")).is_none() {
        return Err(format!("frame \"{}\": there is no content/pages/{route}.html", frame.page));
    }
    if !frame.ratio.chars().all(|c| c.is_ascii_digit() || matches!(c, ' ' | '/' | '.')) {
        return Err(format!("frame \"{}\": ratio should look like \"11 / 9\"", frame.page));
    }
    Ok(maud::html! {
        figure.pic {
            iframe src={ "/" (route) } title=(frame.title) loading="lazy" style={ "aspect-ratio:" (frame.ratio) } {}
            @if let Some(caption) = frame.caption.filter(|caption| !caption.trim().is_empty()) {
                figcaption { (caption) }
            }
        }
    }
    .into_string())
}

/// Markdown to HTML. A fenced block marked `chart`, `picture` or `frame` is drawn as a
/// figure instead of being shown as code.
fn markdown(source: &str) -> Result<String, String> {
    use pulldown_cmark::{html, CodeBlockKind, Event, Options, Parser, Tag, TagEnd};
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_SMART_PUNCTUATION;
    let mut events = Vec::new();
    let mut block: Option<(String, String)> = None;
    for event in Parser::new_ext(source, options) {
        match (&mut block, event) {
            (None, Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(kind))))
                if matches!(kind.as_ref(), "chart" | "picture" | "frame") =>
            {
                block = Some((kind.to_string(), String::new()));
            }
            (Some((_, spec)), Event::Text(text)) => spec.push_str(&text),
            (Some((kind, spec)), Event::End(TagEnd::CodeBlock)) => {
                let figure = match kind.as_str() {
                    "chart" => crate::chart::render(spec)?,
                    "frame" => frame(spec)?,
                    _ => picture(spec)?,
                };
                events.push(Event::Html(figure.into()));
                block = None;
            }
            (_, event) => events.push(event),
        }
    }
    let mut out = String::with_capacity(source.len() * 3 / 2);
    html::push_html(&mut out, events.into_iter());
    Ok(out)
}

fn parse_project(name: &str, text: &str) -> Result<Project, String> {
    let rest = text
        .strip_prefix("+++")
        .ok_or_else(|| format!("{name}: missing +++ front matter"))?;
    let (front, body) = rest
        .split_once("\n+++")
        .ok_or_else(|| format!("{name}: front matter is not closed"))?;
    let meta: Meta = toml::from_str(front).map_err(|e| format!("{name}: {e}"))?;
    let stem = name.rsplit('/').next().unwrap_or(name).trim_end_matches(".md");
    let slug = stem
        .trim_start_matches(|c: char| c.is_ascii_digit())
        .trim_start_matches('-');
    Ok(Project {
        slug: slug.to_string(),
        meta,
        html: markdown(body.trim_start_matches('+').trim()).map_err(|e| format!("{name}: {e}"))?,
    })
}

/// `/work/<slug>` links in rendered HTML that name no project in `projects`.
fn dead_work_links(html: &str, projects: &[Project]) -> Vec<String> {
    html.split("href=\"/work/")
        .skip(1)
        .map(|rest| rest.split(['"', '/', '#']).next().unwrap_or_default())
        .filter(|slug| !projects.iter().any(|p| p.slug == *slug))
        .map(|slug| format!("/work/{slug}"))
        .collect()
}

impl Library {
    /// Read everything. Problems are returned together so one typo does not hide another.
    pub fn load() -> Result<Library, String> {
        let read = |path: &str| -> Result<String, String> {
            let file = Content::get(path).ok_or_else(|| format!("{path}: not found"))?;
            String::from_utf8(file.data.into_owned()).map_err(|_| format!("{path}: not UTF-8"))
        };
        let site: Site = toml::from_str(&read("site.toml")?).map_err(|e| format!("site.toml: {e}"))?;

        let mut names: Vec<String> = Content::iter()
            .map(|p| p.to_string())
            .filter(|p| p.starts_with("work/") && p.ends_with(".md"))
            .collect();
        names.sort();
        let mut projects = Vec::new();
        let mut problems = Vec::new();
        for name in &names {
            match read(name).and_then(|text| parse_project(name, &text)) {
                Ok(p) if p.meta.hidden => {}
                Ok(p) => projects.push(p),
                Err(e) => problems.push(e),
            }
        }
        // A link to a project page that is not built (hidden, renamed or mistyped) is an error.
        for p in &projects {
            for dead in dead_work_links(&p.html, &projects) {
                problems.push(format!("work/{}: links to {dead}, which is not on the site", p.slug));
            }
        }
        if problems.is_empty() {
            let mut pages: Vec<(String, Vec<u8>)> = Content::iter()
                .filter_map(|p| {
                    let route = p.strip_prefix("pages/")?.strip_suffix(".html")?.to_string();
                    Some((format!("/{route}"), Content::get(&p)?.data.into_owned()))
                })
                .collect();
            pages.sort();
            Ok(Library { site, projects, pages })
        } else {
            Err(problems.join("\n"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_files_parse() {
        let p = parse_project(
            "work/03-oink.md",
            "+++\ntitle = \"oink\"\nkicker = \"EEG viewer\"\nsummary = \"Fast.\"\nfeatured = true\n+++\n\nIt *is* fast.\n",
        )
        .unwrap();
        assert_eq!(p.slug, "oink");
        assert!(p.meta.featured);
        assert_eq!(p.html.trim(), "<p>It <em>is</em> fast.</p>");
        assert_eq!(p.page(), "/work/oink");
    }

    #[test]
    fn unclosed_front_matter_is_an_error() {
        assert!(parse_project("work/x.md", "+++\ntitle = \"x\"\n").is_err());
        assert!(parse_project("work/x.md", "no front matter").is_err());
    }

    #[test]
    fn the_real_content_loads() {
        let lib = Library::load().unwrap();
        assert!(!lib.projects.is_empty());
        assert_eq!(lib.site.people.iter().filter(|p| p.lead).count(), 1);
        let mut slugs: Vec<_> = lib.projects.iter().map(|p| p.slug.as_str()).collect();
        slugs.sort();
        slugs.dedup();
        assert_eq!(slugs.len(), lib.projects.len(), "slugs must be unique");
    }

    #[test]
    fn a_frame_block_needs_a_page_that_exists() {
        let good = "```frame\npage = \"/work/bucket/map\"\nratio = \"11 / 9\"\ntitle = \"A skull\"\n```\n";
        assert!(markdown(good).unwrap().contains("<iframe src=\"/work/bucket/map\""));
        assert!(markdown(&good.replace("bucket/map", "bucket/none")).is_err());
        assert!(markdown(&good.replace("11 / 9", "1;color:red")).is_err());
    }

    #[test]
    fn a_picture_block_can_omit_its_caption() {
        let good = "```picture\nfile = \"pig.webp\"\nalt = \"A pig\"\ncaption = \"Not a real tweet.\"\n```\n";
        let html = super::markdown(good).unwrap();
        assert!(html.contains("<img src=\"/media/pig.webp\" alt=\"A pig\""));
        assert!(html.contains("<figcaption>Not a real tweet.</figcaption>"));
        assert!(!super::markdown(&good.replace("Not a real tweet.", " ")).unwrap().contains("<figcaption"));
        assert!(!super::markdown(&good.replace("caption = \"Not a real tweet.\"\n", "")).unwrap().contains("<figcaption"));
    }

    #[test]
    fn hidden_projects_parse_and_dead_links_are_found() {
        let text = "+++\ntitle = \"x\"\nkicker = \"k\"\nsummary = \"s\"\nhidden = true\n+++\n\nSee [y](/work/y) and [z](/work/z/).\n";
        let p = parse_project("work/01-x.md", text).unwrap();
        assert!(p.meta.hidden);
        let y = parse_project("work/02-y.md", "+++\ntitle = \"y\"\nkicker = \"k\"\nsummary = \"s\"\n+++\n").unwrap();
        assert_eq!(dead_work_links(&p.html, &[y]), vec!["/work/z".to_string()]);
    }

}
