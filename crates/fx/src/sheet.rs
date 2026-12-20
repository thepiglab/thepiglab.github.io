//! Draws the EEG sheet with WebGL2.
//!
//! The whole sheet is one full-screen triangle. A small data texture holds one
//! texel per character (glyph, ink, background); the fragment shader looks the
//! glyph up in an atlas rasterised once from the page's own monospace font.
//! Sliding the sheet is a single uniform, and a new row costs one
//! `texSubImage2D` of a few hundred bytes.
//!
//! In pig mode the same sheet shows the herd instead. Its pigs change
//! expression where they stand, so every row on screen is written again each
//! frame: still only a few tens of kilobytes.

use crate::field::{Field, Look, Side, CELL, STRIDE};
use crate::herd::{Herd, Place};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    CanvasRenderingContext2d as Ctx2d, Document, Element, HtmlCanvasElement, Node, WebGl2RenderingContext as Gl,
    WebGlProgram, WebGlTexture, WebGlUniformLocation, Window,
};

const VERT: &str = "#version 300 es
void main() {
  vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
  gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}";

const FRAG: &str = "#version 300 es
precision highp float;
precision highp int;
uniform sampler2D uCells;
uniform sampler2D uAtlas;
uniform sampler2D uMask;
uniform vec2 uRes;
uniform vec2 uOrigin;
uniform vec2 uCell;
uniform ivec2 uGrid;
uniform int uRing;
uniform int uHead;
uniform float uSlide;
uniform vec2 uGap;
uniform vec3 uPage;
uniform vec3 uFaint;
uniform vec3 uInk;
uniform vec3 uHot;
uniform vec3 uHotInk;
out vec4 color;
void main() {
  vec2 p = vec2(gl_FragCoord.x - 0.5, uRes.y - gl_FragCoord.y - 0.5) - uOrigin;
  vec3 c = uPage;
  vec2 size = vec2(uGrid) * uCell;
  if (p.x >= 0.0 && p.y >= 0.0 && p.x < size.x && p.y < size.y) {
    float y = p.y - uSlide + uCell.y;
    float line = floor(y / uCell.y);
    // The mask is fixed to the page and read at every pixel: the nearer a
    // character is to the text or the pig, the less of it shows.
    // Red is how much shows, green how loud it may be.
    vec2 m = texture(uMask, p / size).rg;
    float show = smoothstep(0.0, 1.0, m.r);
    float block = show * m.g;
    if (show > 0.0 || block > 0.0) {
      int row = int(line);
      float yin = y - line * uCell.y;
      int col = int(floor(p.x / uCell.x));
      float xin = p.x - float(col) * uCell.x;
      int ringRow = uHead - row;
      ringRow = ringRow - uRing * int(floor(float(ringRow) / float(uRing)));
      ivec4 cell = ivec4(texelFetch(uCells, ivec2(col, ringRow), 0) * 255.0 + 0.5);
      int g = cell.r;
      // Hushed, a bold number is set in the regular weight.
      if (m.g < 0.5 && g >= 128) g -= 128;
      float pad = floor((uCell.x - uGap.x) * 0.5);
      bool fill = (cell.b & 1) != 0
        || ((cell.b & 2) != 0 && xin < pad)
        || ((cell.b & 4) != 0 && xin >= uCell.x - pad);
      fill = fill && yin < uCell.y - uGap.y;
      vec3 base = fill ? mix(uPage, uHot, block) : uPage;
      vec2 auv = (vec2(float(g & 15), float(g >> 4)) * uCell + vec2(xin, yin) + 0.5) / vec2(textureSize(uAtlas, 0));
      float a = texture(uAtlas, auv).a;
      vec3 ink = cell.g == 0 ? uFaint : (cell.g == 3 ? uHotInk : uInk);
      c = mix(base, mix(uFaint, ink, m.g), a * show);
    }
  }
  color = vec4(c, 1.0);
}";

/// Steps of the mask per row of the sheet.
const SUB: usize = 4;

/// A line of text the sheet makes room for, in sheet pixels. A soft one only
/// hushes the numbers behind it; any other clears them away, and a tight one
/// lets them come a little closer first.
struct Zone {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    soft: bool,
    tight: bool,
}

