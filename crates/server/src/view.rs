//! The pages, as Rust. Each function returns a finished HTML document.

use crate::art;
use crate::assets::Store;
use crate::content::{Library, Project};
use base64::Engine;
use maud::{html, Markup, PreEscaped, DOCTYPE};
use sha2::{Digest, Sha256};

pub struct Ctx<'a> {
    pub store: &'a Store,
    pub lib: &'a Library,
    /// Scheme and host the site is published at, or empty when not known.
    pub origin: &'a str,
}

/// The one inline script: load the WebAssembly module. Its hash goes in the
/// Content-Security-Policy, so keep this the single source of its text.
fn boot_script(store: &Store) -> String {
    format!(
        "import init from \"{}\";init({{module_or_path:\"{}\"}});",
        store.url("wasm/fx.js"),
        store.url("wasm/fx_bg.wasm")
    )
}

/// The Content-Security-Policy. It travels in a `<meta>` tag, so the pages
/// keep it on static hosts where response headers cannot be set. The one
/// inline script is allowed by its hash and nothing else is.
fn policy(store: &Store, has_wasm: bool) -> String {
    let script = if has_wasm {
        let hash = base64::engine::general_purpose::STANDARD.encode(Sha256::digest(boot_script(store)));
        format!("script-src 'self' 'wasm-unsafe-eval' 'sha256-{hash}'")
    } else {
        "script-src 'none'".to_string()
    };
    format!(
        "default-src 'self'; {script}; style-src 'self' 'unsafe-inline'; img-src 'self' data:; \
         font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'none'"
    )
}

/// Markdown is written with addresses from the site's root (`/work/oink`).
/// Move them under the base path, and give page addresses their closing slash
/// so a static host does not have to redirect.
fn rebase(store: &Store, html: &str) -> String {
    let mut out = String::with_capacity(html.len() + 64);
    let mut rest = html;
    loop {
        let next = ["href=\"/", "src=\"/"]
            .iter()
            .filter_map(|attr| rest.find(attr).map(|at| at + attr.len() - 1))
            .min();
        let Some(start) = next else { break };
        let end = rest[start..].find('"').map_or(rest.len(), |len| start + len);
        let address = &rest[start..end];
        out.push_str(&rest[..start]);
        if address.starts_with("//") {
            out.push_str(address);
        } else {
            let (path, tail) = match address.find(['#', '?']) {
                Some(at) => address.split_at(at),
                None => (address, ""),
            };
            let is_file = path.rsplit('/').next().is_some_and(|last| last.contains('.'));
            if let Some(picture) = path.strip_prefix("/media/") {
                // A picture in the notes: point at the file's cache-forever URL, and give
                // its size so the text below does not jump when it arrives.
                let file = format!("media/{picture}");
                out.push_str(&store.url(&file));
                out.push_str(tail);
                let size = store.get(&file).and_then(|asset| dimensions(asset.body()));
                if let (Some((w, h)), true) = (size, rest[..start].ends_with("src=\"")) {
                    out.push_str(&format!("\" width=\"{w}\" height=\"{h}"));
                }
                rest = &rest[end..];
                continue;
            }
            out.push_str(&store.link(path));
            if !path.ends_with('/') && !is_file {
                out.push('/');
            }
            out.push_str(tail);
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// The address of a project's own page.
fn page_of(ctx: &Ctx, project: &Project) -> String {
    ctx.store.link(&format!("{}/", project.page()))
}

/// Width and height of a WebP or PNG, so images reserve their space before loading.
fn dimensions(data: &[u8]) -> Option<(u32, u32)> {
    let le24 = |i: usize| u32::from(data[i]) | u32::from(data[i + 1]) << 8 | u32::from(data[i + 2]) << 16;
    if data.len() > 30 && &data[..4] == b"RIFF" && &data[8..12] == b"WEBP" {
        return match &data[12..16] {
            b"VP8X" => Some((le24(24) + 1, le24(27) + 1)),
            b"VP8 " => Some((
                u32::from(u16::from_le_bytes([data[26], data[27]]) & 0x3fff),
                u32::from(u16::from_le_bytes([data[28], data[29]]) & 0x3fff),
            )),
            b"VP8L" => {
                let bits = u32::from_le_bytes([data[21], data[22], data[23], data[24]]);
                Some(((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1))
            }
            _ => None,
        };
    }
    if data.len() > 24 && &data[..8] == b"\x89PNG\r\n\x1a\n" {
        let be = |i: usize| u32::from_be_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]]);
        return Some((be(16), be(20)));
    }
    None
}

fn pig(ctx: &Ctx, palette: &str) -> Markup {
    html! {
        img src=(ctx.store.url(&format!("pig/{palette}.png"))) width=(pig::W) height=(pig::H) alt="" decoding="async";
    }
}

fn fonts(store: &Store) -> String {
    format!(
        "@font-face{{font-family:\"Allo\";src:url({}) format(\"woff2\");font-weight:400 900;font-display:swap}}\
         @font-face{{font-family:\"Paper Mono\";src:url({}) format(\"woff2\");font-weight:100 800;font-display:swap}}",
        store.url("fonts/Allo.woff2"),
        store.url("fonts/PaperMono.woff2"),
    )
}

struct Page<'a> {
    title: &'a str,
    description: &'a str,
    path: &'a str,
    class: &'a str,
}

