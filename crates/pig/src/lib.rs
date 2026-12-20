//! The PIG Lab mascot.
//!
//! The pig is stored once, as an 82 x 86 grid of palette indices, and posed
//! procedurally (eyes, cap gems, sparks, snout). The server paints it into
//! PNGs for first paint and the favicon; the browser module paints the same
//! pixels into canvases and animates them.

#![no_std]

mod art;
use art::ART;

/// Sprite width in logical pixels.
pub const W: usize = 82;
/// Sprite height in logical pixels.
pub const H: usize = 86;

// Palette slots.
pub const CLEAR: u8 = 0;
pub const BODY: u8 = 1;
pub const LINE: u8 = 2;
pub const GEM: u8 = 3;
pub const SHINE: u8 = 4;
pub const SPARK: u8 = 5;
pub const CAP: u8 = 6;
pub const GEM_LIT: u8 = 7;
pub const EYE_SHINE: u8 = 8;
pub const SLOTS: usize = 9;

/// What one eye is doing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Eye {
    /// The smiling arc from the original art.
    Happy,
    /// Round and open, with a highlight.
    Open,
    /// A flat line: mid-blink.
    Shut,
    /// A chevron: squeezed shut with joy.
    Squint,
}

/// Which parts of the three sparks above the cap are showing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Spark {
    Full,
    Near,
    Far,
    Off,
}

/// A full description of one frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pose {
    pub left: Eye,
    pub right: Eye,
    pub spark: Spark,
    /// Bit 0 left gem, bit 1 centre gem, bit 2 right gem.
    pub lit: u8,
    /// Snout lifted two pixels.
    pub sniff: bool,
}

impl Pose {
    /// The pose of the original artwork.
    pub const REST: Pose = Pose {
        left: Eye::Happy,
        right: Eye::Happy,
        spark: Spark::Full,
        lit: 0,
        sniff: false,
    };
}

/// Colours for each palette slot as 0xRRGGBB. Slot 0 is always transparent.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub name: &'static str,
    pub rgb: [u32; SLOTS],
}

/// The colours of the original artwork.
pub const CLASSIC: Palette = Palette {
    name: "classic",
    rgb: [
        0, 0xffaecc, 0x1f0c25, 0xd8bafa, 0xffffff, 0xb768e2, 0xffffff, 0xffffff, 0xffffff,
    ],
};

/// Warmed to sit on the site's salmon page: blush body, clay-blue gems, coral sparks.
pub const POSTER: Palette = Palette {
    name: "poster",
    rgb: [
        0, 0xf9cfc8, 0x26130f, 0x9fb0c6, 0xffffff, 0xb5443b, 0xfff5ea, 0xffffff, 0xffffff,
    ],
};

/// Gold gems.
pub const OCHRE: Palette = Palette {
    name: "ochre",
    rgb: [
        0, 0xf9cfc8, 0x26130f, 0xe2a44e, 0xfff3d6, 0xc9822f, 0xfff5ea, 0xfff3d6, 0xffffff,
    ],
};

/// Coral gems.
pub const CORAL: Palette = Palette {
    name: "coral",
    rgb: [
        0, 0xf9cfc8, 0x26130f, 0xd9695f, 0xffe1dc, 0xa8372f, 0xfff5ea, 0xffe1dc, 0xffffff,
    ],
};

/// The original lilac gems on the warm body.
pub const LILAC: Palette = Palette {
    name: "lilac",
    rgb: [
        0, 0xf9cfc8, 0x26130f, 0xcdb0f2, 0xffffff, 0x9a5fd0, 0xfff5ea, 0xffffff, 0xffffff,
    ],
};

/// Sage gems.
pub const SAGE: Palette = Palette {
    name: "sage",
    rgb: [
        0, 0xf9cfc8, 0x26130f, 0x9fb88f, 0xf2fae9, 0x5f7f55, 0xfff5ea, 0xf2fae9, 0xffffff,
    ],
};

