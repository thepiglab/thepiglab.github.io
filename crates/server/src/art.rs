//! Pictures the server makes for itself: the pig as PNGs, and stretches of the
//! EEG sheet as plain HTML for places that have no script running.

use fx::field::{glyph, ink, Field, STRIDE};
use pig::{Palette, Pose};

fn encode(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Best);
        let mut writer = encoder.write_header().expect("png header");
        writer.write_image_data(rgba).expect("png data");
    }
    out
}

/// The pig at its native 82 x 86, for the browser to scale up with crisp pixels.
pub fn sprite(palette: &Palette) -> Vec<u8> {
    let mut rgba = vec![0u8; pig::W * pig::H * 4];
    pig::paint(&Pose::REST, palette, &mut rgba);
    encode(pig::W as u32, pig::H as u32, &rgba)
}

/// The pig centred on a canvas, scaled by a whole number. `background` is
/// `0xRRGGBB`, or `None` for transparent.
pub fn poster(palette: &Palette, width: usize, height: usize, scale: usize, background: Option<u32>) -> Vec<u8> {
    let mut sprite = vec![0u8; pig::W * pig::H * 4];
    pig::paint(&Pose::REST, palette, &mut sprite);

    let mut rgba = vec![0u8; width * height * 4];
    if let Some(bg) = background {
        for px in rgba.as_chunks_mut::<4>().0 {
            *px = [(bg >> 16) as u8, (bg >> 8) as u8, bg as u8, 255];
        }
    }
    let (pw, ph) = (pig::W * scale, pig::H * scale);
    let (left, top) = (width.saturating_sub(pw) / 2, height.saturating_sub(ph) / 2);
    for y in 0..ph.min(height) {
        for x in 0..pw.min(width) {
            let s = ((y / scale) * pig::W + x / scale) * 4;
            if sprite[s + 3] != 0 {
                let d = ((top + y) * width + left + x) * 4;
                rgba[d..d + 4].copy_from_slice(&sprite[s..s + 4]);
            }
        }
    }
    encode(width as u32, height as u32, &rgba)
}

/// A still stretch of the EEG sheet as HTML: `<b>` for strong numbers,
/// `<mark>` for highlighted ones, `<i>` for the trace. Meant for a `<pre>`.
pub fn sheet(cols: usize, rows: usize, seed: u32) -> String {
    let mut field = Field::new(cols, seed, fx::field::Look::Plain);
    let mut row = vec![0u8; cols * STRIDE];
    let mut lines = Vec::with_capacity(rows);
    for _ in 0..rows {
        field.next_row(&mut row);
        let mut line = String::with_capacity(cols * 2);
        let mut open = "";
        for cell in row.as_chunks::<STRIDE>().0 {
            let ch = match cell[0] {
                glyph::VERT => '│',
                glyph::HORZ => '─',
                glyph::UP_RIGHT => '╰',
                glyph::DOWN_LEFT => '╮',
                glyph::UP_LEFT => '╯',
                glyph::DOWN_RIGHT => '╭',
                glyph::DOT => '·',
                other => (other & 127) as char,
            };
            let tag = match cell[1] {
                _ if ch == ' ' => "",
                ink::STRONG => "b",
                ink::HOT => "mark",
                ink::TRACE => "i",
                _ => "",
            };
            if tag != open {
                if !open.is_empty() {
                    line.push_str("</");
                    line.push_str(open);
                    line.push('>');
                }
                if !tag.is_empty() {
                    line.push('<');
                    line.push_str(tag);
                    line.push('>');
                }
                open = tag;
            }
            line.push(ch);
        }
        if !open.is_empty() {
            line.push_str("</");
            line.push_str(open);
            line.push('>');
        }
        lines.push(line);
    }
    // Newest row first, as on the live sheet.
    lines.reverse();
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pngs_have_the_right_header_and_size() {
        let png = sprite(&pig::POSTER);
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(u32::from_be_bytes(png[16..20].try_into().unwrap()), pig::W as u32);
        assert_eq!(u32::from_be_bytes(png[20..24].try_into().unwrap()), pig::H as u32);
        let icon = poster(&pig::POSTER, 192, 192, 2, None);
        assert_eq!(u32::from_be_bytes(icon[16..20].try_into().unwrap()), 192);
    }

    #[test]
    fn sheet_html_is_balanced_and_the_right_shape() {
        let html = sheet(59, 20, 5);
        assert_eq!(html.lines().count(), 20);
        for tag in ["b", "mark", "i"] {
            assert_eq!(
                html.matches(&format!("<{tag}>")).count(),
                html.matches(&format!("</{tag}>")).count()
            );
        }
        // Stripped of tags, every line is exactly as wide as asked.
        for line in html.lines() {
            let mut text = String::new();
            let mut inside = false;
            for c in line.chars() {
                match c {
                    '<' => inside = true,
                    '>' => inside = false,
                    c if !inside => text.push(c),
                    _ => {}
                }
            }
            assert_eq!(text.chars().count(), 59);
        }
    }
}