fn document(ctx: &Ctx, page: Page, body: Markup) -> String {
    let store = ctx.store;
    let lab = &ctx.lib.site.lab;
    let has_wasm = store.has("wasm/fx.js") && store.has("wasm/fx_bg.wasm");
    let here = format!("{}{}", ctx.origin, store.link(page.path));
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta http-equiv="Content-Security-Policy" content=(policy(store, has_wasm));
                meta name="viewport" content="width=device-width,initial-scale=1";
                title { (page.title) }
                meta name="description" content=(page.description);
                meta name="theme-color" content="#d8a798";
                link rel="icon" type="image/png" href=(store.url("icon.png"));
                link rel="preload" as="font" type="font/woff2" crossorigin href=(store.url("fonts/PaperMono.woff2"));
                link rel="preload" as="font" type="font/woff2" crossorigin href=(store.url("fonts/Allo.woff2"));
                @if has_wasm {
                    link rel="modulepreload" href=(store.url("wasm/fx.js"));
                    link rel="preload" as="fetch" type="application/wasm" crossorigin href=(store.url("wasm/fx_bg.wasm"));
                }
                meta property="og:type" content="website";
                meta property="og:site_name" content=(lab.name);
                meta property="og:title" content=(page.title);
                meta property="og:description" content=(page.description);
                meta property="og:image" content={ (ctx.origin) (store.url("card.png")) };
                @if !ctx.origin.is_empty() { meta property="og:url" content=(here); }
                meta name="twitter:card" content="summary_large_image";
                link rel="canonical" href=(here);
                style { (PreEscaped(fonts(store))) (PreEscaped(store.text("css/site.css"))) }
            }
            body class=(page.class) {
                (body)
                @if has_wasm {
                    script type="module" { (PreEscaped(boot_script(store))) }
                }
            }
        }
    }
    .into_string()
}