pub const PALETTES: [Palette; 6] = [CLASSIC, POSTER, OCHRE, CORAL, LILAC, SAGE];

/// Look a palette up by name, falling back to [`POSTER`].
pub fn palette(name: &str) -> Palette {
    let mut i = 0;
    while i < PALETTES.len() {
        if PALETTES[i].name == name {
            return PALETTES[i];
        }
        i += 1;
    }
    POSTER
}

// Eye geometry: each eye lives in a 13 x 7 box. The art is mirror-symmetric.
const EYE_Y: usize = 48;
const EYE_H: usize = 7;
const EYE_W: usize = 13;
const EYE_LX: usize = 21;
const EYE_RX: usize = 48;

const EYE_OPEN: [&[u8; EYE_W]; EYE_H] = [
    b"####PPPPP####",
    b"###PPPPPPP###",
    b"###PEEPPPP###",
    b"###PEEPPPP###",
    b"###PPPPPPP###",
    b"###PPPPPPP###",
    b"####PPPPP####",
];

const EYE_SHUT: [&[u8; EYE_W]; EYE_H] = [
    b"#############",
    b"#############",
    b"#############",
    b"#PPPPPPPPPPP#",
    b"#PPPPPPPPPPP#",
    b"#############",
    b"#############",
];

// Drawn for the left eye (pointing right); mirrored for the right.
const EYE_SQUINT: [&[u8; EYE_W]; EYE_H] = [
    b"##PPP########",
    b"###PPPP######",
    b"#####PPPP####",
    b"#######PPPP##",
    b"#####PPPP####",
    b"###PPPP######",
    b"##PPP########",
];

// The snout sits in this box and can lift by two pixels.
const SNOUT_X: core::ops::RangeInclusive<usize> = 28..=53;
const SNOUT_Y0: usize = 56;
const SNOUT_Y1: usize = 75;
const SNIFF: usize = 2;

fn slot(c: u8) -> u8 {
    match c {
        b'#' => BODY,
        b'P' => LINE,
        b'W' => GEM,
        b'V' => SHINE,
        b'L' => SPARK,
        b'C' => CAP,
        b'E' => EYE_SHINE,
        _ => CLEAR,
    }
}

fn eye_pixel(eye: Eye, dx: usize, dy: usize, mirror: bool) -> Option<u8> {
    let patch = match eye {
        Eye::Happy => return None,
        Eye::Open => &EYE_OPEN,
        Eye::Shut => &EYE_SHUT,
        Eye::Squint => &EYE_SQUINT,
    };
    // Only the chevron is handed; the open eye keeps its highlight top-left on both sides.
    let x = if mirror && eye == Eye::Squint {
        EYE_W - 1 - dx
    } else {
        dx
    };
    Some(patch[dy][x])
}

/// The palette slot at one pixel of a posed pig.
pub fn index_at(pose: &Pose, x: usize, y: usize) -> u8 {
    let mut c = ART[y][x];

    if pose.sniff && SNOUT_X.contains(&x) && (SNOUT_Y0..=SNOUT_Y1).contains(&y) {
        c = if y + SNIFF <= SNOUT_Y1 { ART[y + SNIFF][x] } else { b'#' };
    }

    if (EYE_Y..EYE_Y + EYE_H).contains(&y) {
        let dy = y - EYE_Y;
        if (EYE_LX..EYE_LX + EYE_W).contains(&x) {
            if let Some(p) = eye_pixel(pose.left, x - EYE_LX, dy, false) {
                c = p;
            }
        } else if (EYE_RX..EYE_RX + EYE_W).contains(&x) {
            if let Some(p) = eye_pixel(pose.right, x - EYE_RX, dy, true) {
                c = p;
            }
        }
    }

    match c {
        b'L' => {
            // The centre spark is a vertical bar; the side sparks run diagonally,
            // with their far ends at the top.
            let centre = (39..=42).contains(&x);
            let show = match pose.spark {
                Spark::Full => true,
                Spark::Off => false,
                Spark::Near => {
                    if centre {
                        y >= 4
                    } else {
                        y >= 7
                    }
                }
                Spark::Far => {
                    if centre {
                        y <= 3
                    } else {
                        y <= 6
                    }
                }
            };
            if show {
                SPARK
            } else {
                CLEAR
            }
        }
        b'W' => {
            let bit = if x < 32 {
                1
            } else if x < 50 {
                2
            } else {
                4
            };
            if pose.lit & bit != 0 {
                GEM_LIT
            } else {
                GEM
            }
        }
        other => slot(other),
    }
}