/// Every text node under `node`, in document order.
fn text_nodes(node: &Node, out: &mut Vec<Node>) {
    let kids = node.child_nodes();
    for i in 0..kids.length() {
        let Some(kid) = kids.item(i) else {
            continue;
        };
        if kid.node_type() == Node::TEXT_NODE {
            out.push(kid);
        } else {
            text_nodes(&kid, out);
        }
    }
}

struct Uniforms {
    res: Option<WebGlUniformLocation>,
    origin: Option<WebGlUniformLocation>,
    cell: Option<WebGlUniformLocation>,
    grid: Option<WebGlUniformLocation>,
    ring: Option<WebGlUniformLocation>,
    head: Option<WebGlUniformLocation>,
    slide: Option<WebGlUniformLocation>,
    gap: Option<WebGlUniformLocation>,
    page: Option<WebGlUniformLocation>,
    faint: Option<WebGlUniformLocation>,
    ink: Option<WebGlUniformLocation>,
    hot: Option<WebGlUniformLocation>,
    hot_ink: Option<WebGlUniformLocation>,
}

pub struct Sheet {
    canvas: HtmlCanvasElement,
    gl: Gl,
    u: Uniforms,
    cells_tex: WebGlTexture,
    atlas_tex: WebGlTexture,
    mask_tex: WebGlTexture,
    atlas: HtmlCanvasElement,
    atlas_ctx: Ctx2d,
    atlas_key: (i32, i32),
    dpr: f64,
    cw: i32,
    rh: i32,
    cols: usize,
    rows: usize,
    ring: usize,
    head: usize,
    origin: (i32, i32),
    size: (u32, u32),
    slide: f64,
    /// CSS pixels per second.
    speed: f64,
    field: Option<Field>,
    look: Look,
    row: Vec<u8>,
    seed: u32,
    ready: bool,
    /// Pig mode: the herd that has taken the sheet over, and its clock in seconds.
    herd: Option<Herd>,
    clock: f64,
    /// Every row on screen, kept so the herd can be written over itself.
    cells: Vec<u8>,
    /// Rows that have come in over the top edge.
    count: i64,
    /// The middle of the real pig's head, in sheet pixels.
    pig_at: (f64, f64),
}

fn compile(gl: &Gl, kind: u32, src: &str) -> Option<web_sys::WebGlShader> {
    let shader = gl.create_shader(kind)?;
    gl.shader_source(&shader, src);
    gl.compile_shader(&shader);
    if gl.get_shader_parameter(&shader, Gl::COMPILE_STATUS).as_bool() != Some(true) {
        web_sys::console::error_1(&gl.get_shader_info_log(&shader).unwrap_or_default().into());
        return None;
    }
    Some(shader)
}

fn link(gl: &Gl) -> Option<WebGlProgram> {
    let program = gl.create_program()?;
    gl.attach_shader(&program, &compile(gl, Gl::VERTEX_SHADER, VERT)?);
    gl.attach_shader(&program, &compile(gl, Gl::FRAGMENT_SHADER, FRAG)?);
    gl.link_program(&program);
    if gl.get_program_parameter(&program, Gl::LINK_STATUS).as_bool() != Some(true) {
        web_sys::console::error_1(&gl.get_program_info_log(&program).unwrap_or_default().into());
        return None;
    }
    Some(program)
}

fn texture(gl: &Gl, unit: u32, filter: u32) -> Option<WebGlTexture> {
    let tex = gl.create_texture()?;
    gl.active_texture(Gl::TEXTURE0 + unit);
    gl.bind_texture(Gl::TEXTURE_2D, Some(&tex));
    for (name, value) in [
        (Gl::TEXTURE_MIN_FILTER, filter),
        (Gl::TEXTURE_MAG_FILTER, filter),
        (Gl::TEXTURE_WRAP_S, Gl::CLAMP_TO_EDGE),
        (Gl::TEXTURE_WRAP_T, Gl::CLAMP_TO_EDGE),
    ] {
        gl.tex_parameteri(Gl::TEXTURE_2D, name, value as i32);
    }
    Some(tex)
}

/// `#rrggbb` to unit floats.
fn hex(s: &str) -> Option<[f32; 3]> {
    let s = s.trim().strip_prefix('#')?;
    if s.len() != 6 {
        return None;
    }
    let v = u32::from_str_radix(s, 16).ok()?;
    Some([
        (v >> 16 & 255) as f32 / 255.0,
        (v >> 8 & 255) as f32 / 255.0,
        (v & 255) as f32 / 255.0,
    ])
}