/// A pig in type, facing right then facing left: each is the two lines above the legs and
/// two frames of legs.
type Facing = (&'static str, (&'static str, &'static str));
type Trotter = (Facing, Facing);
const BIG: Trotter = (
    ("  ,-----. ^  ^\n~(       ('oo')\n", (r"  `-/\-/\'", "  `-||-||'")),
    (" ^  ^ ,-----.\n('oo')       )~\n", (r"     `/\-/\-'", "     `||-||-'")),
);
const KID: Trotter = (
    ("  ,--.^ ^\n~(   ('oo')\n", (r"  `/\/\'", "  `||||'")),
    (" ^ ^.--,\n('oo')   )~\n", (r"     `/\/\'", "     `||||'")),
);
/// The pigs that can walk the footer. The script sends them out a group at a time, from
/// one side or the other, and the next group only once the last one has gone.
const TROTTERS: [(&str, Trotter); 4] = [("big", BIG), ("kid", KID), ("kid", KID), ("big", BIG)];

/// The footer's scene, seven rows of type: stars and a moon, then fences, trees and a
/// barn standing on a line of grass. The pigs walk in front of it. Brighter marks are wrapped in `<b>`.
fn pasture(cols: usize, seed: u32, compact: bool) -> String {
    const ROWS: usize = 7;
    let mut state = seed | 1;
    let mut next = move |n: u32| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state % n
    };
    let mut grid = vec![vec![(' ', false); cols]; ROWS];
    let put = |grid: &mut Vec<Vec<(char, bool)>>, row: usize, col: usize, art: &[&str], bright: bool| {
        for (r, line) in art.iter().enumerate() {
            for (c, ch) in line.chars().enumerate() {
                if col + c < cols && ch != ' ' {
                    grid[row + r][col + c] = (ch, bright);
                }
            }
        }
    };
    // Sky.
    for row in grid.iter_mut().take(3) {
        for cell in row.iter_mut() {
            match next(40) {
                0 => *cell = ('.', false),
                1 => *cell = ('+', false),
                2 if next(2) == 0 => *cell = ('*', true),
                _ => {}
            }
        }
    }
    let mid = cols / 2;
    put(&mut grid, 0, mid + if compact { 17 } else { 38 }, &[" ,-.", "( ( ", " `-'"], true);
    if compact {
        // What a phone shows: a tree, a run of fence and a second tree, under the moon.
        put(&mut grid, 3, mid - 26, &[" ,@@.", "(@@@@)", "  ||"], false);
        put(&mut grid, 4, mid - 14, &["+--+--+--+--+", "|  |  |  |  |"], false);
        put(&mut grid, 3, mid + 8, &[" ,@@.", "(@@@@)", "  ||"], false);
    }
    // The ground, left to right: something, then a gap.
    let mut col = 2 + next(8) as usize;
    let mut barn = false;
    while col + 16 < cols {
        if compact && col + 24 > mid - 30 && col < mid + 30 {
            col = mid + 30;
            continue;
        }
        let near_middle = col > cols / 2 - 50 && col < cols / 2 - 30;
        if near_middle && !barn {
            barn = true;
            put(&mut grid, 2, col, &["   ____", "  /    \\", " /______\\", " | [] []|"], false);
            col += 12;
        } else {
            match next(2) {
                0 => {
                    put(&mut grid, 3, col, &[" ,@@.", "(@@@@)", "  ||"], false);
                    col += 7;
                }
                _ => {
                    let posts = 3 + next(4) as usize;
                    let rail: String = "+--".repeat(posts) + "+";
                    let legs: String = "|  ".repeat(posts) + "|";
                    put(&mut grid, 4, col, &[&rail, &legs], false);
                    col += posts * 3 + 1;
                }
            }
        }
        col += 7 + next(14) as usize;
    }
    for cell in grid[6].iter_mut() {
        *cell = (['"', '\'', ',', '"', '\'', '.', ' ', '"'][next(8) as usize], false);
    }
    let mut out = String::new();
    for row in &grid {
        for &(ch, bright) in row {
            if bright {
                out.push_str("<b>");
            }
            match ch {
                '<' => out.push_str("&lt;"),
                '&' => out.push_str("&amp;"),
                _ => out.push(ch),
            }
            if bright {
                out.push_str("</b>");
            }
        }
        out.push('\n');
    }
    out
}

/// A still strip of the sheet, for decoration.
fn strip(cols: usize, rows: usize, seed: u32) -> Markup {
    html! { pre.sheet aria-hidden="true" { (PreEscaped(art::sheet(cols, rows, seed))) } }
}

/// The framed picture that sits above a project's blurb.
fn window(ctx: &Ctx, project: &Project, n: usize, eager: bool) -> Markup {
    let meta = &project.meta;
    let media = meta
        .media
        .as_deref()
        .map(|name| format!("media/{name}"))
        .filter(|path| ctx.store.has(path));
    let size = media
        .as_ref()
        .and_then(|path| ctx.store.get(path))
        .and_then(|a| dimensions(a.body()));
    let label = meta.media.clone().unwrap_or_else(|| format!("{}.txt", project.slug));
    // "contain" letterboxes a figure on white, "dark" letterboxes a screen recording
    // on near-black; "natural" lets a wide or tall picture set the window's shape;
    // anything else crops to fill.
    let dark = meta.fit.as_deref() == Some("dark");
    let contain = dark || meta.fit.as_deref() == Some("contain");
    let natural = meta.fit.as_deref() == Some("natural");
    html! {
        div.window {
            div.window__bar {
                span.window__dots aria-hidden="true" { i {} i {} i {} }
                span.window__name { (label) }
            }
            div.window__view.window__view--contain[contain].window__view--dark[dark].window__view--natural[natural] {
                @if let Some(path) = &media {
                    img src=(ctx.store.url(path)) alt=(meta.media_alt)
                        width=[size.map(|s| s.0)] height=[size.map(|s| s.1)]
                        loading=(if eager { "eager" } else { "lazy" }) decoding="async";
                } @else {
                    // No picture yet: show a stretch of the sheet instead.
                    // Wider than any window; the frame crops it.
                    (strip(119, 22, 0x51ab_0000 + n as u32))
                }
            }
        }
    }
}