/// Paint a posed pig as RGBA8 into `out`, which must hold `W * H * 4` bytes.
pub fn paint(pose: &Pose, pal: &Palette, out: &mut [u8]) {
    let mut i = 0;
    let mut y = 0;
    while y < H {
        let mut x = 0;
        while x < W {
            let s = index_at(pose, x, y);
            if s == CLEAR {
                out[i] = 0;
                out[i + 1] = 0;
                out[i + 2] = 0;
                out[i + 3] = 0;
            } else {
                let rgb = pal.rgb[s as usize];
                out[i] = (rgb >> 16) as u8;
                out[i + 1] = (rgb >> 8) as u8;
                out[i + 2] = rgb as u8;
                out[i + 3] = 255;
            }
            i += 4;
            x += 1;
        }
        y += 1;
    }
}

/// True where the pig itself has ink: the head, the cap and its gems.
pub fn solid(x: usize, y: usize) -> bool {
    !matches!(ART[y][x], b'.' | b'L')
}

/// True where one of the sparks above the cap shows when the pig is poked.
pub fn spark(x: usize, y: usize) -> bool {
    ART[y][x] == b'L'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rest_pose_matches_art() {
        for (y, row) in ART.iter().enumerate() {
            for (x, &cell) in row.iter().enumerate() {
                assert_eq!(index_at(&Pose::REST, x, y), slot(cell), "pixel {x},{y}");
            }
        }
    }

    #[test]
    fn eye_boxes_only_cover_body_and_outline() {
        for (y, row) in ART.iter().enumerate().skip(EYE_Y).take(EYE_H) {
            for x in (EYE_LX..EYE_LX + EYE_W).chain(EYE_RX..EYE_RX + EYE_W) {
                assert!(matches!(row[x], b'#' | b'P'), "pixel {x},{y}");
            }
        }
    }

    #[test]
    fn art_is_mirror_symmetric_around_the_eyes() {
        for row in ART.iter().skip(EYE_Y).take(EYE_H) {
            for dx in 0..EYE_W {
                assert_eq!(row[EYE_LX + dx], row[EYE_RX + EYE_W - 1 - dx]);
            }
        }
    }

    #[test]
    fn sniff_leaves_pixels_outside_the_snout_alone() {
        let pose = Pose {
            sniff: true,
            ..Pose::REST
        };
        for y in 0..H {
            for x in 0..W {
                let inside = SNOUT_X.contains(&x) && (SNOUT_Y0..=SNOUT_Y1).contains(&y);
                if !inside {
                    assert_eq!(index_at(&pose, x, y), index_at(&Pose::REST, x, y));
                }
            }
        }
        // The rows the lifted snout moves into were plain body.
        for row in ART.iter().skip(SNOUT_Y0).take(SNIFF) {
            for x in SNOUT_X {
                assert_eq!(row[x], b'#');
            }
        }
    }

    #[test]
    fn spark_off_removes_every_spark_pixel() {
        let pose = Pose {
            spark: Spark::Off,
            ..Pose::REST
        };
        for y in 0..H {
            for x in 0..W {
                assert_ne!(index_at(&pose, x, y), SPARK);
            }
        }
    }
}
