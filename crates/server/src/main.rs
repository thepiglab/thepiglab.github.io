//! The PIG Lab site generator.
//!
//! `pig-lab-site build [dir]` writes the whole site as plain files: every page,
//! the assets they use, and a 404 page. Any static host can serve the result.
//!
//! `pig-lab-site serve` is a local preview of the same pages. In a debug build
//! it re-reads `content/` and `static/` on every request, so edits show up on
//! reload.

mod art;
mod assets;
mod chart;
mod content;
mod view;

use assets::{Asset, Cache, Store};
use axum::body::Body;
use axum::extract::{Path as UrlPath, State};
use axum::http::header::{self, HeaderMap, HeaderValue};
use axum::http::{Response, StatusCode, Uri};
use axum::routing::get;
use axum::Router;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::Arc;

const HTML: &str = "text/html; charset=utf-8";

/// Left in the output folder so the next build knows it may empty it.
const MARKER: &str = ".pig-lab-site";

/// Where the site is published: `https://example.org` plus an optional path.
#[derive(Clone, Default, Debug, PartialEq)]
struct Address {
    /// Scheme and host, or empty when not known.
    origin: String,
    /// Path the site lives under, such as `/lab`, or empty at the root.
    base: String,
}

impl Address {
    fn parse(url: &str) -> Result<Address, String> {
        let url = url.trim().trim_end_matches('/');
        let rest = url
            .strip_prefix("https://")
            .or_else(|| url.strip_prefix("http://"))
            .ok_or_else(|| format!("the site address \"{url}\" must start with http:// or https://"))?;
        let (host, base) = match rest.find('/') {
            Some(at) => rest.split_at(at),
            None => (rest, ""),
        };
        if host.is_empty() || base.contains(['?', '#', ' ']) {
            return Err(format!(
                "the site address \"{url}\" is not a plain address like https://example.org/lab"
            ));
        }
        Ok(Address {
            origin: url[..url.len() - base.len()].to_string(),
            base: base.to_string(),
        })
    }
}

struct Site {
    store: Store,
    /// Route to page. Routes have no trailing slash; the home page is `/`.
    pages: BTreeMap<String, Asset>,
    missing: Asset,
    address: Address,
}

impl Site {
    /// Render everything. `address` of `None` means: take it from `SITE_URL`,
    /// then from `url` in site.toml, and otherwise assume the root of a domain.
    /// `effort` is the compression level for the preview server's copies.
    fn build(address: Option<Address>, effort: Option<u32>) -> Result<Site, String> {
        let lib = content::Library::load()?;
        let address = match address {
            Some(address) => address,
            None => {
                let named = std::env::var("SITE_URL")
                    .ok()
                    .filter(|v| !v.trim().is_empty())
                    .or_else(|| lib.site.lab.url.clone());
                match named {
                    Some(url) => Address::parse(&url)?,
                    None => Address::default(),
                }
            }
        };

        let mut store = Store::load(effort, &address.base);
        for palette in pig::PALETTES {
            store.add(&format!("pig/{}.png", palette.name), art::sprite(&palette));
        }
        let own = pig::palette(&lib.site.lab.pig);
        if own.name != lib.site.lab.pig {
            return Err(format!(
                "site.toml: unknown pig palette \"{}\" for the lab",
                lib.site.lab.pig
            ));
        }
        store.add("icon.png", art::poster(&own, 192, 192, 2, None));
        store.add("card.png", art::poster(&own, 1200, 630, 6, Some(0xd8a798)));
        for person in &lib.site.people {
            if pig::palette(&person.pig).name != person.pig {
                return Err(format!(
                    "site.toml: {} has an unknown pig palette \"{}\"",
                    person.name, person.pig
                ));
            }
        }
        for project in &lib.projects {
            if let Some(media) = &project.meta.media {
                if !store.has(&format!("media/{media}")) {
                    return Err(format!("{}: static/media/{media} does not exist", project.slug));
                }
            }
            // Pictures placed in the notes are checked the same way.
            for part in project.html.split("src=\"/media/").skip(1) {
                let file = part.split('"').next().unwrap_or("");
                if !store.has(&format!("media/{file}")) {
                    return Err(format!("{}: static/media/{file} does not exist", project.slug));
                }
            }
        }

        let ctx = view::Ctx {
            store: &store,
            lib: &lib,
            origin: &address.origin,
        };
        let page = |html: String| Asset::new(html.into_bytes(), HTML, effort);
        let mut pages = BTreeMap::new();
        pages.insert("/".to_string(), page(view::home(&ctx)));
        for project in &lib.projects {
            pages.insert(project.page(), page(view::project(&ctx, project)));
        }
        // Ready-made pages link from the root, so their links are moved under the base.
        for (route, body) in &lib.pages {
            let html = String::from_utf8_lossy(body).replace("href=\"/", &format!("href=\"{}/", address.base));
            pages.insert(route.clone(), Asset::new(html.into_bytes(), HTML, effort));
        }
        let missing = page(view::not_found(&ctx));
        Ok(Site {
            store,
            pages,
            missing,
            address,
        })
    }