impl Sheet {
    pub fn new(doc: &Document, canvas: HtmlCanvasElement, seed: u32) -> Option<Sheet> {
        let opts = js_sys::Object::new();
        for (key, value) in [
            // Keep the alpha channel: until the first frame is drawn the
            // canvas is then see-through, where an opaque one would be black.
            ("alpha", JsValue::TRUE),
            ("antialias", JsValue::FALSE),
            ("depth", JsValue::FALSE),
            ("stencil", JsValue::FALSE),
            ("powerPreference", JsValue::from_str("low-power")),
        ] {
            js_sys::Reflect::set(&opts, &key.into(), &value).ok()?;
        }
        let gl: Gl = canvas
            .get_context_with_context_options("webgl2", &opts)
            .ok()??
            .dyn_into()
            .ok()?;

        let program = link(&gl)?;
        gl.use_program(Some(&program));
        let vao = gl.create_vertex_array()?;
        gl.bind_vertex_array(Some(&vao));
        gl.pixel_storei(Gl::UNPACK_ALIGNMENT, 1);
        gl.disable(Gl::DEPTH_TEST);
        gl.disable(Gl::BLEND);

        let cells_tex = texture(&gl, 0, Gl::NEAREST)?;
        let atlas_tex = texture(&gl, 1, Gl::NEAREST)?;
        let mask_tex = texture(&gl, 2, Gl::LINEAR)?;
        let loc = |name: &str| gl.get_uniform_location(&program, name);
        gl.uniform1i(loc("uCells").as_ref(), 0);
        gl.uniform1i(loc("uAtlas").as_ref(), 1);
        gl.uniform1i(loc("uMask").as_ref(), 2);
        let u = Uniforms {
            res: loc("uRes"),
            origin: loc("uOrigin"),
            cell: loc("uCell"),
            grid: loc("uGrid"),
            ring: loc("uRing"),
            head: loc("uHead"),
            slide: loc("uSlide"),
            gap: loc("uGap"),
            page: loc("uPage"),
            faint: loc("uFaint"),
            ink: loc("uInk"),
            hot: loc("uHot"),
            hot_ink: loc("uHotInk"),
        };

        // The printout, unless `data-sheet` asks for the older table of numbers
        // with traces through it: "plain", or "named" to name its channels.
        let look = match canvas.get_attribute("data-sheet").as_deref() {
            Some("plain") => Look::Plain,
            Some("named") => Look::Named,
            _ => Look::Printout,
        };

        let atlas: HtmlCanvasElement = doc.create_element("canvas").ok()?.dyn_into().ok()?;
        let atlas_ctx: Ctx2d = atlas.get_context("2d").ok()??.dyn_into().ok()?;

        Some(Sheet {
            canvas,
            gl,
            u,
            cells_tex,
            atlas_tex,
            mask_tex,
            atlas,
            atlas_ctx,
            atlas_key: (0, 0),
            dpr: 1.0,
            cw: 0,
            rh: 0,
            cols: 0,
            rows: 0,
            ring: 0,
            head: 0,
            origin: (0, 0),
            size: (0, 0),
            slide: 0.0,
            speed: 30.0,
            field: None,
            look,
            row: Vec::new(),
            seed,
            ready: false,
            herd: None,
            clock: 0.0,
            cells: Vec::new(),
            count: 0,
            pig_at: (0.0, 0.0),
        })
    }

    pub fn element(&self) -> &HtmlCanvasElement {
        &self.canvas
    }

    pub fn blink(&mut self, side: Side) {
        if let Some(f) = &mut self.field {
            f.blink(side);
        }
    }

    pub fn poke(&mut self) {
        if let Some(herd) = &mut self.herd {
            herd.poke(self.clock);
        } else if let Some(f) = &mut self.field {
            f.poke();
        }
    }

    /// Whether the herd is out.
    pub fn herding(&self) -> bool {
        self.herd.is_some()
    }

    /// Pig mode on or off.
    pub fn herd(&mut self, on: bool, win: &Window, doc: &Document) {
        if !self.ready || on == self.herding() {
            return;
        }
        self.herd = on.then(|| Herd::new(self.cols));
        self.clock = 0.0;
        self.mask(win, doc);
        self.fill();
    }

