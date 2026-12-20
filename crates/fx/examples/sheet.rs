//! Print a stretch of the EEG sheet to the terminal:
//! `cargo run -p fx --example sheet [cols] [rows] [plain|named]` (the printout when left out).
use fx::field::{glyph, ink, Field, Look, STRIDE};

fn main() {
    let mut args = std::env::args().skip(1);
    let cols: usize = args.next().and_then(|a| a.parse().ok()).unwrap_or(149);
    let count: usize = args.next().and_then(|a| a.parse().ok()).unwrap_or(48);
    let look = match args.next().as_deref() {
        Some("plain") => Look::Plain,
        Some("named") => Look::Named,
        _ => Look::Printout,
    };
    let mut field = Field::new(cols, 20261205, look);
    let mut rows = Vec::new();
    for i in 0..count {
        if i == count / 2 {
            field.blink(fx::field::Side::Both);
        }
        let mut row = vec![0u8; cols * STRIDE];
        field.next_row(&mut row);
        rows.push(row);
    }
    // Newest row is at the top of the page.
    for row in rows.iter().rev() {
        let mut line = String::new();
        for c in row.chunks(STRIDE) {
            let ch = match c[0] {
                glyph::VERT => '│',
                glyph::HORZ => '─',
                glyph::UP_RIGHT => '╰',
                glyph::DOWN_LEFT => '╮',
                glyph::UP_LEFT => '╯',
                glyph::DOWN_RIGHT => '╭',
                glyph::DOT => '·',
                g => (g & 127) as char,
            };
            let ch = match (c[1], ch) {
                (ink::FAINT, d) if d.is_ascii_digit() || d == '.' => '·',
                (ink::HOT, ' ') => ' ',
                (_, d) => d,
            };
            line.push(ch);
        }
        println!("{line}");
    }
}