    /// The preview server's site: at the root of localhost, lightly compressed
    /// in debug builds because those rebuild on every request.
    fn preview() -> Result<Site, String> {
        let effort = if cfg!(debug_assertions) { 1 } else { 11 };
        Site::build(Some(Address::default()), Some(effort))
    }

    fn page(&self, asset: &Asset, request: &HeaderMap, status: StatusCode) -> Response<Body> {
        let mut response = asset.respond(request, Cache::Revalidate, status);
        let headers = response.headers_mut();
        headers.insert(
            header::REFERRER_POLICY,
            HeaderValue::from_static("strict-origin-when-cross-origin"),
        );
        headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("SAMEORIGIN"));
        response
    }
}

// ---------- Static build ----------

struct Written {
    files: usize,
    bytes: u64,
}

/// Make `out` an empty folder we are allowed to fill. A folder that already
/// has things in it is only emptied if an earlier build left its marker there.
fn prepare(out: &Path) -> Result<(), String> {
    let fail = |what: &str, e: std::io::Error| format!("{what} {}: {e}", out.display());
    if out.exists() {
        if !out.is_dir() {
            return Err(format!("{} is not a folder", out.display()));
        }
        let entries: Vec<_> = fs::read_dir(out)
            .map_err(|e| fail("could not read", e))?
            .filter_map(Result::ok)
            .collect();
        if !entries.is_empty() && !out.join(MARKER).is_file() {
            return Err(format!(
                "{} already has files in it that this tool did not put there. Choose another folder, or empty it yourself.",
                out.display()
            ));
        }
        for entry in entries {
            // A checkout's own bookkeeping stays, so the folder can be a git worktree.
            if entry.file_name().to_string_lossy().starts_with(".git") {
                continue;
            }
            let path = entry.path();
            let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
            let gone = if is_dir {
                fs::remove_dir_all(&path)
            } else {
                fs::remove_file(&path)
            };
            gone.map_err(|e| format!("could not remove {}: {e}", path.display()))?;
        }
    }
    fs::create_dir_all(out).map_err(|e| fail("could not create", e))
}

fn put(out: &Path, rel: &str, body: &[u8], written: &mut Written) -> Result<(), String> {
    if rel
        .split('/')
        .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return Err(format!("refusing to write outside the output folder: {rel}"));
    }
    let path = out.join(rel);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("could not create {}: {e}", dir.display()))?;
    }
    fs::write(&path, body).map_err(|e| format!("could not write {}: {e}", path.display()))?;
    written.files += 1;
    written.bytes += body.len() as u64;
    Ok(())
}

/// Write the site into `out` as plain files.
fn export(site: &Site, out: &Path) -> Result<Written, String> {
    prepare(out)?;
    let mut written = Written { files: 0, bytes: 0 };
    let w = &mut written;
    let base = &site.address.base;

    put(
        out,
        MARKER,
        b"Written by pig-lab-site. This folder is emptied and refilled on every build.\n",
        w,
    )?;
    // Tells GitHub Pages to publish the files as they are.
    put(out, ".nojekyll", b"", w)?;

    for (route, page) in &site.pages {
        let rel = match route.trim_matches('/') {
            "" => "index.html".to_string(),
            inner => format!("{inner}/index.html"),
        };
        put(out, &rel, page.body(), w)?;
    }
    put(out, "404.html", site.missing.body(), w)?;

    // Only the files some page points at are published.
    let pages: Vec<&str> = site
        .pages
        .values()
        .chain([&site.missing])
        .filter_map(|page| std::str::from_utf8(page.body()).ok())
        .collect();
    for (path, asset) in site.store.iter() {
        let url = site.store.url(path);
        if pages.iter().any(|html| html.contains(&url)) {
            put(out, &format!("a/{}/{path}", asset.hash()), asset.body(), w)?;
        }
    }

    // Browsers ask for this address on their own; the page's icon is a PNG and so is this.
    if let Some(icon) = site.store.get("icon.png") {
        put(out, "favicon.ico", icon.body(), w)?;
    }

    let mut robots = String::from("User-agent: *\nAllow: /\n");
    if !site.address.origin.is_empty() {
        let root = format!("{}{base}", site.address.origin);
        let mut map = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
        for (route, page) in &site.pages {
            // A page that asks not to be indexed (one shown inside another) stays out.
            if String::from_utf8_lossy(page.body()).contains("<meta name=\"robots\" content=\"noindex\">") {
                continue;
            }
            let path = if route == "/" {
                "/".to_string()
            } else {
                format!("{route}/")
            };
            map.push_str(&format!("  <url><loc>{root}{path}</loc></url>\n"));
        }
        map.push_str("</urlset>\n");
        put(out, "sitemap.xml", map.as_bytes(), w)?;
        robots.push_str(&format!("Sitemap: {root}/sitemap.xml\n"));
    }
    put(out, "robots.txt", robots.as_bytes(), w)?;

    // Read by Netlify and Cloudflare Pages, ignored elsewhere: hashed files
    // never change, so browsers may keep them for good.
    let headers = format!(
        "{base}/a/*\n  Cache-Control: public, max-age=31536000, immutable\n\n\
         /*\n  X-Content-Type-Options: nosniff\n  X-Frame-Options: SAMEORIGIN\n  Referrer-Policy: strict-origin-when-cross-origin\n"
    );
    put(out, "_headers", headers.as_bytes(), w)?;

    Ok(written)
}