    fn font(&self, weight: u32, px: f64) -> String {
        format!("{weight} {px}px \"Paper Mono\", ui-monospace, \"SF Mono\", Menlo, Consolas, monospace")
    }

    /// Rasterise every glyph the sheet uses into a 16 x 16 grid of cells.
    /// Rows 2..8 hold regular ASCII, rows 10..16 bold, row 0 the trace strokes.
    fn build_atlas(&mut self, font_px: f64) {
        let (cw, rh) = (self.cw, self.rh);
        if self.atlas_key == (cw, rh) {
            return;
        }
        self.atlas_key = (cw, rh);
        let ctx = &self.atlas_ctx;
        self.atlas.set_width((cw * 16) as u32);
        self.atlas.set_height((rh * 16) as u32);
        ctx.clear_rect(0.0, 0.0, (cw * 16) as f64, (rh * 16) as f64);
        ctx.set_fill_style_str("#fff");
        ctx.set_stroke_style_str("#fff");
        ctx.set_text_baseline("alphabetic");
        ctx.set_text_align("left");

        ctx.set_font(&self.font(400, font_px));
        let (ascent, descent, advance) = match ctx.measure_text("0") {
            Ok(m) => (m.font_bounding_box_ascent(), m.font_bounding_box_descent(), m.width()),
            Err(_) => (font_px * 0.8, font_px * 0.2, cw as f64),
        };
        let baseline = (((rh as f64) - (ascent + descent)) / 2.0 + ascent).round();
        let inset = ((cw as f64) - advance) / 2.0;

        let mut buf = [0u8; 4];
        for (weight, top) in [(400u32, 0i32), (700, 8)] {
            ctx.set_font(&self.font(weight, font_px));
            for code in 33u8..127 {
                let x = (code & 15) as i32 * cw;
                let y = ((code >> 4) as i32 + top) * rh;
                let _ = ctx.fill_text(
                    (code as char).encode_utf8(&mut buf),
                    x as f64 + inset,
                    y as f64 + baseline,
                );
            }
        }

        // Trace strokes, drawn to meet exactly at cell edges.
        let (w, h) = (cw as f64, rh as f64);
        let line = (1.45 * self.dpr).round().max(1.0);
        ctx.set_line_width(line);
        // Keep odd-width lines on pixel centres.
        let snap = |v: f64| {
            if line as i32 % 2 == 1 {
                v.floor() + 0.5
            } else {
                v.round()
            }
        };
        let (mx, my) = (snap(w / 2.0), snap(h / 2.0));
        let r = mx.min(w - mx).min(my);
        for g in 1..=6u8 {
            let x0 = g as f64 * w;
            ctx.save();
            ctx.begin_path();
            ctx.rect(x0, 0.0, w, h);
            ctx.clip();
            ctx.begin_path();
            match g {
                crate::field::glyph::VERT => {
                    ctx.move_to(x0 + mx, 0.0);
                    ctx.line_to(x0 + mx, h);
                }
                crate::field::glyph::HORZ => {
                    ctx.move_to(x0, my);
                    ctx.line_to(x0 + w, my);
                }
                crate::field::glyph::UP_RIGHT => {
                    ctx.move_to(x0 + mx, 0.0);
                    let _ = ctx.arc_to(x0 + mx, my, x0 + w, my, r);
                    ctx.line_to(x0 + w, my);
                }
                crate::field::glyph::DOWN_LEFT => {
                    ctx.move_to(x0, my);
                    let _ = ctx.arc_to(x0 + mx, my, x0 + mx, h, r);
                    ctx.line_to(x0 + mx, h);
                }
                crate::field::glyph::UP_LEFT => {
                    ctx.move_to(x0 + mx, 0.0);
                    let _ = ctx.arc_to(x0 + mx, my, x0, my, r);
                    ctx.line_to(x0, my);
                }
                _ => {
                    ctx.move_to(x0 + w, my);
                    let _ = ctx.arc_to(x0 + mx, my, x0 + mx, h, r);
                    ctx.line_to(x0 + mx, h);
                }
            }
            ctx.stroke();
            ctx.restore();
        }

        // The eye of a pig in the herd.
        ctx.set_font(&self.font(400, font_px));
        let _ = ctx.fill_text("·", crate::field::glyph::DOT as f64 * w + inset, baseline);

        let gl = &self.gl;
        gl.active_texture(Gl::TEXTURE1);
        gl.bind_texture(Gl::TEXTURE_2D, Some(&self.atlas_tex));
        let _ = gl.tex_image_2d_with_u32_and_u32_and_html_canvas_element(
            Gl::TEXTURE_2D,
            0,
            Gl::RGBA as i32,
            Gl::RGBA,
            Gl::UNSIGNED_BYTE,
            &self.atlas,
        );
    }

