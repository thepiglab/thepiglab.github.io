//! Pig mode: a herd of text pigs in place of the recording.
//!
//! A hidden extra. The pigs drift down the page as the sheet does. Every few
//! seconds a blink runs down through them, now and then one of them says
//! something, and poking the real pig startles the ones around it.
//!
//! Pure Rust like `field`, and it writes the same four bytes a character.

use crate::field::{block, glyph, hash, ink, STRIDE};

/// Characters in a pig. A pig also fades as one piece, so this is the width
/// of the groups of columns the sheet's mask works in while the herd is out.
pub const WIDE: usize = 10;

/// CSS pixels a second the blink travels down the page.
const BLINK_SPEED: f64 = 170.0;
/// How far the blink would travel in the pause before the next one.
const BLINK_REST: f64 = 900.0;
/// Half the height of the band of pigs with their eyes shut.
const BLINK_BAND: f64 = 30.0;
/// CSS pixels a second a fright spreads from the real pig.
const FRIGHT_SPEED: f64 = 300.0;
/// How deep the ring of startled pigs is.
const FRIGHT_BAND: f64 = 110.0;
/// Seconds a pig goes on talking.
const SAY_FOR: f64 = 1.9;
/// The share of the herd talking at any moment.
const SAY_SHARE: f32 = 0.018;

const EYE: u8 = glyph::DOT;
const CALM: [u8; WIDE] = [b'^', b'(', EYE, b'(', b'o', b'o', b')', EYE, b')', b'^'];
const SHUT: [u8; WIDE] = *b"^(-(oo)-)^";
const STARTLED: [u8; WIDE] = *b"^(O(oo)O)^";
const SAYS: &[u8] = b"oink!";
/// Columns into a pig's place that what it says starts.
const SAYS_AT: usize = 2;

/// What one pig is doing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    Calm,
    Shut,
    Startled,
    Talking,
}

/// Where a row is on the page, in CSS pixels: what a pig needs to tell
/// whether a blink or a fright has reached it.
pub struct Place {
    /// The width of one column.
    pub col: f64,
    /// The middle of the row, down from the top of the sheet.
    pub y: f64,
    /// The height of the sheet.
    pub height: f64,
    /// The middle of the real pig's head, from the sheet's top left corner.
    pub pig: (f64, f64),
}

pub struct Herd {
    cols: usize,
    /// When the real pig was poked, in seconds on the herd's own clock.
    pokes: Vec<f64>,
}

impl Herd {
    pub fn new(cols: usize) -> Self {
        Herd {
            cols,
            pokes: Vec::new(),
        }
    }

    /// Groups of `WIDE` columns across the sheet. A pig fills every other one.
    pub fn groups(&self) -> usize {
        self.cols / WIDE
    }

    /// Columns left blank before the first group, so the herd sits in the
    /// middle of the sheet.
    pub fn lead(&self) -> usize {
        (self.cols % WIDE) / 2
    }

    /// The real pig was poked at `t` seconds.
    pub fn poke(&mut self, t: f64) {
        self.pokes.retain(|&at| t - at < 8.0);
        self.pokes.push(t);
    }

    /// The first group with a pig in it on row `n`, if the row has pigs at
    /// all: they stand on every other row, and each row in the gaps of the last.
    fn first(n: i64) -> Option<usize> {
        (n.rem_euclid(2) == 0).then(|| n.div_euclid(2).rem_euclid(2) as usize)
    }

    /// What the pig in `group` of row `n` is doing at `t` seconds.
    pub fn mood(&self, n: i64, group: usize, at: &Place, t: f64) -> Mood {
        let x = ((self.lead() + group * WIDE) as f64 + WIDE as f64 / 2.0) * at.col;
        let away = ((x - at.pig.0).powi(2) + (at.y - at.pig.1).powi(2)).sqrt();
        let startled = self.pokes.iter().any(|&poke| {
            let past = (t - poke) * FRIGHT_SPEED - away;
            past > 0.0 && past < FRIGHT_BAND
        });
        if startled {
            return Mood::Startled;
        }
        // The blink crosses the sheet from the top, then waits off the page.
        let blink = (t * BLINK_SPEED) % (at.height + BLINK_REST) - 2.0 * BLINK_BAND;
        if (at.y - blink).abs() < BLINK_BAND {
            return Mood::Shut;
        }
        if hash(n as i32, group as i32, (t / SAY_FOR) as u32) < SAY_SHARE {
            return Mood::Talking;
        }
        Mood::Calm
    }

