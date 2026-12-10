use clipora_core::{Frame, Rect};
use std::{error::Error, fmt};

pub const MAX_DIMENSION: u32 = 16_384;
pub const MAX_PIXELS: u64 = 64_000_000;
pub const MAX_RGBA_BYTES: usize = 256 * 1024 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum DibError { Truncated, Unsupported(&'static str), TooLarge, Inconsistent }
impl fmt::Display for DibError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { Self::Truncated => f.write_str("truncated image"), Self::Unsupported(s) => write!(f, "unsupported image: {s}"), Self::TooLarge => f.write_str("image exceeds limits"), Self::Inconsistent => f.write_str("inconsistent image") }
    }
}
impl Error for DibError {}

fn le32(b: &[u8], offset: usize) -> Result<u32, DibError> {
    Ok(u32::from_le_bytes(b.get(offset..offset + 4).ok_or(DibError::Truncated)?.try_into().unwrap()))
}
fn dimensions(width: u32, height: u32) -> Result<usize, DibError> {
    if width == 0 || height == 0 { return Err(DibError::Inconsistent); }
    let pixels = u64::from(width) * u64::from(height);
    if width > MAX_DIMENSION || height > MAX_DIMENSION || pixels > MAX_PIXELS || pixels * 4 > MAX_RGBA_BYTES as u64 { return Err(DibError::TooLarge); }
    usize::try_from(pixels * 4).map_err(|_| DibError::TooLarge)
}
fn channel(value: u32, mask: u32) -> u8 {
    let n = (value & mask) >> mask.trailing_zeros();
    let max = mask >> mask.trailing_zeros();
    ((u64::from(n) * 255 + u64::from(max) / 2) / u64::from(max)) as u8
}

pub fn decode_dib(bytes: &[u8]) -> Result<Frame, DibError> {
    let header = le32(bytes, 0)? as usize;
    if ![40, 108, 124].contains(&header) { return Err(DibError::Unsupported("DIB header")); }
    if bytes.len() < header { return Err(DibError::Truncated); }
    let width = le32(bytes, 4)? as i32;
    let signed_height = le32(bytes, 8)? as i32;
    if width <= 0 || signed_height == 0 { return Err(DibError::Inconsistent); }
    let height = signed_height.unsigned_abs();
    let output_len = dimensions(width as u32, height)?;
    let planes = u16::from_le_bytes(bytes[12..14].try_into().unwrap());
    let bits = u16::from_le_bytes(bytes[14..16].try_into().unwrap());
    let compression = le32(bytes, 16)?;
    if planes != 1 { return Err(DibError::Inconsistent); }
    if ![24, 32].contains(&bits) || ![0, 3].contains(&compression) { return Err(DibError::Unsupported("DIB encoding")); }
    let mut offset = header;
    let mut masks = [0xff0000, 0xff00, 0xff, 0];
    if compression == 3 {
        if header == 40 { offset = offset.checked_add(12).ok_or(DibError::TooLarge)?; }
        for (i, mask) in masks[..3].iter_mut().enumerate() { *mask = le32(bytes, 40 + i * 4)?; }
        if header >= 108 { masks[3] = le32(bytes, 52)?; }
    } else if header >= 108 {
        masks[3] = le32(bytes, 52)?;
    }
    if compression == 3 || masks[3] != 0 {
        let mut used = 0u32;
        for (i, &mask) in masks.iter().enumerate() {
            if mask == 0 { if i < 3 { return Err(DibError::Inconsistent); } continue; }
            let shifted = mask >> mask.trailing_zeros();
            if shifted & shifted.wrapping_add(1) != 0 || used & mask != 0 || (bits == 24 && mask & 0xff000000 != 0) { return Err(DibError::Inconsistent); }
            used |= mask;
        }
    }
    let stride = (width as usize).checked_mul(bits as usize).and_then(|n| n.checked_add(31)).map(|n| (n / 32) * 4).ok_or(DibError::TooLarge)?;
    let pixel_len = stride.checked_mul(height as usize).ok_or(DibError::TooLarge)?;
    let declared = le32(bytes, 20)? as usize;
    if declared != 0 && declared < pixel_len { return Err(DibError::Inconsistent); }
    let end = offset.checked_add(pixel_len).ok_or(DibError::TooLarge)?;
    let declared_end = offset.checked_add(declared).ok_or(DibError::TooLarge)?;
    if bytes.len() < end || bytes.len() < declared_end { return Err(DibError::Truncated); }
    let opaque = bits == 32 && compression == 0 && masks[3] == 0 && (0..height as usize).all(|y| (0..width as usize).all(|x| bytes[offset + y * stride + x * 4 + 3] == 0));
    let mut rgba = Vec::with_capacity(output_len);
    for y in 0..height as usize {
        let row = if signed_height < 0 { y } else { height as usize - 1 - y };
        for x in 0..width as usize {
            let pos = offset + row * stride + x * (bits as usize / 8);
            let value = u32::from(bytes[pos]) | (u32::from(bytes[pos+1]) << 8) | (u32::from(bytes[pos+2]) << 16) | if bits == 32 { u32::from(bytes[pos+3]) << 24 } else { 0 };
            let alpha = if masks[3] != 0 { channel(value, masks[3]) } else if bits == 32 && compression == 0 && !opaque { bytes[pos+3] } else { 255 };
            rgba.extend_from_slice(&[channel(value, masks[0]), channel(value, masks[1]), channel(value, masks[2]), alpha]);
        }
    }
    Ok(Frame { bounds: Rect { x: 0, y: 0, width: width as u32, height }, rgba })
}