    /// The line boxes of the text inside everything marked `data-cut`, trimmed
    /// to the ink of the letters and given in sheet pixels.
    fn zones(&self, win: &Window, doc: &Document) -> Vec<Zone> {
        let mut zones = Vec::new();
        let (Ok(list), Ok(range)) = (doc.query_selector_all("[data-cut]"), doc.create_range()) else {
            return zones;
        };
        let base = self.canvas.get_bounding_client_rect();
        let dpr = self.dpr;
        let (ox, oy) = (self.origin.0 as f64, self.origin.1 as f64);
        for n in 0..list.length() {
            let Some(el) = list.item(n).and_then(|n| n.dyn_into::<Element>().ok()) else {
                continue;
            };
            let cut = el.get_attribute("data-cut");
            let (soft, tight) = (cut.as_deref() == Some("soft"), cut.as_deref() == Some("tight"));
            let mut texts = Vec::new();
            text_nodes(&el, &mut texts);
            for text in texts {
                let content = text.text_content().unwrap_or_default();
                let (Some(parent), false) = (text.parent_element(), content.trim().is_empty()) else {
                    continue;
                };
                let (rise, drop) = self.ink(win, &parent, content.trim());
                if range.select_node_contents(&text).is_err() {
                    continue;
                }
                let Some(rects) = range.get_client_rects() else {
                    continue;
                };
                // One box per line the text runs over.
                for k in 0..rects.length() {
                    let Some(r) = rects.item(k) else {
                        continue;
                    };
                    if r.width() < 1.0 || r.height() < 1.0 {
                        continue;
                    }
                    let x = (r.left() - base.left()) * dpr - ox;
                    let y = (r.top() - base.top()) * dpr - oy;
                    let h = r.height() * dpr;
                    zones.push(Zone {
                        x0: x,
                        x1: x + r.width() * dpr,
                        y0: y + h * rise,
                        y1: y + h * drop,
                        soft,
                        tight,
                    });
                }
            }
        }
        zones
    }

    /// Where the ink of `text` starts and ends inside its line box, as
    /// fractions of the box's height, measured with the element's own font.
    fn ink(&self, win: &Window, el: &Element, text: &str) -> (f64, f64) {
        let fallback = (0.2, 0.85);
        let Ok(Some(style)) = win.get_computed_style(el) else {
            return fallback;
        };
        let get = |name: &str| style.get_property_value(name).unwrap_or_default();
        let upper;
        let text = if get("text-transform") == "uppercase" {
            upper = text.to_uppercase();
            &upper
        } else {
            text
        };
        self.atlas_ctx.set_font(&format!(
            "{} {} {} {}",
            get("font-style"),
            get("font-weight"),
            get("font-size"),
            get("font-family")
        ));
        let Ok(m) = self.atlas_ctx.measure_text(text) else {
            return fallback;
        };
        let (up, down) = (m.font_bounding_box_ascent(), m.font_bounding_box_descent());
        let (top, bottom) = (m.actual_bounding_box_ascent(), m.actual_bounding_box_descent());
        if up + down <= 0.0 || top + bottom <= 0.0 {
            return fallback;
        }
        ((up - top) / (up + down), (up + bottom) / (up + down))
    }

