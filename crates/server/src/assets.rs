//! Every file the site is made of, held in memory.
//!
//! Files under `static/` are read from disk in debug builds and baked into the
//! binary in release builds. Each gets a content hash in its address, so it
//! can be cached forever. The preview server also keeps brotli and gzip copies,
//! so a request is a hash lookup and a memcpy; a static build skips those and
//! leaves compression to the host.

use axum::body::{Body, Bytes};
use axum::http::header::{self, HeaderMap, HeaderValue};
use axum::http::{Response, StatusCode};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::Write;

#[derive(rust_embed::Embed)]
#[folder = "$CARGO_MANIFEST_DIR/../../static"]
#[exclude = "*.md"]
#[exclude = ".DS_Store"]
struct Static;

/// How long a browser may reuse a response without asking.
#[derive(Clone, Copy)]
pub enum Cache {
    /// Hashed URL: the content can never change.
    Forever,
    /// Pages: always revalidate (the ETag makes that a 304).
    Revalidate,
}

pub struct Asset {
    body: Bytes,
    br: Option<Bytes>,
    gz: Option<Bytes>,
    mime: &'static str,
    etag: HeaderValue,
    hash: String,
}

fn mime(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "wasm" => "application/wasm",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "txt" => "text/plain; charset=utf-8",
        "woff2" => "font/woff2",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "ico" => "image/x-icon",
        _ => "application/octet-stream",
    }
}

/// Formats that are already compressed gain nothing from a second pass.
fn compressible(mime: &str) -> bool {
    mime.starts_with("text/") || matches!(mime, "application/wasm" | "application/json" | "image/svg+xml")
}

impl Asset {
    /// `effort` is the compression level, 0 to 11, or `None` to keep no
    /// compressed copies.
    pub fn new(body: Vec<u8>, mime: &'static str, effort: Option<u32>) -> Asset {
        let digest = Sha256::digest(&body);
        let hash: String = digest.iter().take(5).map(|b| format!("{b:02x}")).collect();
        let (br, gz) = if let (Some(effort), true) = (effort, compressible(mime) && body.len() > 256) {
            let mut br = Vec::new();
            {
                let mut w = brotli::CompressorWriter::new(&mut br, 4096, effort, 22);
                let _ = w.write_all(&body);
            }
            let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::new(effort.min(9)));
            let _ = gz.write_all(&body);
            let gz = gz.finish().unwrap_or_default();
            let smaller =
                |packed: Vec<u8>| (!packed.is_empty() && packed.len() < body.len()).then(|| Bytes::from(packed));
            (smaller(br), smaller(gz))
        } else {
            (None, None)
        };
        let etag = HeaderValue::from_str(&format!("\"{hash}\"")).expect("hex is a valid header");
        Asset {
            body: Bytes::from(body),
            br,
            gz,
            mime,
            etag,
            hash,
        }
    }

    pub fn hash(&self) -> &str {
        &self.hash
    }

    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// Answer a request for this asset, honouring `Accept-Encoding` and `If-None-Match`.
    pub fn respond(&self, request: &HeaderMap, cache: Cache, status: StatusCode) -> Response<Body> {
        let policy = match cache {
            Cache::Forever => "public, max-age=31536000, immutable",
            Cache::Revalidate => "public, max-age=0, must-revalidate",
        };
        let mut response = Response::builder()
            .header(header::ETAG, &self.etag)
            .header(header::CACHE_CONTROL, policy)
            .header(header::VARY, "Accept-Encoding")
            .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff");

        let fresh = request
            .get(header::IF_NONE_MATCH)
            .is_some_and(|v| v.as_bytes() == self.etag.as_bytes());
        if fresh && status == StatusCode::OK {
            return response
                .status(StatusCode::NOT_MODIFIED)
                .body(Body::empty())
                .expect("valid response");
        }

        let accepts = request
            .get(header::ACCEPT_ENCODING)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        let offers = |name: &str| {
            accepts
                .split(',')
                .any(|part| part.trim().split(';').next() == Some(name))
        };
        let body = if let (true, Some(br)) = (offers("br"), &self.br) {
            response = response.header(header::CONTENT_ENCODING, "br");
            br
        } else if let (true, Some(gz)) = (offers("gzip"), &self.gz) {
            response = response.header(header::CONTENT_ENCODING, "gzip");
            gz
        } else {
            &self.body
        };
        response
            .status(status)
            .header(header::CONTENT_TYPE, self.mime)
            // Bytes are reference-counted: this shares the buffer rather than copying it.
            .body(Body::from(body.clone()))
            .expect("valid response")
    }
}

#[derive(Default)]
pub struct Store {
    files: HashMap<String, Asset>,
    effort: Option<u32>,
    /// Path the site lives under, such as `/lab`, or empty at a domain's root.
    base: String,
}

impl Store {
    /// Load every static file. See [`Asset::new`] for `effort`; `base` is the
    /// path prefix every address on the site starts with.
    pub fn load(effort: Option<u32>, base: &str) -> Store {
        let mut store = Store {
            files: HashMap::new(),
            effort,
            base: base.trim_end_matches('/').to_string(),
        };
        for path in Static::iter() {
            if let Some(file) = Static::get(&path) {
                store.files.insert(
                    path.to_string(),
                    Asset::new(file.data.into_owned(), mime(&path), effort),
                );
            }
        }
        store
    }

    /// Add a generated file, such as a PNG painted at startup.
    pub fn add(&mut self, path: &str, body: Vec<u8>) {
        self.files
            .insert(path.to_string(), Asset::new(body, mime(path), self.effort));
    }

    pub fn get(&self, path: &str) -> Option<&Asset> {
        self.files.get(path)
    }

    pub fn has(&self, path: &str) -> bool {
        self.files.contains_key(path)
    }

    /// Every file, as (path under `static/`, asset).
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Asset)> {
        self.files.iter().map(|(path, asset)| (path.as_str(), asset))
    }

    /// The cache-forever URL for a file. A missing file gets a URL that will 404,
    /// which shows up in the page instead of failing the whole build.
    pub fn url(&self, path: &str) -> String {
        match self.files.get(path) {
            Some(asset) => format!("{}/a/{}/{path}", self.base, asset.hash),
            None => format!("{}/a/missing/{path}", self.base),
        }
    }

    /// The address of a page or anchor on this site: `link("/#work")`.
    pub fn link(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }

    /// The file's text, for inlining into a page.
    pub fn text(&self, path: &str) -> &str {
        self.files
            .get(path)
            .and_then(|a| std::str::from_utf8(&a.body).ok())
            .unwrap_or("")
    }
}