    /// Write row `n` of the herd as it stands at `t` seconds.
    pub fn row(&self, n: i64, at: &Place, t: f64, out: &mut [u8]) {
        out.fill(0);
        let Some(first) = Self::first(n) else {
            return;
        };
        for group in (first..self.groups()).step_by(2) {
            let x0 = self.lead() + group * WIDE;
            let (face, weight) = match self.mood(n, group, at, t) {
                Mood::Calm => (&CALM, 0),
                Mood::Shut => (&SHUT, 0),
                Mood::Startled => (&STARTLED, glyph::BOLD),
                Mood::Talking => {
                    // Only the word shows, on a block like a spike in the recording.
                    let x1 = x0 + SAYS_AT;
                    for (i, &ch) in SAYS.iter().enumerate() {
                        let o = (x1 + i) * STRIDE;
                        out[o] = ch | glyph::BOLD;
                        out[o + 1] = ink::HOT;
                        out[o + 2] = block::FULL;
                    }
                    out[(x1 - 1) * STRIDE + 2] = block::RIGHT;
                    out[(x1 + SAYS.len()) * STRIDE + 2] = block::LEFT;
                    continue;
                }
            };
            for (i, &ch) in face.iter().enumerate() {
                let o = (x0 + i) * STRIDE;
                out[o] = ch | weight;
                out[o + 1] = ink::STRONG;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COLS: usize = 169;

    fn place(y: f64) -> Place {
        Place {
            col: 7.0,
            y,
            height: 700.0,
            pig: (600.0, 300.0),
        }
    }

    /// One row as text, a string for each group of columns.
    fn groups(herd: &Herd, n: i64, y: f64, t: f64) -> Vec<String> {
        let mut row = vec![0u8; COLS * STRIDE];
        herd.row(n, &place(y), t, &mut row);
        let text: Vec<char> = row
            .chunks(STRIDE)
            .map(|c| match c[0] & 127 {
                0 => ' ',
                glyph::DOT => '.',
                g => g as char,
            })
            .collect();
        assert!(text[..herd.lead()].iter().all(|&c| c == ' '));
        text[herd.lead()..].chunks(WIDE).map(|c| c.iter().collect()).collect()
    }

    #[test]
    fn pigs_stand_whole_on_every_other_row_in_the_gaps_of_the_last() {
        let herd = Herd::new(COLS);
        assert_eq!((herd.groups(), herd.lead()), (16, 4));
        for (n, first) in [(0, 0), (2, 1), (4, 0), (-2, 1)] {
            let row = groups(&herd, n, 400.0, 0.0);
            for (g, text) in row.iter().enumerate().take(herd.groups()) {
                if g % 2 == first {
                    assert!(
                        text == "^(.(oo).)^" || text == "  oink!   ",
                        "row {n} group {g}: {text:?}"
                    );
                } else {
                    assert_eq!(text.trim(), "", "row {n} group {g}");
                }
            }
        }
        assert!(groups(&herd, 1, 400.0, 0.0).iter().all(|g| g.trim().is_empty()));
    }

    #[test]
    fn a_blink_runs_down_the_herd() {
        let herd = Herd::new(COLS);
        // The moment the blink is 300 pixels down the sheet.
        let t = (300.0 + 2.0 * BLINK_BAND) / BLINK_SPEED;
        assert_eq!(herd.mood(0, 0, &place(300.0), t), Mood::Shut);
        assert_ne!(herd.mood(0, 0, &place(100.0), t), Mood::Shut);
        assert_ne!(herd.mood(0, 0, &place(500.0), t), Mood::Shut);
        // A second later it has moved on down.
        assert_ne!(herd.mood(0, 0, &place(300.0), t + 1.0), Mood::Shut);
        assert_eq!(herd.mood(0, 0, &place(300.0 + BLINK_SPEED), t + 1.0), Mood::Shut);
        assert!(groups(&herd, 0, 300.0, t).contains(&"^(-(oo)-)^".to_string()));
    }

    #[test]
    fn a_poke_startles_the_nearest_pigs_first() {
        let mut herd = Herd::new(COLS);
        herd.poke(1.0);
        // Group 8 is 23 pixels from the real pig, group 0 well over 500.
        let (near, far) = (8, 0);
        assert_eq!(herd.mood(0, near, &place(300.0), 1.2), Mood::Startled);
        assert_ne!(herd.mood(0, far, &place(300.0), 1.2), Mood::Startled);
        assert_ne!(herd.mood(0, near, &place(300.0), 3.0), Mood::Startled);
        assert_eq!(herd.mood(0, far, &place(300.0), 3.0), Mood::Startled);
        assert!(groups(&herd, 0, 300.0, 1.2).contains(&"^(O(oo)O)^".to_string()));
    }
}
