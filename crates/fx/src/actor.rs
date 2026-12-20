//! What a pig does with its face over time.
//!
//! Pure timing logic: give it the clock, get back a pose. A pig rests with the
//! smile from the original art, opens its eyes now and then to look around
//! (blinking while it does), winks, sniffs, and squeezes its eyes shut when
//! poked. Eye movements are reported so the EEG sheet can show the artifact.

use crate::field::Side;
use pig::{Eye, Pose, Spark};

/// Something the pig did that the recording should react to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cue {
    Blink(Side),
    Poke,
}

/// One drawable frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Frame {
    pub pose: Pose,
    /// Pixels to shift the sprite down: 0 or 1.
    pub bob: u8,
}

struct Peek {
    until: f64,
    blink_at: f64,
    left: bool,
    right: bool,
}

pub struct Actor {
    rng: u32,
    /// Reduced motion: hold the resting pose unless the visitor interacts.
    calm: bool,
    started: bool,
    origin: f64,
    hover: bool,
    peek: Option<Peek>,
    next_peek: f64,
    next_hover_blink: f64,
    blink_until: f64,
    squint_until: f64,
    sniff_from: f64,
    next_sniff: f64,
}

const BLINK_MS: f64 = 130.0;
const NEVER: f64 = f64::INFINITY;

impl Actor {
    pub fn new(seed: u32, calm: bool) -> Self {
        Actor {
            rng: seed | 1,
            calm,
            started: false,
            origin: 0.0,
            hover: false,
            peek: None,
            next_peek: NEVER,
            next_hover_blink: NEVER,
            blink_until: 0.0,
            squint_until: 0.0,
            sniff_from: -NEVER,
            next_sniff: NEVER,
        }
    }

