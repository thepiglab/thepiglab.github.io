//! Browser wiring: find the pigs and the sheet in the page and run them.
//!
//! Everything runs from one `requestAnimationFrame` loop. Event handlers only
//! flip flags; the loop reads them, so nothing re-enters the app state.

use crate::actor::{Actor, Cue, Frame};
use crate::sheet::Sheet;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::{Clamped, JsCast};
use web_sys::{
    CanvasRenderingContext2d as Ctx2d, Document, Element, HtmlCanvasElement, HtmlElement, ImageData, Window,
};

/// One row of headroom so the sprite can bob.
const CANVAS_H: u32 = pig::H as u32 + 1;

struct Pig {
    holder: HtmlElement,
    canvas: HtmlCanvasElement,
    ctx: Ctx2d,
    actor: Actor,
    palette: pig::Palette,
    hero: bool,
    shown: Option<Frame>,
    pixels: Vec<u8>,
    hover: Rc<Cell<Option<bool>>>,
    poked: Rc<Cell<bool>>,
}

impl Pig {
    fn adopt(doc: &Document, holder: HtmlElement, seed: u32, calm: bool) -> Option<Pig> {
        let canvas: HtmlCanvasElement = doc.create_element("canvas").ok()?.dyn_into().ok()?;
        canvas.set_width(pig::W as u32);
        canvas.set_height(CANVAS_H);
        let ctx: Ctx2d = canvas.get_context("2d").ok()??.dyn_into().ok()?;
        let palette = pig::palette(&holder.get_attribute("data-pig").unwrap_or_default());
        let hero = holder.has_attribute("data-hero");

        let hover = Rc::new(Cell::new(None));
        let poked = Rc::new(Cell::new(false));
        for (event, value) in [("pointerenter", Some(true)), ("pointerleave", Some(false))] {
            let flag = hover.clone();
            listen(&holder, event, move || flag.set(value));
        }
        let flag = poked.clone();
        listen(&holder, "click", move || flag.set(true));

        let mut pig = Pig {
            holder,
            canvas,
            ctx,
            actor: Actor::new(seed, calm),
            palette,
            hero,
            shown: None,
            pixels: vec![0; pig::W * pig::H * 4],
            hover,
            poked,
        };
        // Draw before swapping in, so the server-rendered image never blinks out.
        pig.paint(Frame {
            pose: pig::Pose::REST,
            bob: 0,
        });
        pig.holder.set_text_content(None);
        pig.holder.append_child(&pig.canvas).ok()?;
        Some(pig)
    }

    /// Scale by a whole number of device pixels so every sprite pixel is the same size.
    fn fit(&self, dpr: f64) {
        let room = self.holder.client_width() as f64;
        if room <= 0.0 {
            return;
        }
        let exact = room * dpr / pig::W as f64 + 0.01;
        let style = self.canvas.style();
        if exact < 1.0 {
            // Less than one device pixel per sprite pixel (a small pig on a
            // low-density screen): fill the holder and let the browser smooth it.
            let _ = style.set_property("width", &format!("{room}px"));
            let _ = style.set_property("height", &format!("{}px", room * CANVAS_H as f64 / pig::W as f64));
            let _ = style.set_property("image-rendering", "auto");
        } else {
            let scale = exact.floor();
            let _ = style.set_property("width", &format!("{}px", pig::W as f64 * scale / dpr));
            let _ = style.set_property("height", &format!("{}px", CANVAS_H as f64 * scale / dpr));
            let _ = style.remove_property("image-rendering");
        }
    }

    fn paint(&mut self, frame: Frame) {
        if self.shown == Some(frame) {
            return;
        }
        self.shown = Some(frame);
        pig::paint(&frame.pose, &self.palette, &mut self.pixels);
        if let Ok(image) =
            ImageData::new_with_u8_clamped_array_and_sh(Clamped(&self.pixels), pig::W as u32, pig::H as u32)
        {
            self.ctx.clear_rect(0.0, 0.0, pig::W as f64, CANVAS_H as f64);
            let _ = self.ctx.put_image_data(&image, 0.0, frame.bob as f64);
        }
    }

    fn tick(&mut self, now: f64) -> Option<Cue> {
        let mut cue = None;
        if let Some(on) = self.hover.take() {
            cue = self.actor.set_hover(on, now);
        }
        if self.poked.take() {
            cue = Some(self.actor.poke(now));
        }
        let (frame, acted) = self.actor.tick(now);
        self.paint(frame);
        cue.or(acted)
    }
}

