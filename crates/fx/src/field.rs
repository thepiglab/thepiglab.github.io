//! The EEG sheet: a strip chart that runs down the page, drawn in characters.
//!
//! Every row is one moment in time. The site shows the printout: each channel
//! prints its value every row, at the column the value pushes it to, so the
//! column of numbers is the waveform, on dotted paper. The older look, a grid
//! of four-digit numbers with each channel's trace drawn through it in line
//! characters, is still here as [`Look::Plain`] and [`Look::Named`]. New rows
//! are generated at the top and the renderer slides the whole sheet down.
//!
//! Each character is written as four bytes: glyph, ink, background, unused.
//! This module is pure Rust so it can be tested and previewed off the browser.

use core::f32::consts::{PI, TAU};

/// Characters per number cell: `d.dd` and a space.
pub const CELL: usize = 5;
/// Bytes per character in a row buffer.
pub const STRIDE: usize = 4;

/// Glyph codes. Printable ASCII keeps its own code; the trace uses these.
pub mod glyph {
    /// `│`
    pub const VERT: u8 = 1;
    /// `─`
    pub const HORZ: u8 = 2;
    /// `╰` joins the top edge to the right edge.
    pub const UP_RIGHT: u8 = 3;
    /// `╮` joins the left edge to the bottom edge.
    pub const DOWN_LEFT: u8 = 4;
    /// `╯` joins the top edge to the left edge.
    pub const UP_LEFT: u8 = 5;
    /// `╭` joins the right edge to the bottom edge.
    pub const DOWN_RIGHT: u8 = 6;
    /// `·`, the eye of a pig in the herd.
    pub const DOT: u8 = 7;
    /// Added to an ASCII code to select the bold face.
    pub const BOLD: u8 = 128;
}

/// Ink codes.
pub mod ink {
    pub const FAINT: u8 = 0;
    pub const STRONG: u8 = 1;
    pub const TRACE: u8 = 2;
    pub const HOT: u8 = 3;
}

/// Background bits for the highlighted blocks.
pub mod block {
    pub const FULL: u8 = 1;
    /// Fill the left part of a space: the right padding of the block before it.
    pub const LEFT: u8 = 2;
    /// Fill the right part of a space: the left padding of the block after it.
    pub const RIGHT: u8 = 4;
}

/// How the sheet is set out.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Look {
    /// A table of numbers with a few wide channels traced through it, and
    /// nothing to say which is which.
    Plain,
    /// The same with more channels, each named every so often, the last one a
    /// heart lead.
    Named,
    /// A printout: each channel prints its own value every row, pushed left or
    /// right by the value itself, so the column of numbers is the waveform. Dots
    /// of paper fill the rest. Named like [`Look::Named`].
    #[default]
    Printout,
}

/// Rows between two rows of channel names.
const NAME_EVERY: i64 = 26;

/// Scalp electrodes, front of the head to the back.
const HEAD: [&str; 17] = [
    "Fp1", "Fp2", "F7", "F3", "Fz", "F4", "F8", "T3", "C3", "Cz", "C4", "T4", "P3", "Pz", "P4", "O1", "O2",
];

/// Names for `count` channels: scalp electrodes spread front to back, then the
/// heart lead when there is room for it.
fn names(count: usize) -> Vec<&'static str> {
    let scalp = if count >= 4 { count - 1 } else { count };
    let last = scalp.saturating_sub(1).max(1);
    let mut out: Vec<_> = (0..scalp)
        .map(|i| HEAD[((i * (HEAD.len() - 1) + last / 2) / last).min(HEAD.len() - 1)])
        .collect();
    if count >= 4 {
        out.push("ECG");
    }
    out
}

/// Which side of the head an eye movement came from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Left,
    Right,
    Both,
}

struct Rng(u32);

impl Rng {
    fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }

    fn unit(&mut self) -> f32 {
        (self.next() >> 8) as f32 / 16_777_216.0
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }
}

