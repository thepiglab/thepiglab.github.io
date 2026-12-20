# PIG Lab site

The website of the Physiological Intelligence Group. It is a static site: a
Rust generator renders every page to plain files, and the pig and the EEG sheet
behind it are Rust compiled to WebAssembly. There is no server to run.

## Build it

```sh
make build      # writes the site into dist/
make dev        # preview at http://127.0.0.1:3000
make test
```

Upload `dist/` to any static host: GitHub Pages, Cloudflare Pages, Netlify, an
S3 bucket, a folder behind nginx. It holds the pages, a `404.html`, and only
the fonts, pictures and WebAssembly the pages use, under addresses that carry a
hash of their contents (`a/<hash>/…`), so they can be cached for good.

`make build OUT=docs` writes somewhere else. The output folder is emptied on
each build; the generator refuses to touch a folder with files in it that it
did not put there.

### The site's address

Set where the site will be published, either as `url` under `[lab]` in
`content/site.toml` or for one build:

```sh
make build SITE_URL=https://thepiglab.github.io/site
```

With no address the site is built for the root of a domain, which is right for
a custom domain or a `name.github.io` repository. An address is required when
the site lives under a path (a GitHub project page), because every link has to
start with that path. It also fills in the sitemap and link previews.

### What you need

The Rust toolchain from rustup with the `wasm32-unknown-unknown` target, and
`wasm-bindgen-cli` at the version pinned in `crates/fx/Cargo.toml`:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.108
```

`wasm-opt` (from binaryen) is used when present and skipped when not.

### Preview

`make dev` serves the same pages from memory and re-reads `content/` and
`static/` on every request, so edits to text, styles and pictures show on
reload. Changes to Rust need a restart. `HOST` and `PORT` move it. To look at
the built files exactly as a host would serve them:

```sh
cd dist && python3 -m http.server 4949
```

## Change what the site says

| To change | Edit |
| --- | --- |
| Lab name, tagline, intro, GitHub link, address | `[lab]` in `content/site.toml` |
| People | `[[people]]` in `content/site.toml` |
| A project | its file in `content/work/` |
| Colours and layout | `static/css/site.css` |

### People

```toml
[[people]]
name = "Big Serb"
role = "Principal investigator"
pig = "ochre"      # poster, classic, ochre, coral, lilac or sage
lead = true        # the one at the top of the tree
link = "https://…" # optional
```

Everyone without `lead = true` goes in the row underneath, in file order.

### Projects

Each project is a Markdown file named `NN-slug.md`. The number sets the order
and the slug becomes the address, `/work/slug/`. Delete the file to remove the
project.

```markdown
+++
title = "oink"
kicker = "Native EEG viewer"
thread = "brain"                # brain, body, image, tool or machine
summary = "The paragraph shown on the home page."
repo = "https://github.com/…"   # optional; linked under the card
demo = "https://…"              # optional
media = "oink.webp"             # optional; a file in static/media/
media_alt = "What the picture shows"
fit = "contain"                 # optional: contain, natural, or leave out to crop
featured = true                 # false lists it under "Also in the pen"
+++

The notes page, in Markdown. Link to other pages from the root: [oink](/work/oink).
```

A card opens the project's notes page; the repository and demo are links under it. A
project with no `media` shows a strip of the EEG sheet in its window.

### Charts in the notes

A fenced block marked `chart` is drawn as a figure in the site's own type and
colours, from the numbers written in it. Give `[[bar]]` rows for a comparison:

````markdown
```chart
title = "How wrong is the forecast over the next hour?"
sub = "Twenty held-out patients. Shorter is better."   # optional
unit = "mmHg"                                           # optional
note = "Single runs."                                   # optional, the caveat underneath
digits = 2            # decimal places; 2 unless set
# from = 0.5          # where the bars start, if not zero; the figure then says so
# from_label = "chance"
# to = 1.0            # where they end; the largest value unless set

[[bar]]
label = "Assume no change"
value = 2.54

[[bar]]
label = "Our model"
detail = "4 million parameters"   # optional second line
value = 2.15
mark = true                        # the row the text is about
```
````

or `x` and `[[series]]` for lines, each named at its right-hand end:

````markdown
```chart
title = "The further ahead, the harder"
unit = "mmHg"
x = [5, 15, 30, 60]
x_label = "minutes ahead"

[[series]]
name = "Our model"
values = [1.35, 1.90, 2.24, 2.59]
mark = true
```
````

A misspelt key or a value outside `from` and `to` stops the build with the
file's name.

### Pictures in the notes

A fenced block marked `picture` places a file from `static/media/` in the
notes. If you supply a caption, it appears underneath the image.

````markdown
```picture
file = "mock-tweet.webp"
alt = "What the picture shows, for someone who cannot see it"
caption = "The line printed under the picture."
```
````

### The pig

`pig = "poster"` under `[lab]` picks the colours of the lab's own pig (hero,
nav, icon). `classic` is the original artwork's palette. Palettes live in
`crates/pig/src/lib.rs`.

## Layout

```
crates/pig      the sprite: pixels, poses and palettes (no_std, shared)
crates/fx       the browser module: EEG simulation, pig behaviour, WebGL sheet
crates/server   the generator (`build`) and the local preview (`serve`)
content/        site.toml and one Markdown file per project
static/         stylesheet, fonts, pictures; static/wasm is built, not committed
dist/           the built site; not committed
```

`cargo run -p fx --example sheet 120 60` prints the EEG sheet as text: the printout the
site shows, or with `plain` added, the older table of numbers with traces through it
(the hero's canvas picks that with `data-sheet="plain"`).

### Pig mode

A hidden extra on the home page: the sheet gives way to a herd of text pigs
(`crates/fx/src/herd.rs`). Type `oink` anywhere on the page, or poke the pig
five times in a row, and do the same again to go back. Opening the page at
`#oink` starts it in pig mode.

## Fonts

Allo (display) and Paper Mono (text) are both under the SIL Open Font License
1.1. See `static/fonts/README.md`.