/// Sends the footer's pigs across one group at a time: a pig, a pair, or a mother with one
/// or two piglets, from the left or the right at random. The next group sets out a few
/// seconds after the last pig of this one has left, so pigs never meet head on.
fn parade(win: &Window, strip: Element) {
    let Ok(list) = strip.query_selector_all(".trot") else { return };
    let pigs: Vec<Element> = (0..list.length()).filter_map(|n| list.item(n)?.dyn_into().ok()).collect();
    let big: Vec<usize> = (0..pigs.len()).filter(|&i| pigs[i].class_list().contains("trot--big")).collect();
    let kid: Vec<usize> = (0..pigs.len()).filter(|&i| pigs[i].class_list().contains("trot--kid")).collect();
    if big.is_empty() {
        return;
    }
    let _ = strip.set_attribute("data-parade", "");
    let left = Rc::new(Cell::new(0usize));
    let go: Rc<RefCell<Option<Box<dyn Fn()>>>> = Rc::new(RefCell::new(None));

    // A walk ends (forwards) when the pig is off screen: once all of the group are, wait, then go.
    for pig in &pigs {
        let (pig2, left, go, win) = (pig.clone(), left.clone(), go.clone(), win.clone());
        let ended = Closure::<dyn FnMut(web_sys::Event)>::new(move |event: web_sys::Event| {
            let name = js_sys::Reflect::get(&event, &"animationName".into()).ok().and_then(|v| v.as_string());
            match name.as_deref() {
                Some("walk-right" | "walk-left") => {
                    let _ = pig2.remove_attribute("data-walk");
                    left.set(left.get().saturating_sub(1));
                    if left.get() == 0 {
                        let go = go.clone();
                        let next = Closure::once_into_js(move || {
                            let f = go.borrow();
                            if let Some(f) = f.as_ref() {
                                f();
                            }
                        });
                        let pause = 3_000.0 + js_sys::Math::random() * 9_000.0;
                        let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(next.unchecked_ref(), pause as i32);
                    }
                }
                Some("hop" | "oink") => {
                    let _ = pig2.remove_attribute("data-do");
                }
                _ => {}
            }
        });
        let _ = pig.add_event_listener_with_callback("animationend", ended.as_ref().unchecked_ref());
        ended.forget();
    }

    let send = {
        let left = left.clone();
        move || {
            let pick = |of: &[usize]| of[(js_sys::Math::random() * of.len() as f64) as usize % of.len()];
            let roll = js_sys::Math::random();
            let mut group = vec![pick(&big)];
            if roll < 0.3 {
                // alone
            } else if roll < 0.55 && !kid.is_empty() {
                group.push(kid[0]);
            } else if roll < 0.8 && kid.len() > 1 {
                group.extend([kid[0], kid[1]]);
            } else if big.len() > 1 {
                group.push(if group[0] == big[0] { big[1] } else { big[0] });
            }
            let side = if js_sys::Math::random() < 0.5 { "right" } else { "left" };
            left.set(group.len());
            // Each walks a pig's length, and a little gap, behind the one ahead (widths in ch).
            let mut lead = 0.0;
            for (k, &i) in group.iter().enumerate() {
                if k > 0 {
                    let ahead = group[k - 1];
                    lead += if pigs[ahead].class_list().contains("trot--kid") { 12.0 } else { 15.0 };
                    lead += 4.0 + (js_sys::Math::random() * 6.0).floor();
                }
                if let Some(el) = pigs[i].dyn_ref::<HtmlElement>() {
                    let _ = el.style().set_property("--lead", &format!("{lead}ch"));
                }
                let _ = pigs[i].set_attribute("data-walk", side);
            }
        }
    };
    send();
    *go.borrow_mut() = Some(Box::new(send));
}

fn listen(target: &Element, event: &str, f: impl FnMut() + 'static) {
    let closure = Closure::<dyn FnMut()>::new(f);
    let _ = target.add_event_listener_with_callback(event, closure.as_ref().unchecked_ref());
    closure.forget();
}

#[derive(Default)]
struct Flags {
    /// The page was resized or the font arrived: lay everything out again.
    stale: Cell<bool>,
    font: Cell<bool>,
    /// A font arrived and text may have moved: the sheet makes room again.
    moved: Cell<bool>,
    /// The sheet is on screen.
    seen: Cell<bool>,
    /// Somebody asked for pig mode, or asked to leave it.
    oink: Cell<bool>,
}