fn build(out: &str) -> Result<(), String> {
    let site = Site::build(None, None)?;
    if !site.store.has("wasm/fx_bg.wasm") {
        eprintln!("note: static/wasm is empty, so the pig will hold still. Run `make wasm` first.");
    }
    let written = export(&site, Path::new(out))?;
    let place = match (&site.address.origin, &site.address.base) {
        (origin, base) if !origin.is_empty() => format!("{origin}{base}/"),
        (_, base) if !base.is_empty() => format!("{base}/ on any domain"),
        _ => "the root of any domain".to_string(),
    };
    println!(
        "PIG Lab: {} pages, {} files, {:.1} MB in {out}/, built for {place}",
        site.pages.len() + 1,
        written.files,
        written.bytes as f64 / 1_048_576.0
    );
    Ok(())
}

// ---------- Preview server ----------

#[derive(Clone)]
struct Live(Arc<Site>);

impl Live {
    fn site(&self) -> Arc<Site> {
        if cfg!(debug_assertions) {
            match Site::preview() {
                Ok(site) => return Arc::new(site),
                Err(problem) => eprintln!("rebuild failed, serving the last good site:\n{problem}"),
            }
        }
        self.0.clone()
    }
}

async fn page(State(live): State<Live>, uri: Uri, request: HeaderMap) -> Response<Body> {
    let site = live.site();
    let path = match uri.path().trim_end_matches('/') {
        "" => "/",
        other => other,
    };
    match site.pages.get(path) {
        Some(asset) => site.page(asset, &request, StatusCode::OK),
        None => site.page(&site.missing, &request, StatusCode::NOT_FOUND),
    }
}

async fn asset(
    State(live): State<Live>,
    UrlPath((hash, path)): UrlPath<(String, String)>,
    request: HeaderMap,
) -> Response<Body> {
    let site = live.site();
    match site.store.get(&path) {
        // Only the address that carries the current hash may be cached for good.
        Some(asset) if asset.hash() == hash => asset.respond(&request, Cache::Forever, StatusCode::OK),
        Some(asset) => asset.respond(&request, Cache::Revalidate, StatusCode::OK),
        None => site.page(&site.missing, &request, StatusCode::NOT_FOUND),
    }
}

async fn icon(State(live): State<Live>, request: HeaderMap) -> Response<Body> {
    let site = live.site();
    match site.store.get("icon.png") {
        Some(asset) => asset.respond(&request, Cache::Revalidate, StatusCode::OK),
        None => site.page(&site.missing, &request, StatusCode::NOT_FOUND),
    }
}

async fn shutdown() {
    let interrupt = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            signal.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        _ = interrupt => {}
        _ = terminate => {}
    }
}

#[tokio::main]
async fn serve() -> Result<(), String> {
    let site = Site::preview()?;
    if !site.store.has("wasm/fx_bg.wasm") {
        eprintln!("note: static/wasm is empty, so the pig will hold still. Run `make wasm`.");
    }
    let pages = site.pages.len() + 1;

    let app = Router::new()
        .route("/a/{hash}/{*path}", get(asset))
        .route("/favicon.ico", get(icon))
        .route("/robots.txt", get(|| async { "User-agent: *\nAllow: /\n" }))
        .route("/healthz", get(|| async { "ok" }))
        .fallback(get(page))
        .with_state(Live(Arc::new(site)));

    let host = std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let port = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse::<u16>().ok())
        .unwrap_or(3000);
    let listener = tokio::net::TcpListener::bind((host.as_str(), port))
        .await
        .map_err(|problem| format!("could not listen on {host}:{port}: {problem}"))?;
    println!("PIG Lab preview: {pages} pages at http://{host}:{port}");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown())
        .await
        .map_err(|problem| format!("the preview server stopped: {problem}"))
}

