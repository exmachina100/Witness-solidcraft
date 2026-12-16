//! The icon inside the Windows program: one uncompressed bitmap per size, each with its
//! transparency mask, which is what the resource compiler and old Windows versions read.
use super::app_icon;

const SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];
const HEADER: u32 = 40;

/// One image: the bitmap header, the pixels from the bottom row up as BGRA, then one bit per pixel
/// that is set where the image is clear, each row filled up to four bytes.
fn bitmap(side: u32) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let width = usize::try_from(side)?;
    let pixels = app_icon::rgba(width)?;
    let mut data = Vec::new();
    // The height counts the colour rows and the mask rows.
    for field in [HEADER, side, side * 2, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
        data.extend(field.to_le_bytes());
    }
    let rows = || pixels.chunks_exact(width * 4).rev();
    for pixel in rows().flat_map(|row| row.as_chunks::<4>().0) {
        let [r, g, b, a] = *pixel;
        data.extend([b, g, r, a]);
    }
    for row in rows() {
        for word in row.as_chunks::<4>().0.chunks(32) {
            let bits = word.iter().enumerate().filter(|(_, p)| p[3] == 0).fold(0u32, |bits, (at, _)| bits | 1 << (31 - at));
            data.extend(bits.to_be_bytes());
        }
    }
    Ok(data)
}

pub fn encode() -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let images = SIZES.iter().map(|&side| Ok((side, bitmap(side)?))).collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;
    let mut file: Vec<u8> = [0u16, 1, u16::try_from(images.len())?].iter().flat_map(|v| v.to_le_bytes()).collect();
    let mut start = file.len() + 16 * images.len();
    for (side, data) in &images {
        // A side of 256 is written as 0: the field is one byte.
        let side = u8::try_from(*side).unwrap_or(0);
        file.extend([side, side, 0, 0, 1, 0, 32, 0]);
        file.extend(u32::try_from(data.len())?.to_le_bytes());
        file.extend(u32::try_from(start)?.to_le_bytes());
        start += data.len();
    }
    file.extend(images.into_iter().flat_map(|(_, data)| data));
    Ok(file)
}