struct App {
    win: Window,
    doc: Document,
    calm: bool,
    pigs: Vec<Pig>,
    sheet: Option<Sheet>,
    flags: Rc<Flags>,
    last: f64,
    redraw: bool,
    /// When the hero pig was last poked, to notice five pokes in a row.
    pokes: Vec<f64>,
    /// The next poke is the jump the pig makes on its own as pig mode turns.
    jump: bool,
}

/// Pokes in a row, and the milliseconds they must fit in, to reach pig mode.
const POKES: usize = 5;
const POKES_WITHIN: f64 = 2500.0;

impl App {
    fn frame(&mut self, now: f64) {
        let dt = if self.last == 0.0 {
            0.0
        } else {
            ((now - self.last) / 1000.0).clamp(0.0, 0.1)
        };
        self.last = now;

        if self.flags.stale.replace(false) {
            let dpr = self.win.device_pixel_ratio().clamp(1.0, 3.0);
            for pig in &self.pigs {
                pig.fit(dpr);
            }
            if self.flags.font.get() {
                if let Some(sheet) = &mut self.sheet {
                    sheet.layout(&self.win, &self.doc);
                    self.flags.moved.set(false);
                    self.redraw = true;
                }
            }
        }
        if self.flags.moved.replace(false) {
            if let Some(sheet) = &mut self.sheet {
                sheet.mask(&self.win, &self.doc);
                self.redraw = true;
            }
        }

        for pig in &mut self.pigs {
            let cue = pig.tick(now);
            if !pig.hero {
                continue;
            }
            if let (Some(cue), Some(sheet)) = (cue, &mut self.sheet) {
                match cue {
                    Cue::Blink(side) => sheet.blink(side),
                    Cue::Poke => {
                        sheet.poke();
                        if std::mem::take(&mut self.jump) {
                            continue;
                        }
                        self.pokes.retain(|&at| now - at < POKES_WITHIN);
                        self.pokes.push(now);
                        if self.pokes.len() >= POKES {
                            self.pokes.clear();
                            self.flags.oink.set(true);
                        }
                    }
                }
            }
        }

        // Pig mode, the hidden extra: the herd takes the sheet over, the page
        // is marked so the stylesheet can say so, and the pig jumps, which
        // startles the herd as it arrives.
        if self.flags.oink.get() {
            if let Some(sheet) = self.sheet.as_mut().filter(|sheet| sheet.ready()) {
                self.flags.oink.set(false);
                let on = !sheet.herding();
                if let Some(root) = self.doc.document_element() {
                    let _ = if on {
                        root.set_attribute("data-pig-mode", "")
                    } else {
                        root.remove_attribute("data-pig-mode")
                    };
                }
                sheet.herd(on, &self.win, &self.doc);
                self.redraw = true;
                self.pokes.clear();
                for pig in self.pigs.iter().filter(|pig| pig.hero) {
                    pig.poked.set(true);
                    self.jump = true;
                }
            }
        }

        if let Some(sheet) = &mut self.sheet {
            if sheet.ready() {
                let moving = self.flags.seen.get() && !self.calm;
                if moving {
                    sheet.step(dt);
                }
                // Resizing a canvas blanks it, so repaint after a layout even
                // when the sheet is off screen or held still.
                if moving || self.redraw {
                    sheet.draw();
                }
                self.redraw = false;
            }
        }
    }
}

/// The animation-frame callback, held where it can reach itself to ask for the next frame.
type Tick = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;