pub(crate) fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h =
        (x as u32).wrapping_mul(0x27d4_eb2d) ^ (y as u32).wrapping_mul(0x1656_67b1) ^ seed.wrapping_mul(0x9e37_79b9);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    (h >> 8) as f32 / 16_777_216.0
}

/// Smooth value noise in `0..1`.
fn noise(x: f32, y: f32, seed: u32) -> f32 {
    let (xf, yf) = (x.floor(), y.floor());
    let (xi, yi) = (xf as i32, yf as i32);
    let (tx, ty) = (x - xf, y - yf);
    let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
    let a = hash(xi, yi, seed);
    let b = hash(xi + 1, yi, seed);
    let c = hash(xi, yi + 1, seed);
    let d = hash(xi + 1, yi + 1, seed);
    let top = a + (b - a) * sx;
    let bottom = c + (d - c) * sx;
    top + (bottom - top) * sy
}

struct Lane {
    centre: f32,
    half: f32,
    alpha_period: f32,
    alpha_phase: f32,
    slow_period: f32,
    slow_phase: f32,
    /// How strongly this channel carries the alpha rhythm.
    alpha_gain: f32,
    jitter: f32,
    /// Column the trace left the previous (older) row at.
    last: i32,
    /// Empty when the sheet does not name its channels.
    name: &'static str,
    /// The heart lead: a beat every few rows and no brain rhythm.
    heart: bool,
    /// How much of an eye movement this channel picks up.
    eye: f32,
    /// Which side of the head it sits on: -1 left, 1 right, 0 the middle.
    side: i8,
}

/// A run of spike-and-wave discharges spreading out from one channel.
struct Burst {
    start: i64,
    rows: i64,
    focus: f32,
    spread: f32,
    amp: f32,
    period: f32,
    /// Rows of delay per channel of distance from the focus.
    lag: f32,
    dir: f32,
}

enum Pulse {
    /// An eye movement: a slow bump on the channels nearest the eyes.
    Blink { start: i64, side: Side },
    /// A poke: a damped ring that travels outward across every channel.
    Poke { start: i64 },
}

/// The simulated recording. Call [`Field::next_row`] once per new row.
pub struct Field {
    look: Look,
    cols: usize,
    lanes: Vec<Lane>,
    pitch: f32,
    n: i64,
    rng: Rng,
    seed: u32,
    bursts: Vec<Burst>,
    next_burst: i64,
    pulses: Vec<Pulse>,
    scratch: Vec<(i32, f32)>,
}