    /// Where the sheet makes room: for the frame's top and bottom edges, for
    /// the lines of text marked `data-cut`, and for the pig.
    ///
    /// Two bytes per column and `SUB` steps per row, read at every pixel. The
    /// first byte is how much shows there, falling away smoothly towards
    /// whatever the sheet is making room for; the second is how loud it may
    /// be, where 0 leaves only the faint ink. Also says where the middle of
    /// the real pig's head is, when the pig is on the page.
    fn build_mask(&self, win: &Window, doc: &Document) -> (Vec<u8>, usize, usize, Option<(f64, f64)>) {
        let mcols = self.cols;
        let mrows = self.rows * SUB;
        let mut mask = vec![255u8; mcols * mrows * 2];

        let cw = self.cw as f64;
        let rh = self.rh as f64;
        let step = rh / SUB as f64;
        // How far the fade runs: about three characters.
        let fade = cw * 3.2;

        // Rows fade in at the top edge and out at the bottom.
        let height = self.rows as f64 * rh;
        for s in 0..mrows {
            let y = (s as f64 + 0.5) * step;
            let inside = y.min(height - y) - rh * 0.3;
            let v = ((inside / (rh * 1.4)).clamp(0.0, 1.0) * 255.0) as u8;
            for i in 0..mcols {
                mask[(s * mcols + i) * 2] = v;
            }
        }

        // Nothing within `gap` of the box, and a fade from there outwards.
        let mut near = |x0: f64, y0: f64, x1: f64, y1: f64, gap: f64, byte: usize| {
            let reach = gap + fade;
            let i0 = ((x0 - reach) / cw).floor().max(0.0) as usize;
            let i1 = (((x1 + reach) / cw).ceil().max(0.0) as usize).min(mcols);
            let s0 = ((y0 - reach) / step).floor().max(0.0) as usize;
            let s1 = (((y1 + reach) / step).ceil().max(0.0) as usize).min(mrows);
            for s in s0..s1 {
                let y = (s as f64 + 0.5) * step;
                let dy = (y0 - y).max(y - y1).max(0.0);
                for i in i0..i1 {
                    let x = (i as f64 + 0.5) * cw;
                    let dx = (x0 - x).max(x - x1).max(0.0);
                    let v = (((dx.hypot(dy) - gap) / fade).clamp(0.0, 1.0) * 255.0) as u8;
                    let at = (s * mcols + i) * 2 + byte;
                    mask[at] = mask[at].min(v);
                }
            }
        };

        for zone in self.zones(win, doc) {
            let gap = if zone.soft {
                rh * 0.5
            } else if zone.tight {
                cw * 0.4
            } else {
                cw * 0.9
            };
            // Text close to the top or bottom edge leaves no room for a number
            // to arrive, show and go again: it would only flash. So nothing
            // shows between such text and the edge.
            let (mut y0, mut y1) = (zone.y0, zone.y1);
            if !zone.soft {
                let reach = gap + fade;
                let settled = rh * 1.7;
                if y0 - reach - settled < rh * 2.0 {
                    y0 = -rh * 2.0;
                }
                if height - (y1 + reach) - settled < rh * 2.0 {
                    y1 = height + rh * 2.0;
                }
            }
            near(zone.x0, y0, zone.x1, y1, gap, zone.soft as usize);
        }

        let mut pig_at = None;
        if let Ok(Some(el)) = doc.query_selector("[data-hero] canvas") {
            let base = self.canvas.get_bounding_client_rect();
            let r = el.get_bounding_client_rect();
            let px = (r.left() - base.left()) * self.dpr - self.origin.0 as f64;
            let py = (r.top() - base.top()) * self.dpr - self.origin.1 as f64;
            let unit = r.width() * self.dpr / pig::W as f64;
            if unit > 0.0 {
                pig_at = Some((px + 41.0 * unit, py + 50.0 * unit));
                // The pig's outline, a run of sprite pixels at a time, and
                // closer in, the sparks that come and go above its cap.
                let parts = [
                    (pig::solid as fn(usize, usize) -> bool, cw * 0.6),
                    (pig::spark, cw * 0.3),
                ];
                for (part, gap) in parts {
                    for sy in 0..pig::H {
                        let mut run: Option<usize> = None;
                        for sx in 0..=pig::W {
                            let ink = sx < pig::W && part(sx, sy);
                            match (ink, run) {
                                (true, None) => run = Some(sx),
                                (false, Some(from)) => {
                                    let y = py + sy as f64 * unit;
                                    near(px + from as f64 * unit, y, px + sx as f64 * unit, y + unit, gap, 0);
                                    run = None;
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
        (mask, mcols, mrows, pig_at)
    }

    /// Work out again where the sheet makes room. Call when text has moved.
    pub fn mask(&mut self, win: &Window, doc: &Document) {
        if self.cols == 0 || self.rows == 0 {
            return;
        }
        let (mask, mcols, mrows, pig_at) = self.build_mask(win, doc);
        if let Some(at) = pig_at {
            self.pig_at = at;
        }
        let gl = &self.gl;
        gl.active_texture(Gl::TEXTURE2);
        gl.bind_texture(Gl::TEXTURE_2D, Some(&self.mask_tex));
        let _ = gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
            Gl::TEXTURE_2D,
            0,
            Gl::RG8 as i32,
            mcols as i32,
            mrows as i32,
            0,
            Gl::RG,
            Gl::UNSIGNED_BYTE,
            Some(&mask),
        );
    }

    /// Size everything to the canvas. Call when the page or the font changes.
    pub fn layout(&mut self, win: &Window, doc: &Document) {
        let rect = self.canvas.get_bounding_client_rect();
        let dpr = win.device_pixel_ratio().clamp(1.0, 2.0);
        let (w, h) = (
            (rect.width() * dpr).round() as u32,
            (rect.height() * dpr).round() as u32,
        );
        if w < 16 || h < 16 {
            return;
        }
        self.dpr = dpr;
        self.size = (w, h);
        self.canvas.set_width(w);
        self.canvas.set_height(h);

        // Pick a font size whose advance is a whole number of device pixels.
        self.atlas_ctx.set_font(&self.font(400, 100.0));
        let ratio = self
            .atlas_ctx
            .measure_text("0")
            .map(|m| m.width() / 100.0)
            .unwrap_or(0.6)
            .clamp(0.4, 0.8);
        let target = if rect.width() < 700.0 { 10.0 } else { 11.0 };
        self.cw = ((target * ratio * dpr).round() as i32).max(4);
        let font_px = self.cw as f64 / ratio;
        self.rh = (font_px * 1.34).round() as i32;
        self.build_atlas(font_px);

        let margin = (rect.width() * 0.028).clamp(12.0, 40.0) * dpr;
        let fit = ((w as f64 - 2.0 * margin) / self.cw as f64).floor() as usize;
        // End on a digit, not on the space after a number.
        let cols = ((fit + 1) / CELL * CELL).saturating_sub(1).max(CELL - 1);
        let rows = (((h as f64 - 2.0 * margin) / self.rh as f64).floor() as usize).max(4);
        self.origin = (
            ((w as i32 - cols as i32 * self.cw) / 2).max(0),
            ((h as i32 - rows as i32 * self.rh) / 2).max(0),
        );

        if self.cols != cols || self.field.is_none() {
            self.field = Some(Field::new(cols, self.seed, self.look));
        }
        if self.herd.is_some() {
            self.herd = Some(Herd::new(cols));
        }
        self.cols = cols;
        self.rows = rows;
        self.ring = rows + 2;
        self.row = vec![0u8; cols * STRIDE];
        self.head = self.ring - 1;
        self.slide = 0.0;

        self.gl.viewport(0, 0, w as i32, h as i32);
        self.mask(win, doc);
        self.fill();

        let gl = &self.gl;
        let u = &self.u;
        gl.uniform2f(u.res.as_ref(), w as f32, h as f32);
        gl.uniform2f(u.origin.as_ref(), self.origin.0 as f32, self.origin.1 as f32);
        gl.uniform2f(u.cell.as_ref(), self.cw as f32, self.rh as f32);
        gl.uniform2i(u.grid.as_ref(), cols as i32, rows as i32);
        gl.uniform1i(u.ring.as_ref(), self.ring as i32);
        gl.uniform2f(u.gap.as_ref(), (1.5 * dpr).round() as f32, dpr.round() as f32);

        // Colours come from the stylesheet so the palette lives in one place.
        if let Ok(Some(style)) = win.get_computed_style(&self.canvas) {
            let get = |name: &str, fallback: [f32; 3]| {
                style
                    .get_property_value(name)
                    .ok()
                    .and_then(|v| hex(&v))
                    .unwrap_or(fallback)
            };
            for (loc, name, fallback) in [
                (&u.page, "--sheet-page", [0.847, 0.655, 0.596]),
                (&u.faint, "--sheet-faint", [0.75, 0.57, 0.5]),
                (&u.ink, "--sheet-ink", [0.16, 0.09, 0.07]),
                (&u.hot, "--sheet-hot", [0.77, 0.39, 0.36]),
                (&u.hot_ink, "--sheet-hot-ink", [0.2, 0.07, 0.06]),
            ] {
                let [r, g, b] = get(name, fallback);
                gl.uniform3f(loc.as_ref(), r, g, b);
            }
        }
        self.ready = true;
    }

    pub fn ready(&self) -> bool {
        self.ready
    }

    /// Advance the sheet by `dt` seconds.
    pub fn step(&mut self, dt: f64) {
        if !self.ready {
            return;
        }
        self.slide += self.speed * self.dpr * dt;
        let rh = self.rh as f64;
        let mut pushed = 0;
        while self.slide >= rh {
            self.slide -= rh;
            pushed += 1;
            if pushed > 3 {
                self.slide = 0.0;
                break;
            }
            self.head = (self.head + 1) % self.ring;
            self.count += 1;
            if self.herd.is_some() {
                // Written below, with every other row.
                continue;
            }
            if let Some(field) = &mut self.field {
                field.next_row(&mut self.row);
            }
            let gl = &self.gl;
            gl.active_texture(Gl::TEXTURE0);
            gl.bind_texture(Gl::TEXTURE_2D, Some(&self.cells_tex));
            let _ = gl.tex_sub_image_2d_with_i32_and_i32_and_u32_and_type_and_opt_u8_array(
                Gl::TEXTURE_2D,
                0,
                0,
                self.head as i32,
                self.cols as i32,
                1,
                Gl::RGBA,
                Gl::UNSIGNED_BYTE,
                Some(&self.row),
            );
        }
        if self.herd.is_some() {
            self.clock += dt;
            self.herd_rows();
            let gl = &self.gl;
            gl.active_texture(Gl::TEXTURE0);
            gl.bind_texture(Gl::TEXTURE_2D, Some(&self.cells_tex));
            let _ = gl.tex_sub_image_2d_with_i32_and_i32_and_u32_and_type_and_opt_u8_array(
                Gl::TEXTURE_2D,
                0,
                0,
                0,
                self.cols as i32,
                self.ring as i32,
                Gl::RGBA,
                Gl::UNSIGNED_BYTE,
                Some(&self.cells),
            );
        }
    }

    /// Write the herd into every row, as it stands now.
    fn herd_rows(&mut self) {
        let Some(herd) = &self.herd else {
            return;
        };
        let (cols, ring, rh, dpr) = (self.cols, self.ring, self.rh as f64, self.dpr);
        let mut at = Place {
            col: self.cw as f64 / dpr,
            y: 0.0,
            height: self.rows as f64 * rh / dpr,
            pig: (self.pig_at.0 / dpr, self.pig_at.1 / dpr),
        };
        // Counting back from the row sliding in over the top edge.
        for back in 0..ring {
            let slot = (self.head + ring - back) % ring;
            at.y = ((back as f64 - 0.5) * rh + self.slide.floor()) / dpr;
            let row = &mut self.cells[slot * cols * STRIDE..][..cols * STRIDE];
            herd.row(self.count - back as i64, &at, self.clock, row);
        }
    }

    /// Write every row again and send the lot: history from the recording, so
    /// the page opens part-way through it, or the herd as it stands.
    fn fill(&mut self) {
        let (cols, ring) = (self.cols, self.ring);
        self.cells.clear();
        self.cells.resize(cols * ring * STRIDE, 0);
        if self.herd.is_some() {
            self.herd_rows();
        } else if let Some(field) = &mut self.field {
            for chunk in self.cells.chunks_mut(cols * STRIDE) {
                field.next_row(chunk);
            }
            self.head = ring - 1;
        }
        let gl = &self.gl;
        gl.active_texture(Gl::TEXTURE0);
        gl.bind_texture(Gl::TEXTURE_2D, Some(&self.cells_tex));
        let _ = gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
            Gl::TEXTURE_2D,
            0,
            Gl::RGBA8 as i32,
            cols as i32,
            ring as i32,
            0,
            Gl::RGBA,
            Gl::UNSIGNED_BYTE,
            Some(&self.cells),
        );
    }

    pub fn draw(&self) {
        if !self.ready {
            return;
        }
        let gl = &self.gl;
        gl.uniform1i(self.u.head.as_ref(), self.head as i32);
        gl.uniform1f(self.u.slide.as_ref(), self.slide.floor() as f32);
        gl.draw_arrays(Gl::TRIANGLES, 0, 3);
    }
}