    fn rand(&mut self, lo: f64, hi: f64) -> f64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        lo + (hi - lo) * ((x >> 8) as f64 / 16_777_216.0)
    }

    /// The pointer arrived or left. Arriving opens the eyes.
    pub fn set_hover(&mut self, on: bool, now: f64) -> Option<Cue> {
        if on == self.hover {
            return None;
        }
        self.hover = on;
        if on {
            self.peek = None;
            self.next_hover_blink = now + self.rand(1400.0, 2600.0);
            Some(Cue::Blink(Side::Both))
        } else {
            self.next_hover_blink = NEVER;
            self.next_peek = now + self.rand(3000.0, 6000.0);
            None
        }
    }

    /// The pig was clicked.
    pub fn poke(&mut self, now: f64) -> Cue {
        self.squint_until = now + 720.0;
        self.sniff_from = now + 60.0;
        self.peek = None;
        self.next_peek = now + self.rand(2500.0, 5000.0);
        Cue::Poke
    }

    pub fn tick(&mut self, now: f64) -> (Frame, Option<Cue>) {
        if !self.started {
            self.started = true;
            self.origin = now - self.rand(0.0, 1500.0);
            self.next_peek = now + self.rand(1600.0, 4200.0);
            self.next_sniff = now + self.rand(5000.0, 11000.0);
        }
        let mut cue = None;

        if !self.calm {
            if self.peek.is_none() && !self.hover && now >= self.next_peek && now >= self.squint_until {
                let wink = self.rand(0.0, 1.0) < 0.3;
                let (left, right) = if !wink {
                    (true, true)
                } else if self.rand(0.0, 1.0) < 0.5 {
                    (true, false)
                } else {
                    (false, true)
                };
                let length = if wink {
                    self.rand(700.0, 1100.0)
                } else {
                    self.rand(1700.0, 2900.0)
                };
                let blink_at = if wink {
                    NEVER
                } else {
                    now + length * self.rand(0.4, 0.6)
                };
                self.peek = Some(Peek {
                    until: now + length,
                    blink_at,
                    left,
                    right,
                });
                cue = Some(Cue::Blink(match (left, right) {
                    (true, false) => Side::Left,
                    (false, true) => Side::Right,
                    _ => Side::Both,
                }));
            }
            if let Some(p) = &mut self.peek {
                if now >= p.blink_at {
                    p.blink_at = NEVER;
                    self.blink_until = now + BLINK_MS;
                    cue = Some(Cue::Blink(Side::Both));
                }
                if now >= p.until {
                    self.peek = None;
                    self.next_peek = now + self.rand(4200.0, 9500.0);
                }
            }
            if self.hover && now >= self.next_hover_blink {
                self.blink_until = now + BLINK_MS;
                self.next_hover_blink = now + self.rand(2400.0, 4600.0);
                cue = Some(Cue::Blink(Side::Both));
            }
            if now >= self.next_sniff {
                self.sniff_from = now;
                self.next_sniff = now + self.rand(7000.0, 13000.0);
            }
        }

        let open = |side: fn(&Peek) -> bool| self.hover || self.peek.as_ref().is_some_and(side);
        let mut left = if open(|p| p.left) { Eye::Open } else { Eye::Happy };
        let mut right = if open(|p| p.right) { Eye::Open } else { Eye::Happy };
        if now < self.blink_until {
            if left == Eye::Open {
                left = Eye::Shut;
            }
            if right == Eye::Open {
                right = Eye::Shut;
            }
        }
        if now < self.squint_until {
            left = Eye::Squint;
            right = Eye::Squint;
        }

        // Two quick sniffs.
        let since = now - self.sniff_from;
        let sniff = (0.0..130.0).contains(&since) || (260.0..390.0).contains(&since);

        let (spark, lit, bob) = if self.calm {
            (Spark::Full, 0, 0)
        } else {
            let phase = (now - self.origin).rem_euclid(1500.0);
            // The signal runs across the cap, then leaves as sparks.
            let (spark, lit) = match phase {
                p if p < 150.0 => (Spark::Near, 1),
                p if p < 330.0 => (Spark::Full, 2),
                p if p < 520.0 => (Spark::Full, 4),
                p if p < 780.0 => (Spark::Full, 0),
                p if p < 940.0 => (Spark::Far, 0),
                _ => (Spark::Off, 0),
            };
            let bob = (((now - self.origin) / 560.0) as u64 % 2) as u8;
            (spark, lit, bob)
        };

        (
            Frame {
                pose: Pose {
                    left,
                    right,
                    spark,
                    lit,
                    sniff,
                },
                bob,
            },
            cue,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rests_smiling_and_eventually_looks_around() {
        let mut a = Actor::new(42, false);
        let (first, _) = a.tick(1000.0);
        assert_eq!(first.pose.left, Eye::Happy);
        assert_eq!(first.pose.right, Eye::Happy);
        let mut opened = false;
        let mut shut = false;
        let mut cues = 0;
        let mut t = 1000.0;
        while t < 120_000.0 {
            let (f, cue) = a.tick(t);
            opened |= f.pose.left == Eye::Open || f.pose.right == Eye::Open;
            shut |= f.pose.left == Eye::Shut;
            cues += cue.is_some() as u32;
            t += 16.0;
        }
        assert!(opened && shut && cues > 4);
    }

    #[test]
    fn a_poke_squints_then_recovers() {
        let mut a = Actor::new(7, false);
        a.tick(0.0);
        assert_eq!(a.poke(100.0), Cue::Poke);
        let (f, _) = a.tick(200.0);
        assert_eq!((f.pose.left, f.pose.right), (Eye::Squint, Eye::Squint));
        assert!(f.pose.sniff);
        let (f, _) = a.tick(900.0);
        assert_ne!(f.pose.left, Eye::Squint);
    }

    #[test]
    fn calm_pigs_hold_still_but_still_respond() {
        let mut a = Actor::new(3, true);
        let mut t = 0.0;
        while t < 60_000.0 {
            let (f, cue) = a.tick(t);
            assert_eq!(
                f,
                Frame {
                    pose: Pose::REST,
                    bob: 0
                }
            );
            assert!(cue.is_none());
            t += 50.0;
        }
        a.set_hover(true, t);
        assert_eq!(a.tick(t + 10.0).0.pose.left, Eye::Open);
    }
}