pub fn boot() -> Option<()> {
    let win = web_sys::window()?;
    let doc = win.document()?;
    let calm = win
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|m| m.matches());
    let seed = (js_sys::Math::random() * 4_294_967_295.0) as u32;
    let flags = Rc::new(Flags::default());
    flags.stale.set(true);

    let mut pigs = Vec::new();
    if let Ok(list) = doc.query_selector_all("[data-pig]") {
        for n in 0..list.length() {
            let Some(holder) = list.item(n).and_then(|n| n.dyn_into::<HtmlElement>().ok()) else {
                continue;
            };
            if let Some(pig) = Pig::adopt(&doc, holder, seed.wrapping_add(n.wrapping_mul(0x9e37_79b9)), calm) {
                pigs.push(pig);
            }
        }
    }

    // The footer's pigs in type. A click makes one hop or say oink, at random.
    if let Ok(list) = doc.query_selector_all(".trot") {
        for n in 0..list.length() {
            let Some(el) = list.item(n).and_then(|n| n.dyn_into::<Element>().ok()) else {
                continue;
            };
            let clicked = el.clone();
            let window = win.clone();
            listen(&el, "click", move || {
                if !calm {
                    // The animation's end clears this again (see `parade`).
                    let act = if js_sys::Math::random() < 0.5 { "jump" } else { "oink" };
                    let _ = clicked.set_attribute("data-do", act);
                    return;
                }
                // With reduced motion nothing animates, so the pig only speaks, and a timer hushes it.
                let _ = clicked.set_attribute("data-do", "oink");
                let hushed = clicked.clone();
                let hush = Closure::once_into_js(move || {
                    let _ = hushed.remove_attribute("data-do");
                });
                let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(hush.unchecked_ref(), 1_000);
            });
        }
    }
    if !calm {
        if let Some(strip) = doc.query_selector(".foot__strip").ok().flatten() {
            parade(&win, strip);
        }
    }

    let sheet = doc
        .query_selector("canvas[data-sheet]")
        .ok()
        .flatten()
        .and_then(|el| el.dyn_into::<HtmlCanvasElement>().ok())
        .and_then(|canvas| Sheet::new(&doc, canvas, seed));

    if let Some(sheet) = &sheet {
        // Wait for the page's monospace font so the atlas is drawn with it.
        let arrived = {
            let flags = flags.clone();
            Closure::<dyn FnMut(JsValue)>::new(move |_| {
                flags.font.set(true);
                flags.stale.set(true);
            })
        };
        let _ = doc.fonts().load("400 12px \"Paper Mono\"").then2(&arrived, &arrived);
        arrived.forget();

        // The display font can land later and move the title.
        let flag = flags.clone();
        let settled = Closure::<dyn FnMut()>::new(move || flag.moved.set(true));
        let _ = doc
            .fonts()
            .add_event_listener_with_callback("loadingdone", settled.as_ref().unchecked_ref());
        settled.forget();

        let seen = {
            let flags = flags.clone();
            Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
                if let Ok(entry) = entries
                    .get(entries.length().saturating_sub(1))
                    .dyn_into::<web_sys::IntersectionObserverEntry>()
                {
                    flags.seen.set(entry.is_intersecting());
                }
            })
        };
        if let Ok(observer) = web_sys::IntersectionObserver::new(seen.as_ref().unchecked_ref()) {
            observer.observe(sheet.element());
        } else {
            flags.seen.set(true);
        }
        seen.forget();

        let resized = {
            let flags = flags.clone();
            Closure::<dyn FnMut()>::new(move || flags.stale.set(true))
        };
        if let Ok(observer) = web_sys::ResizeObserver::new(resized.as_ref().unchecked_ref()) {
            observer.observe(sheet.element());
        }
        resized.forget();

        // Pig mode: spell "oink" anywhere on the page, or open it at #oink.
        // (Five pokes in a row get there too; the frame loop counts those.)
        let typed = Cell::new([0u8; 4]);
        let flag = flags.clone();
        let spelled = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move |event: web_sys::KeyboardEvent| {
            if event.ctrl_key() || event.meta_key() || event.alt_key() {
                return;
            }
            let letter = match event.key().as_bytes() {
                [one] => one.to_ascii_lowercase(),
                _ => 0,
            };
            let [_, b, c, d] = typed.get();
            typed.set([b, c, d, letter]);
            if typed.get() == *b"oink" {
                typed.set([0; 4]);
                flag.oink.set(true);
            }
        });
        let _ = win.add_event_listener_with_callback("keydown", spelled.as_ref().unchecked_ref());
        spelled.forget();
        if win.location().hash().as_deref() == Ok("#oink") {
            flags.oink.set(true);
        }
    }

    {
        let flags = flags.clone();
        let closure = Closure::<dyn FnMut()>::new(move || flags.stale.set(true));
        let _ = win.add_event_listener_with_callback("resize", closure.as_ref().unchecked_ref());
        closure.forget();
    }

    if pigs.is_empty() && sheet.is_none() {
        return Some(());
    }

    let app = Rc::new(RefCell::new(App {
        win: win.clone(),
        doc,
        calm,
        pigs,
        sheet,
        flags,
        last: 0.0,
        redraw: false,
        pokes: Vec::new(),
        jump: false,
    }));
    let tick: Tick = Rc::new(RefCell::new(None));
    let again = tick.clone();
    let window = win.clone();
    *tick.borrow_mut() = Some(Closure::new(move |now: f64| {
        app.borrow_mut().frame(now);
        if let Some(f) = again.borrow().as_ref() {
            let _ = window.request_animation_frame(f.as_ref().unchecked_ref());
        }
    }));
    let first = tick.borrow();
    win.request_animation_frame(first.as_ref()?.as_ref().unchecked_ref())
        .ok()?;
    Some(())
}