impl Field {
    /// A sheet `cols` characters wide.
    pub fn new(cols: usize, seed: u32, look: Look) -> Self {
        let mut rng = Rng(seed | 1);
        let (wide, most) = match look {
            Look::Plain => (30.0, 14),
            Look::Named => (20.0, HEAD.len() + 1),
            Look::Printout => (15.0, 16),
        };
        let count = ((cols as f32 / wide).round() as usize).clamp(2, most);
        let pitch = cols as f32 / count as f32;
        let mid = (count as f32 - 1.0) / 2.0;
        let named = if look == Look::Plain { Vec::new() } else { names(count) };
        let lanes = (0..count)
            .map(|k| {
                let centre = (k as f32 + 0.5) * pitch;
                let from_mid = k as f32 - mid;
                let name = named.get(k).copied().unwrap_or("");
                // Alpha is strongest toward the back of the head: the edges of
                // a plain sheet, the right-hand channels of a named one.
                let (off, eye, side) = if name.is_empty() {
                    let eye = match from_mid.abs() {
                        d if d <= 1.0 => 1.0,
                        d if d <= 2.0 => 0.4,
                        _ => 0.0,
                    };
                    let side = if from_mid < 0.0 { -1 } else { (from_mid > 0.0) as i8 };
                    ((from_mid.abs() / mid.max(1.0)).min(1.0), eye, side)
                } else {
                    let eye = if name.starts_with("Fp") {
                        1.0
                    } else if name.starts_with('F') {
                        0.4
                    } else {
                        0.0
                    };
                    // Odd-numbered electrodes are on the left, even on the right.
                    let side = match name.as_bytes()[name.len() - 1] {
                        d @ b'0'..=b'9' => {
                            if d % 2 == 1 {
                                -1
                            } else {
                                1
                            }
                        }
                        _ => 0,
                    };
                    (k as f32 / (count as f32 - 1.0).max(1.0), eye, side)
                };
                Lane {
                    centre,
                    half: (pitch / 2.0 - 1.5).max(3.0),
                    alpha_period: rng.range(6.4, 8.2),
                    alpha_phase: rng.range(0.0, TAU),
                    slow_period: rng.range(34.0, 58.0),
                    slow_phase: rng.range(0.0, TAU),
                    alpha_gain: 0.45 + 0.55 * off,
                    jitter: 0.0,
                    last: centre.round() as i32,
                    name,
                    heart: name == "ECG",
                    eye,
                    side,
                }
            })
            .collect();
        let first = rng.range(6.0, 16.0) as i64;
        Field {
            look,
            cols,
            lanes,
            pitch,
            n: 0,
            rng,
            seed,
            bursts: Vec::new(),
            next_burst: first,
            pulses: Vec::new(),
            scratch: Vec::new(),
        }
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn lanes(&self) -> usize {
        self.lanes.len()
    }

    /// An eye movement happened now.
    pub fn blink(&mut self, side: Side) {
        self.pulses.push(Pulse::Blink { start: self.n, side });
    }

    /// The pig was poked now.
    pub fn poke(&mut self) {
        self.pulses.push(Pulse::Poke { start: self.n });
    }

    fn schedule(&mut self) {
        if self.n < self.next_burst {
            return;
        }
        let lanes = self.lanes.len() as f32;
        let rows = self.rng.range(24.0, 44.0) as i64;
        let burst = Burst {
            start: self.n,
            rows,
            focus: (self.rng.range(0.0, lanes)).floor(),
            // A burst takes in at most about a third of the channels, so a
            // narrow sheet is never highlighted from edge to edge.
            spread: self.rng.range(0.3, ((lanes - 1.0) / 5.0).clamp(0.45, 2.2)),
            amp: self.rng.range(5.5, 8.0),
            period: self.rng.range(6.0, 7.6),
            lag: self.rng.range(0.0, 3.0),
            dir: if self.rng.unit() < 0.5 { -1.0 } else { 1.0 },
        };
        self.next_burst = self.n + rows + self.rng.range(40.0, 96.0) as i64;
        self.bursts.push(burst);
    }

    /// Trace offset and activity (0..1) for channel `k` at the current row.
    fn sample(&mut self, k: usize) -> (f32, f32) {
        let t = self.n as f32;
        let kf = k as f32;
        let mid = (self.lanes.len() as f32 - 1.0) / 2.0;
        let from_mid = kf - mid;
        let seed = self.seed;

        let wobble = self.rng.unit() - 0.5;
        let lane = &mut self.lanes[k];
        if lane.heart {
            // One beat every nine rows: a spike, its rebound, then a low wave.
            let beat = match self.n.rem_euclid(9) {
                0 => 0.9,
                1 => -0.3,
                5 | 6 => 0.2,
                _ => 0.0,
            };
            return (lane.half * beat + wobble * 0.4, 0.0);
        }
        lane.jitter = lane.jitter * 0.5 + wobble * 1.3;
        let (eye, lane_side) = (lane.eye, lane.side);

        let slow = (t * TAU / lane.slow_period + lane.slow_phase).sin() * 2.1
            + (t * TAU / (lane.slow_period * 2.7) + lane.slow_phase * 1.7).sin() * 1.5;
        // Alpha waxes and wanes in spindles.
        let spindle = noise(t * 0.03, kf * 7.3, seed.wrapping_add(11));
        let spindle = ((spindle - 0.35) * 2.2).clamp(0.0, 1.0);
        let alpha = (t * TAU / lane.alpha_period + lane.alpha_phase).sin() * (0.5 + 3.0 * spindle * lane.alpha_gain);

        let mut s = slow + alpha + lane.jitter;
        let mut act = 0.0f32;

        for b in &self.bursts {
            let d = (kf - b.focus).abs();
            if d > b.spread + 0.5 {
                continue;
            }
            let u = self.n - b.start - (d * b.lag).round() as i64;
            if u < 0 || u >= b.rows {
                continue;
            }
            let uf = u as f32;
            let env =
                ((uf + 1.0) / 4.0).min(1.0) * ((b.rows - u) as f32 / 6.0).min(1.0) * (1.0 - 0.3 * d / (b.spread + 0.5));
            let cycle = uf / b.period;
            let p = cycle - cycle.floor();
            let spike = 1.0 / b.period;
            let wave = if p < spike {
                -1.0
            } else {
                0.62 * (PI * (p - spike) / (1.0 - spike)).sin()
            };
            s = s * (1.0 - 0.7 * env) + b.amp * env * wave * b.dir;
            act = act.max(env);
        }

        for pulse in &self.pulses {
            match *pulse {
                Pulse::Blink { start, side } => {
                    let hit = match side {
                        Side::Both => true,
                        Side::Left => lane_side <= 0,
                        Side::Right => lane_side >= 0,
                    };
                    let u = (self.n - start) as f32;
                    if eye > 0.0 && hit && (0.0..=12.0).contains(&u) {
                        let bump = (-((u - 5.0) / 2.4).powi(2)).exp();
                        let outward = if from_mid < 0.0 { -1.0 } else { 1.0 };
                        s += 8.0 * eye * bump * outward;
                    }
                }
                Pulse::Poke { start } => {
                    let u = (self.n - start) as f32 - from_mid.abs() * 2.5;
                    if (0.0..30.0).contains(&u) {
                        let outward = if from_mid < 0.0 { -1.0 } else { 1.0 };
                        s += 9.0 * (-u / 8.0).exp() * (u * TAU / 6.5).sin() * outward;
                        act = act.max((-u / 7.0).exp());
                    }
                }
            }
        }

        (s, act)
    }

    /// Generate the next (newest) row into `out`, `cols * STRIDE` bytes.
    pub fn next_row(&mut self, out: &mut [u8]) {
        debug_assert_eq!(out.len(), self.cols * STRIDE);
        self.schedule();
        match self.look {
            Look::Printout => self.printout_row(out),
            _ => self.chart_row(out),
        }
        self.n += 1;
        let now = self.n;
        self.bursts
            .retain(|b| now < b.start + b.rows + ((b.spread + 1.0) * b.lag) as i64 + 2);
        self.pulses.retain(|p| match *p {
            Pulse::Blink { start, .. } => now < start + 14,
            Pulse::Poke { start } => now < start + 30 + 40,
        });
    }

    /// One row of the printout. Every channel prints its value, `+23` or
    /// `-07`, at the column the value pushes it to, and the dots of the paper
    /// fill every other column round it. The spikes of a discharge are picked
    /// out in a block.
    fn printout_row(&mut self, out: &mut [u8]) {
        let cols = self.cols;
        for (x, cell) in out.chunks_mut(STRIDE).enumerate() {
            let dot = x % 2 == 0;
            cell.copy_from_slice(&[if dot { glyph::DOT } else { b' ' }, ink::STRONG, 0, 0]);
        }
        let mut put = |at: usize, text: &[u8], style: u8, bold: bool| {
            let hot = style == ink::HOT;
            let face = if hot || bold { glyph::BOLD } else { 0 };
            // A clear column either side, so a value never touches a dot.
            for x in at.saturating_sub(1)..(at + text.len() + 1).min(cols) {
                out[x * STRIDE] = b' ';
            }
            for (i, &ch) in text.iter().enumerate() {
                let o = (at + i) * STRIDE;
                out[o] = ch | face;
                out[o + 1] = style;
                out[o + 2] = if hot { block::FULL } else { 0 };
            }
            if hot {
                if at > 0 {
                    out[(at - 1) * STRIDE + 2] |= block::RIGHT;
                }
                if at + text.len() < cols {
                    out[(at + text.len()) * STRIDE + 2] |= block::LEFT;
                }
            }
        };
        let naming = self.n % NAME_EVERY == 0;
        for k in 0..self.lanes.len() {
            let (s, act) = self.sample(k);
            let lane = &self.lanes[k];
            if naming {
                let name = lane.name.as_bytes();
                let at = (lane.centre - name.len() as f32 / 2.0).round().max(0.0) as usize;
                if at + name.len() <= cols {
                    put(at, name, ink::STRONG, true);
                }
                continue;
            }
            // The heart lead already swings across its lane; the brain
            // channels are scaled to the narrower lanes of the printout.
            let off = if lane.heart { s } else { s * lane.half / 10.0 };
            let uv = ((off / lane.half * 48.0).round() as i32).clamp(-99, 99);
            let (sign, size) = (if uv < 0 { b'-' } else { b'+' }, uv.unsigned_abs() as u8);
            let text = [sign, b'0' + size / 10, b'0' + size % 10];
            let lo = ((lane.centre - lane.half).ceil() as i32).max(0);
            let hi = ((lane.centre + lane.half).floor() as i32).min(cols as i32 - 1) - 2;
            let at = ((lane.centre + off).round() as i32 - 1).clamp(lo, hi.max(lo)) as usize;
            let style = if act > 0.25 && uv.abs() > 26 { ink::HOT } else { ink::STRONG };
            if at + 3 <= cols {
                put(at, &text, style, false);
            }
        }
    }

    /// One row of the table of numbers with the traces drawn through it.
    fn chart_row(&mut self, out: &mut [u8]) {
        // Where every trace sits on this row, and how active its channel is.
        let mut state = core::mem::take(&mut self.scratch);
        state.clear();
        for k in 0..self.lanes.len() {
            let (s, act) = self.sample(k);
            let lane = &self.lanes[k];
            let lo = (lane.centre - lane.half).ceil() as i32;
            let hi = (lane.centre + lane.half).floor() as i32;
            let pos = ((lane.centre + s).round() as i32).clamp(lo.max(0), hi.min(self.cols as i32 - 1));
            state.push((pos, act));
        }

        // The numbers.
        let cells = self.cols.div_ceil(CELL);
        let t = self.n as f32;
        for j in 0..cells {
            let x0 = j * CELL;
            let xc = x0 as f32 + 1.5;
            let k = ((xc / self.pitch) as usize).min(self.lanes.len() - 1);
            let (pos, act) = state[k];
            let dist = (xc - pos as f32).abs();
            let fine = noise(j as f32 * 0.23, t * 0.11, self.seed);
            let blob = noise(j as f32 * 0.11 + 40.0, t * 0.045 + 7.0, self.seed.wrapping_add(3));

            // Near an active trace the numbers go bold, and patches of them
            // drop under 1.00 and get a highlight block.
            let reach = act * (3.5 + 6.0 * blob);
            let (value, style) = if act > 0.15 && dist < reach && fine > 0.36 {
                (0.62 + 0.37 * (dist / reach) * (0.6 + 0.4 * fine), ink::HOT)
            } else if act > 0.1 && dist < reach + 4.0 + 3.0 * fine {
                (1.0 + 0.22 * (dist / (reach + 4.0 + 3.0 * fine)), ink::STRONG)
            } else if blob < 0.17 {
                // Quiet patches of bold numbers, with the odd low one picked out.
                if fine > 0.66 {
                    (0.7 + 0.29 * (blob / 0.17), ink::HOT)
                } else {
                    (1.0 + 0.22 * (blob / 0.17), ink::STRONG)
                }
            } else {
                (1.23 + 1.05 * fine, ink::FAINT)
            };

            let v = ((value * 100.0).round() as u32).min(999);
            let text = [
                b'0' + (v / 100) as u8,
                b'.',
                b'0' + (v / 10 % 10) as u8,
                b'0' + (v % 10) as u8,
                b' ',
            ];
            let face = if style == ink::FAINT { 0 } else { glyph::BOLD };
            for (i, &ch) in text.iter().enumerate() {
                let x = x0 + i;
                if x >= self.cols {
                    break;
                }
                let o = x * STRIDE;
                let is_space = ch == b' ';
                out[o] = if is_space { ch } else { ch | face };
                out[o + 1] = style;
                out[o + 2] = match (style == ink::HOT, is_space) {
                    (true, false) => block::FULL,
                    (true, true) => block::LEFT,
                    _ => 0,
                };
                out[o + 3] = 0;
            }
            if style == ink::HOT && x0 > 0 {
                out[(x0 - 1) * STRIDE + 2] |= block::RIGHT;
            }
        }

        // The traces. On this row each one runs from where it is now (top
        // edge) to where it was on the previous, older row (bottom edge).
        for (k, &(pos, _)) in state.iter().enumerate() {
            let from = pos;
            let to = self.lanes[k].last;
            let mut put = |x: i32, g: u8| {
                if x >= 0 && (x as usize) < self.cols {
                    let o = x as usize * STRIDE;
                    out[o] = g;
                    out[o + 1] = ink::TRACE;
                }
            };
            if from == to {
                put(from, glyph::VERT);
            } else if from < to {
                put(from, glyph::UP_RIGHT);
                for x in from + 1..to {
                    put(x, glyph::HORZ);
                }
                put(to, glyph::DOWN_LEFT);
            } else {
                put(from, glyph::UP_LEFT);
                for x in to + 1..from {
                    put(x, glyph::HORZ);
                }
                put(to, glyph::DOWN_RIGHT);
            }
            self.lanes[k].last = pos;
        }

        // A number the trace runs through, or brushes the trailing space of,
        // is cleared: the line always has a clean channel and no half-numbers
        // are left beside it.
        let is_trace = |g: u8| (glyph::VERT..=glyph::DOWN_RIGHT).contains(&g);
        for j in 0..cells {
            let x0 = j * CELL;
            let end = (x0 + CELL - 1).min(self.cols);
            if (x0..(x0 + CELL).min(self.cols)).any(|x| is_trace(out[x * STRIDE])) {
                for x in x0..end {
                    if !is_trace(out[x * STRIDE]) {
                        out[x * STRIDE] = b' ';
                    }
                }
            }
        }

        // Every so often each channel signs its name, in place of the first
        // number of its lane, or of the last one when the trace is in the way.
        if self.look == Look::Named && self.n % NAME_EVERY == 0 {
            for lane in &self.lanes {
                let left = lane.centre - self.pitch / 2.0;
                let first = (left / CELL as f32).ceil() as usize;
                let end = (((left + self.pitch) / CELL as f32).floor() as usize).min(cells);
                let free =
                    |j: usize| (j * CELL..j * CELL + CELL - 1).all(|x| x < self.cols && !is_trace(out[x * STRIDE]));
                let Some(x0) = [first, end.saturating_sub(1)]
                    .into_iter()
                    .find(|&j| j >= first && j < end && free(j))
                    .map(|j| j * CELL)
                else {
                    continue;
                };
                let name = lane.name.as_bytes();
                for i in 0..CELL - 1 {
                    let o = (x0 + i) * STRIDE;
                    out[o] = name.get(i).map_or(b' ', |&ch| ch | glyph::BOLD);
                    out[o + 1] = ink::STRONG;
                    out[o + 2] = 0;
                }
                // A highlight block the number had goes with it.
                if x0 + CELL - 1 < self.cols {
                    out[(x0 + CELL - 1) * STRIDE + 2] &= !block::LEFT;
                }
                if x0 > 0 {
                    out[(x0 - 1) * STRIDE + 2] &= !block::RIGHT;
                }
            }
        }

        self.scratch = state;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(cols: usize, count: usize, seed: u32) -> Vec<Vec<u8>> {
        let mut f = Field::new(cols, seed, Look::Plain);
        (0..count)
            .map(|_| {
                let mut row = vec![0u8; cols * STRIDE];
                f.next_row(&mut row);
                row
            })
            .collect()
    }

    fn is_trace(g: u8) -> bool {
        (glyph::VERT..=glyph::DOWN_RIGHT).contains(&g)
    }

    fn printout(cols: usize, count: usize, seed: u32) -> (usize, Vec<Vec<u8>>) {
        let mut f = Field::new(cols, seed, Look::Printout);
        let lanes = f.lanes();
        let rows = (0..count)
            .map(|_| {
                let mut row = vec![0u8; cols * STRIDE];
                f.next_row(&mut row);
                row
            })
            .collect();
        (lanes, rows)
    }

    /// Every row holds one value a channel, or its name every so often, and
    /// nothing but dots of paper and spaces besides.
    #[test]
    fn a_printout_prints_one_value_a_channel() {
        for cols in [44, 59, 134, 204, 399] {
            let (lanes, all) = printout(cols, 300, 13);
            for (n, row) in all.iter().enumerate() {
                let text: Vec<u8> = row.chunks(STRIDE).map(|c| c[0] & 127).collect();
                let values = text.windows(3).filter(|w| matches!(w[0], b'+' | b'-') && w[1].is_ascii_digit() && w[2].is_ascii_digit()).count();
                if n as i64 % NAME_EVERY == 0 {
                    assert_eq!(values, 0, "row {n} at width {cols}");
                    assert!(text.iter().any(|c| c.is_ascii_alphabetic()), "row {n} names no channel");
                } else {
                    assert_eq!(values, lanes, "row {n} at width {cols}: {}", String::from_utf8_lossy(&text));
                }
                for (x, &g) in text.iter().enumerate() {
                    assert!(
                        g == glyph::DOT || g == b' ' || g == b'+' || g == b'-' || g.is_ascii_alphanumeric(),
                        "glyph {g} at {x}, width {cols}"
                    );
                }
                // A dot never touches a value.
                for x in 1..cols {
                    let (a, b) = (text[x - 1], text[x]);
                    assert!(!(a == glyph::DOT && b != b' ' && b != glyph::DOT), "dot against {b} at {x}");
                    assert!(!(b == glyph::DOT && a != b' ' && a != glyph::DOT), "dot after {a} at {x}");
                }
            }
        }
    }

    #[test]
    fn a_printout_picks_out_spikes_and_pads_their_blocks() {
        let (_, all) = printout(204, 1200, 9);
        let hot = all.iter().filter(|r| r.chunks(STRIDE).any(|c| c[1] == ink::HOT)).count();
        assert!(hot > 10, "too few rows with a spike picked out: {hot}");
        assert!(hot < 600, "spikes picked out almost everywhere: {hot}");
        for row in &all {
            for x in 1..203 {
                let full = |x: usize| row[x * STRIDE + 2] & block::FULL != 0;
                if full(x) && !full(x - 1) {
                    assert!(row[(x - 1) * STRIDE + 2] & block::RIGHT != 0, "left pad missing at {x}");
                }
                if full(x) && !full(x + 1) {
                    assert!(row[(x + 1) * STRIDE + 2] & block::LEFT != 0, "right pad missing at {x}");
                }
            }
        }
    }

    #[test]
    fn every_width_fills_every_character() {
        for cols in [9, 44, 59, 120, 204, 399] {
            for row in rows(cols, 300, 7) {
                for x in 0..cols {
                    let g = row[x * STRIDE];
                    assert!(
                        is_trace(g) || g == b' ' || matches!(g & 127, b'0'..=b'9' | b'.'),
                        "glyph {g} at {x}, width {cols}"
                    );
                }
            }
        }
    }

    /// The line must be continuous: where a trace leaves the bottom of a row
    /// is where it enters the top of the row below (the older one).
    #[test]
    fn traces_join_between_rows() {
        let cols = 204;
        let all = rows(cols, 600, 3);
        let exits_bottom = |g: u8| matches!(g, glyph::VERT | glyph::DOWN_LEFT | glyph::DOWN_RIGHT);
        let enters_top = |g: u8| matches!(g, glyph::VERT | glyph::UP_LEFT | glyph::UP_RIGHT);
        for pair in all.windows(2) {
            // pair[0] is older and sits below pair[1].
            let (below, above) = (&pair[0], &pair[1]);
            for x in 0..cols {
                assert_eq!(
                    exits_bottom(above[x * STRIDE]),
                    enters_top(below[x * STRIDE]),
                    "column {x}"
                );
            }
        }
    }

    #[test]
    fn blocks_are_padded_on_both_sides() {
        let cols = 204;
        for row in rows(cols, 800, 5) {
            for j in 1..cols / CELL {
                let x0 = j * CELL;
                if row[x0 * STRIDE + 2] & block::FULL != 0 {
                    assert!(
                        row[(x0 - 1) * STRIDE + 2] & block::RIGHT != 0,
                        "left pad missing at {x0}"
                    );
                }
            }
        }
    }

    #[test]
    fn bursts_happen_and_end() {
        let all = rows(204, 1200, 9);
        let hot = |row: &Vec<u8>| row.chunks(STRIDE).any(|c| c[1] == ink::HOT);
        let with = all.iter().filter(|r| hot(r)).count();
        assert!(with > 60, "too few highlighted rows: {with}");
        assert!(with < 900, "highlighted almost everywhere: {with}");
    }

    #[test]
    fn a_named_sheet_signs_its_channels_and_keeps_its_traces_whole() {
        for cols in [44, 134, 204] {
            let mut f = Field::new(cols, 11, Look::Named);
            let lanes = f.lanes();
            let all: Vec<Vec<u8>> = (0..NAME_EVERY as usize * 4)
                .map(|_| {
                    let mut row = vec![0u8; cols * STRIDE];
                    f.next_row(&mut row);
                    row
                })
                .collect();
            let letters = |row: &Vec<u8>| {
                row.chunks(STRIDE)
                    .filter(|c| (c[0] & 127).is_ascii_alphabetic())
                    .count()
            };
            for (n, row) in all.iter().enumerate() {
                if n as i64 % NAME_EVERY == 0 {
                    assert!(
                        letters(row) >= lanes,
                        "row {n} names too few of {lanes} channels at width {cols}"
                    );
                } else {
                    assert_eq!(letters(row), 0, "row {n} has letters in it");
                }
            }
            let exits_bottom = |g: u8| matches!(g, glyph::VERT | glyph::DOWN_LEFT | glyph::DOWN_RIGHT);
            let enters_top = |g: u8| matches!(g, glyph::VERT | glyph::UP_LEFT | glyph::UP_RIGHT);
            for pair in all.windows(2) {
                for x in 0..cols {
                    assert_eq!(
                        exits_bottom(pair[1][x * STRIDE]),
                        enters_top(pair[0][x * STRIDE]),
                        "column {x}"
                    );
                }
            }
        }
    }

    #[test]
    fn names_run_front_to_back_without_repeats() {
        for count in 2..=HEAD.len() + 1 {
            let list = names(count);
            assert_eq!(list.len(), count);
            let mut seen = list.clone();
            seen.sort_unstable();
            seen.dedup();
            assert_eq!(seen.len(), count, "{list:?}");
        }
        let five = names(5);
        assert_eq!((five[0], five[3], five[4]), ("Fp1", "O2", "ECG"));
    }

    #[test]
    fn a_blink_bends_the_middle_channels_outward() {
        let cols = 210;
        let trace_cols = |f: &mut Field| -> Vec<Vec<usize>> {
            (0..10)
                .map(|_| {
                    let mut row = vec![0u8; cols * STRIDE];
                    f.next_row(&mut row);
                    (0..cols).filter(|&x| is_trace(row[x * STRIDE])).collect()
                })
                .collect()
        };
        let mut calm = Field::new(cols, 21, Look::Plain);
        let mut blinking = Field::new(cols, 21, Look::Plain);
        for f in [&mut calm, &mut blinking] {
            let mut row = vec![0u8; cols * STRIDE];
            for _ in 0..3 {
                f.next_row(&mut row);
            }
        }
        blinking.blink(Side::Both);
        assert_ne!(trace_cols(&mut calm), trace_cols(&mut blinking));
    }
}
