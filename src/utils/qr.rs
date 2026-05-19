use qrcode::{EcLevel, QrCode};

/// Render a QR code for `text` as a vector of terminal-ready lines.
/// Uses Unicode half-block characters so two QR rows fit into one terminal row.
pub fn render_qr_lines(text: &str) -> Vec<String> {
    let code = match QrCode::with_error_correction_level(text.as_bytes(), EcLevel::L) {
        Ok(c) => c,
        Err(_) => return vec!["[QR generation failed]".to_string()],
    };

    let width = code.width();
    let modules: Vec<Vec<bool>> = (0..width)
        .map(|y| {
            (0..width)
                .map(|x| code[(x, y)] == qrcode::Color::Dark)
                .collect()
        })
        .collect();

    let mut lines = Vec::new();
    let mut y = 0;
    while y < width {
        let mut line = String::new();
        for x in 0..width {
            let top = modules[y][x];
            let bottom = if y + 1 < width { modules[y + 1][x] } else { false };
            line.push(match (top, bottom) {
                (true, true) => '\u{2588}',  // █ full block
                (true, false) => '\u{2580}', // ▀ upper half
                (false, true) => '\u{2584}', // ▄ lower half
                (false, false) => ' ',
            });
        }
        lines.push(line);
        y += 2;
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qr_renders() {
        let lines = render_qr_lines("http://example.local");
        assert!(!lines.is_empty());
        assert!(lines[0].len() > 8);
    }
}
