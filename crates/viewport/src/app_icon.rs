//! The application's icon: the W of the product's mark on a dark tile, shared by the desktop app,
//! packaging and the command line. No application environment variables are read here.

/// The dark tile and the W on it.
const GROUND: [u8; 3] = [0x0f, 0x0f, 0x11];
const INK: [u8; 3] = [0xff, 0x5a, 0x1f];
/// The W on a grid of five by five cells, as `solidcraft_look::brand::MARK` draws it.
const MARK: [&[u8; 5]; 5] = [b"#.#.#", b"#.#.#", b"#.#.#", b".#.#.", b".#.#."];

/// Render the application icon as row-major, straight-alpha RGBA pixels.
///
/// Returns an error unless `size` is in `1..=2048`; the image is `size` pixels square.
pub fn rgba(size: usize) -> Result<Vec<u8>, String> {
    if !(1..=2048).contains(&size) {
        return Err("icon size must be 1..=2048".into());
    }
    let side = size as f32;
    // Whole pixels for the cells, so that the W stays sharp in a small icon.
    let cell = (side / 8.0).round().max(1.0);
    let origin = ((side - 5.0 * cell) / 2.0).floor();
    let radius = side * 6.0 / 32.0;
    let ink = |v: f32| {
        let at = ((v - origin) / cell).floor();
        (0.0..5.0).contains(&at).then_some(at as usize)
    };
    let mut rgba = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            // How far the pixel is past the tile's rounded corner.
            let past = |v: f32| (radius - v).max(v - (side - radius)).max(0.0);
            let cover = (radius - past(px).hypot(past(py)) + 0.5).clamp(0.0, 1.0);
            let on = ink(py).zip(ink(px)).is_some_and(|(row, column)| MARK.get(row).and_then(|r| r.get(column)) == Some(&b'#'));
            let [r, g, b] = if on { INK } else { GROUND };
            rgba.extend_from_slice(&if cover > 0.0 { [r, g, b, (cover * 255.0).round() as u8] } else { [0; 4] });
        }
    }
    Ok(rgba)
}

#[cfg(test)]
mod tests {
    use super::{GROUND, INK};

    #[test]
    fn the_icon_is_the_mark_on_a_rounded_tile_at_every_window_and_package_size() {
        for size in [16, 24, 32, 48, 64, 128, 256, 512] {
            let pixels = super::rgba(size).expect("valid size");
            assert_eq!(pixels.len(), size * size * 4);
            let pixels = pixels.as_chunks::<4>().0;
            assert_eq!(pixels[0][3], 0, "{size}: the corner is clear");
            let count = |c: [u8; 3]| pixels.iter().filter(|p| p[3] == 255 && p[..3] == c).count();
            // 13 of the grid's 25 cells are the W.
            let cell = (size as f32 / 8.0).round() as usize;
            assert_eq!(count(INK), 13 * cell * cell, "{size}");
            assert!(count(GROUND) > count(INK), "{size}");
        }
        assert!(super::rgba(0).is_err());
        assert!(super::rgba(2049).is_err());
    }
}