const USAGE: &str = "\
pig-lab-site build [dir]   write the static site into dir (default: dist)
pig-lab-site serve         preview at http://127.0.0.1:3000 (HOST and PORT change that)

A build takes the site's address from SITE_URL, else from `url` in
content/site.toml, else it assumes the root of a domain.";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let done = match args.first().map(String::as_str) {
        Some("build") => build(args.get(1).map(String::as_str).unwrap_or("dist")),
        Some("serve") | None => serve(),
        Some("help" | "--help" | "-h") => {
            println!("{USAGE}");
            Ok(())
        }
        Some(other) => Err(format!("unknown command \"{other}\"\n\n{USAGE}")),
    };
    if let Err(problem) = done {
        eprintln!("{problem}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_split_into_origin_and_base() {
        let root = Address::parse("https://example.org/").unwrap();
        assert_eq!((root.origin.as_str(), root.base.as_str()), ("https://example.org", ""));
        let under = Address::parse("https://example.github.io/lab/").unwrap();
        assert_eq!(
            (under.origin.as_str(), under.base.as_str()),
            ("https://example.github.io", "/lab")
        );
        assert!(Address::parse("example.org").is_err());
        assert!(Address::parse("https://").is_err());
    }

    /// Every address a page points at through `href`, `src` or a meta `content`.
    fn addresses(html: &str) -> Vec<&str> {
        let mut found = Vec::new();
        for attr in ["href=\"", "src=\"", "content=\""] {
            let mut rest = html;
            while let Some(at) = rest.find(attr) {
                rest = &rest[at + attr.len()..];
                let end = rest.find('"').unwrap_or(rest.len());
                found.push(&rest[..end]);
                rest = &rest[end..];
            }
        }
        found
    }

    #[test]
    fn a_static_build_is_complete_and_stays_under_its_base() {
        let out = std::env::temp_dir().join(format!("pig-lab-site-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&out);
        let address = Address::parse("https://example.org/lab").unwrap();
        let site = Site::build(Some(address), None).unwrap();
        export(&site, &out).unwrap();

        let read = |rel: &str| fs::read_to_string(out.join(rel)).unwrap_or_else(|_| panic!("{rel} was not written"));
        let home = read("index.html");
        assert!(read("robots.txt").contains("https://example.org/lab/sitemap.xml"));
        assert!(read("sitemap.xml").contains("<loc>https://example.org/lab/</loc>"));
        assert!(!read("sitemap.xml").contains("/work/bucket/map/"), "a noindex page is in the sitemap");
        assert!(out.join("favicon.ico").is_file() && out.join(".nojekyll").is_file());

        let mut pages = vec![
            ("index.html".to_string(), home.clone()),
            ("404.html".to_string(), read("404.html")),
        ];
        for route in site.pages.keys().filter(|route| *route != "/") {
            let rel = format!("{}/index.html", route.trim_matches('/'));
            pages.push((rel.clone(), read(&rel)));
        }
        // Home, 404 and one page per project that is not hidden, at the least.
        let projects = crate::content::Library::load().unwrap().projects;
        assert!(!projects.is_empty());
        assert!(pages.len() >= 2 + projects.len());
        for p in &projects {
            assert!(pages.iter().any(|(rel, _)| rel == &format!("work/{}/index.html", p.slug)), "{} has no page", p.slug);
        }

        for (name, html) in &pages {
            for address in addresses(html) {
                let local = match address.strip_prefix("https://example.org") {
                    Some(local) => local,
                    None if address.starts_with('/') => address,
                    None => continue,
                };
                assert!(local.starts_with("/lab/"), "{name}: {address} ignores the base path");
                let rel = local.trim_start_matches("/lab/").split('#').next().unwrap();
                if rel.starts_with("a/") {
                    assert!(out.join(rel).is_file(), "{name}: {address} was not written");
                } else {
                    assert!(
                        rel.is_empty() || rel.ends_with('/'),
                        "{name}: {address} would be redirected"
                    );
                    assert!(
                        out.join(rel).join("index.html").is_file(),
                        "{name}: {address} leads nowhere"
                    );
                }
            }
        }

        // The inline stylesheet's fonts are published too.
        let font = site.store.url("fonts/Allo.woff2");
        assert!(home.contains(&font) && out.join(font.trim_start_matches("/lab/")).is_file());

        // A second build may empty its own folder, but not someone else's.
        export(&site, &out).unwrap();
        fs::remove_file(out.join(MARKER)).unwrap();
        assert!(export(&site, &out).is_err());
        fs::remove_dir_all(&out).unwrap();
    }
}