pub fn decode_png(bytes: &[u8]) -> Result<Frame, DibError> {
    if bytes.len() < 24 { return Err(DibError::Truncated); }
    if &bytes[..8] != b"\x89PNG\r\n\x1a\n" || &bytes[8..16] != b"\0\0\0\rIHDR" { return Err(DibError::Inconsistent); }
    let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    dimensions(width, height)?;
    let image = image::load_from_memory_with_format(bytes, image::ImageFormat::Png).map_err(|_| DibError::Inconsistent)?.into_rgba8();
    if image.width() != width || image.height() != height { return Err(DibError::Inconsistent); }
    Ok(Frame { bounds: Rect { x: 0, y: 0, width, height }, rgba: image.into_raw() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::ImageEncoder;

    fn dib(width: i32, height: i32, bits: u16, compression: u32, header: usize, pixels: &[u8]) -> Vec<u8> {
        let mut b = vec![0; header];
        b[0..4].copy_from_slice(&(header as u32).to_le_bytes());
        b[4..8].copy_from_slice(&width.to_le_bytes());
        b[8..12].copy_from_slice(&height.to_le_bytes());
        b[12..14].copy_from_slice(&1u16.to_le_bytes());
        b[14..16].copy_from_slice(&bits.to_le_bytes());
        b[16..20].copy_from_slice(&compression.to_le_bytes());
        b.extend_from_slice(pixels); b
    }
    #[test]
    fn bottom_up_24_padding() {
        let b = dib(1, 2, 24, 0, 40, &[3,2,1,0, 6,5,4,0]);
        assert_eq!(decode_dib(&b).unwrap().rgba, [4,5,6,255,1,2,3,255]);
    }
    #[test]
    fn rgb_alpha() {
        let b = dib(2, -1, 32, 0, 40, &[3,2,1,0,6,5,4,0]);
        assert_eq!(decode_dib(&b).unwrap().rgba, [1,2,3,255,4,5,6,255]);
        let b = dib(2, -1, 32, 0, 40, &[3,2,1,42,6,5,4,0]);
        assert_eq!(decode_dib(&b).unwrap().rgba, [1,2,3,42,4,5,6,0]);
    }
    #[test]
    fn v5_alpha_mask() {
        let mut b = dib(1, -1, 32, 3, 124, &[3,2,1,0]);
        for (i, mask) in [0xff0000u32,0xff00,0xff,0xff000000].iter().enumerate() { b[40+i*4..44+i*4].copy_from_slice(&mask.to_le_bytes()); }
        assert_eq!(decode_dib(&b).unwrap().rgba, [1,2,3,0]);
    }
    #[test]
    fn bitfields_masks() {
        let mut masks = Vec::new();
        for m in [0xffu32, 0xff00, 0xff0000] { masks.extend_from_slice(&m.to_le_bytes()); }
        masks.extend_from_slice(&[1,2,3,9]);
        let b = dib(1, 1, 32, 3, 40, &masks);
        assert_eq!(decode_dib(&b).unwrap().rgba, [1,2,3,255]);
    }
    #[test]
    fn rejects_invalid() {
        assert!(matches!(decode_dib(&[0; 3]), Err(DibError::Truncated)));
        assert!(matches!(decode_dib(&dib(1,1,24,0,40,&[])), Err(DibError::Truncated)));
        assert!(matches!(decode_dib(&dib(100000,100000,32,0,40,&[])), Err(DibError::TooLarge)));
        assert!(matches!(decode_dib(&dib(0,1,32,0,40,&[])), Err(DibError::Inconsistent)));
    }
    #[test]
    fn png_alpha_and_limit() {
        let mut png = Vec::new();
        image::codecs::png::PngEncoder::new(&mut png).write_image(&[1,2,3,4], 1, 1, image::ExtendedColorType::Rgba8).unwrap();
        assert_eq!(decode_png(&png).unwrap().rgba, [1,2,3,4]);
        png[16..20].copy_from_slice(&100000u32.to_be_bytes());
        assert!(matches!(decode_png(&png), Err(DibError::TooLarge)));
    }
}