fn links(ctx: &Ctx, project: &Project, with_page: bool) -> Markup {
    let meta = &project.meta;
    html! {
        @if let Some(repo) = &meta.repo { a.link href=(repo) rel="noopener" { "GitHub " span aria-hidden="true" { "↗" } } }
        @if let Some(demo) = &meta.demo { a.link href=(demo) rel="noopener" { (meta.demo_label.as_deref().unwrap_or("Live demo")) " " span aria-hidden="true" { "↗" } } }
        @if with_page { a.link href=(page_of(ctx, project)) { "Notes " span aria-hidden="true" { "→" } } }
    }
}

fn nav(ctx: &Ctx, home: bool) -> Markup {
    let lab = &ctx.lib.site.lab;
    // On the home page the sections are anchors; elsewhere they lead back to it.
    let root = if home { String::new() } else { ctx.store.link("/") };
    html! {
        nav.nav aria-label="Site" {
            a.nav__mark data-cut href=(if home { "#top" } else { root.as_str() }) {
                @if !home { span.pig.nav__pig data-pig=(lab.pig) aria-hidden="true" { (pig(ctx, &lab.pig)) } }
                b { "PIG" } " Lab"
            }
            div.nav__links data-cut {
                a href={ (root) "#work" } { "Work" }
                a href={ (root) "#people" } { "People" }
                a href=(lab.github) rel="noopener" { "GitHub " span aria-hidden="true" { "↗" } }
            }
        }
    }
}

fn footer(ctx: &Ctx) -> Markup {
    let root = ctx.store.link("/");
    let lab = &ctx.lib.site.lab;
    html! {
        footer.foot {
            // A pasture at night, drawn in type, with pigs walking through it.
            div.foot__strip aria-hidden="true" {
                // Two scenes: a long one for wide screens, and one composed for a phone's width.
                pre.sheet.sheet--wide { (PreEscaped(pasture(260, 0x0f00_7e47, false))) }
                pre.sheet.sheet--small { (PreEscaped(pasture(110, 0x0f00_7e47, true))) }
                // The script sends the pigs across a group at a time; a clicked one hops or says oink (crates/fx, web.rs).
                @for (kind, facings) in TROTTERS {
                    pre.trot.{"trot--" (kind)} {
                        span.trot__body {
                            @for (side, (top, legs)) in [("r", facings.0), ("l", facings.1)] {
                                span.{"trot__" (side)} {
                                    (top)
                                    span.trot__legs { span { (legs.0) } span { (legs.1) } }
                                }
                            }
                        }
                    }
                }
            }
            div.foot__in {
                p.foot__mark { "PIG Lab" }
                div.foot__row {
                    p.foot__who { (lab.long_name) " " span.foot__place { (lab.place) } }
                    nav.foot__nav aria-label="Footer" {
                        a.link href={ (root) "#work" } { "Work" }
                        a.link href={ (root) "#people" } { "People" }
                        a.link href=(lab.github) rel="noopener" { "GitHub " span aria-hidden="true" { "↗" } }
                        @if let Some(email) = &lab.email { a.link href={ "mailto:" (email) } { (email) } }
                    }
                }
            }
        }
    }
}

pub fn home(ctx: &Ctx) -> String {
    let site = &ctx.lib.site;
    let lab = &site.lab;
    let featured: Vec<&Project> = ctx.lib.projects.iter().filter(|p| p.meta.featured).collect();
    let (models, software): (Vec<&Project>, Vec<&Project>) = featured.iter().copied().partition(|p| p.meta.model);
    let rest: Vec<&Project> = ctx.lib.projects.iter().filter(|p| !p.meta.featured).collect();
    let thread = |key: &str| {
        site.threads
            .iter()
            .find(|t| t.key == key)
            .map(|t| t.name.as_str())
            .unwrap_or("")
    };
    let lead = site.people.iter().find(|p| p.lead);
    let members: Vec<_> = site.people.iter().filter(|p| !p.lead).collect();

    let body = html! {
        a.skip href="#work" { "Skip to the work" }

        header.hero #top {
            canvas.hero__sheet data-sheet aria-hidden="true" {}
            (nav(ctx, true))
            button.pig.hero__pig data-pig=(lab.pig) data-hero type="button" aria-label="The lab's pig, wearing an EEG cap. Poke it." {
                (pig(ctx, &lab.pig))
            }
            // The second line shows in pig mode, the hidden extra: type "oink",
            // or poke the pig five times in a row.
            p.hero__note data-cut="tight" aria-hidden="true" {
                span.hero__note-poke { "poke the pig" }
                span.hero__note-mode { "pig mode" }
            }
            div.hero__text {
                h1.hero__title data-cut="soft" { "Physiological " br; "Intelligence " br; "Group" }
            }
            a.hero__scroll data-cut href="#about" { "Scroll " span aria-hidden="true" { "↓" } }
        }

        main {
            section.about #about {
                div.wrap {
                    p.eyebrow { b { "01" } " The lab" }
                    div.about__grid {
                        h2.about__lead { (lab.tagline) }
                        div.about__body { @for p in &lab.about { p { (p) } } }
                    }
                    ol.threads {
                        @for t in site.threads.iter().filter(|t| t.listed) {
                            li.thread {
                                h3.thread__name { (t.name) }
                                p.thread__text { (t.text) }
                            }
                        }
                    }
                }
            }

            section.work.wrap #work {
                header.head {
                    p.eyebrow { b { "02" } " Work" }
                    h2.head__title { "What we’ve built" }
                }
                // Two shelves: the models first, then the software. Each counts from 01.
                @for (name, shelf) in [("Models", &models), ("Software", &software)] {
                    @if !shelf.is_empty() {
                        div.shelf {
                            h3.shelf__name #(name.to_lowercase()) {
                                b { (name) }
                                small { (shelf.len()) (if shelf.len() == 1 { " project" } else { " projects" }) }
                            }
                            ol.cards {
                                @for (i, p) in shelf.iter().enumerate() {
                                    // A card opens the project's notes; the code and the demo are links beneath it.
                                    @let href = page_of(ctx, p);
                                    li.card {
                                        // The picture opens the notes too; the title's link is the one in the tab order.
                                        a.card__shot href=(href) tabindex="-1" { (window(ctx, p, i, false)) }
                                        div.card__text {
                                            p.card__meta { b { (format!("{:02}", i + 1)) } " " (thread(&p.meta.thread)) " · " (p.meta.kicker) }
                                            h4.card__title {
                                                a.card__go href=(href) { (p.meta.title) }
                                            }
                                            p.card__sum { (p.meta.summary) }
                                            p.card__foot { span.card__links { (links(ctx, p, true)) } }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                @if !rest.is_empty() {
                    div.index {
                        h3.eyebrow { b { "+" } " Also in the pen" }
                        ul.index__list {
                            @for p in &rest {
                                li {
                                    a.index__row href=(page_of(ctx, p)) {
                                        b.index__name { (p.meta.title) }
                                        span.index__kick { (p.meta.kicker) }
                                        span.index__sum { (p.meta.summary) }
                                        span.index__go aria-hidden="true" { "→" }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            section.people #people {
              div.wrap {
                header.head {
                    p.eyebrow { b { "03" } " People" }
                    h2.head__title { "Who we are" }
                }
                div.tree {
                    @if let Some(p) = lead {
                        figure.person.person--lead {
                            span.pig data-pig=(p.pig) aria-hidden="true" { (pig(ctx, &p.pig)) }
                            figcaption {
                                @if let Some(link) = &p.link { a.person__name href=(link) { (p.name) } } @else { b.person__name { (p.name) } }
                                span.person__role { (p.role) }
                            }
                        }
                    }
                    ul.tree__row {
                        @for p in &members {
                            li {
                                figure.person {
                                    span.pig data-pig=(p.pig) aria-hidden="true" { (pig(ctx, &p.pig)) }
                                    figcaption {
                                        @if let Some(link) = &p.link { a.person__name href=(link) { (p.name) } } @else { b.person__name { (p.name) } }
                                        span.person__role { (p.role) }
                                    }
                                }
                            }
                        }
                    }
                }
              }
            }
        }

        (footer(ctx))
    };

    document(
        ctx,
        Page {
            title: &format!("{} · {}", lab.name, lab.long_name),
            description: &format!("{} {}, {}.", lab.tagline, lab.long_name, lab.place),
            path: "/",
            class: "home",
        },
        body,
    )
}

pub fn project(ctx: &Ctx, project: &Project) -> String {
    let site = &ctx.lib.site;
    let meta = &project.meta;
    let thread = site
        .threads
        .iter()
        .find(|t| t.key == meta.thread)
        .map(|t| t.name.as_str())
        .unwrap_or("Work");
    let all = &ctx.lib.projects;
    let at = all.iter().position(|p| p.slug == project.slug).unwrap_or(0);
    let prev = at.checked_sub(1).and_then(|i| all.get(i));
    let next = all.get(at + 1);

    let body = html! {
        a.skip href="#post" { "Skip to the article" }
        header.top { (nav(ctx, false)) }
        main.post.wrap #post {
            article {
                p.eyebrow { b { (thread) } " " (meta.kicker) }
                h1.post__title { (meta.title) }
                p.post__sum { (meta.summary) }
                p.post__meta { span.card__links { (links(ctx, project, false)) } }
                div.post__window {
                    (window(ctx, project, at, true))
                    @if let Some(caption) = meta.media_caption.as_deref().filter(|c| !c.trim().is_empty()) {
                        p.post__cap { (caption) }
                    }
                }
                div.prose { (PreEscaped(rebase(ctx.store, &project.html))) }
            }
            nav.post__nav aria-label="More work" {
                @if let Some(p) = prev { a.post__step href=(page_of(ctx, p)) { span { "← Previous" } b { (p.meta.title) } } } @else { span {} }
                a.post__all href=(ctx.store.link("/#work")) { "All work" }
                @if let Some(p) = next { a.post__step.post__step--next href=(page_of(ctx, p)) { span { "Next →" } b { (p.meta.title) } } } @else { span {} }
            }
        }
        (footer(ctx))
    };

    document(
        ctx,
        Page {
            title: &format!("{} · {}", meta.title, site.lab.name),
            description: &meta.summary,
            path: &format!("{}/", project.page()),
            class: "inner",
        },
        body,
    )
}

pub fn not_found(ctx: &Ctx) -> String {
    let body = html! {
        header.top { (nav(ctx, false)) }
        main.lost.wrap {
            span.pig.lost__pig data-pig=(ctx.lib.site.lab.pig) aria-hidden="true" { (pig(ctx, &ctx.lib.site.lab.pig)) }
            p.eyebrow { b { "404" } " Flat line" }
            h1.post__title { "Nothing is recorded here." }
            p.post__sum { "The page you asked for does not exist, or has moved." }
            p { a.link href=(ctx.store.link("/")) { "← Back to the lab" } }
        }
        (footer(ctx))
    };
    document(
        ctx,
        Page {
            title: "Not found · PIG Lab",
            description: "This page does not exist.",
            path: "/",
            class: "inner",
        },
        body,
    )
}

#[cfg(test)]
mod tests {
    use super::{dimensions, rebase};
    use crate::assets::Store;

    #[test]
    fn markdown_links_move_under_the_base() {
        let store = Store::load(None, "/lab");
        let html = r##"<a href="/work/oink">a</a> <a href="/work/oink/#x">b</a> <img src="/a/x/pic.png"> <a href="https://e.org/x">c</a> <a href="//e.org">d</a> <a href="#y">e</a>"##;
        assert_eq!(
            rebase(&store, html),
            r##"<a href="/lab/work/oink/">a</a> <a href="/lab/work/oink/#x">b</a> <img src="/lab/a/x/pic.png"> <a href="https://e.org/x">c</a> <a href="//e.org">d</a> <a href="#y">e</a>"##
        );
        // A picture in the notes gets its cache-forever address.
        assert_eq!(
            rebase(&store, r#"<img src="/media/none.webp">"#),
            r#"<img src="/lab/a/missing/media/none.webp">"#
        );
        // One that exists reserves its space too.
        let real = rebase(&store, r#"<img src="/media/pigment.webp" alt="x">"#);
        assert!(real.contains(r#"pigment.webp" width=""#) && real.contains(r#"" height=""#) && real.ends_with(r#"" alt="x">"#), "{real}");
        assert_eq!(
            rebase(&Store::load(None, ""), r#"<a href="/">home</a>"#),
            r#"<a href="/">home</a>"#
        );
    }

    #[test]
    fn reads_png_and_webp_sizes() {
        let png = crate::art::sprite(&pig::POSTER);
        assert_eq!(dimensions(&png), Some((82, 86)));

        let mut vp8x = Vec::new();
        vp8x.extend_from_slice(b"RIFF\0\0\0\0WEBPVP8X\x0a\0\0\0\0\0\0\0");
        vp8x.extend_from_slice(&[0x83, 0x03, 0x00]); // 900 - 1
        vp8x.extend_from_slice(&[0x32, 0x02, 0x00]); // 563 - 1
        vp8x.push(0);
        assert_eq!(dimensions(&vp8x), Some((900, 563)));

        assert_eq!(dimensions(b"not an image"), None);
    }
}
