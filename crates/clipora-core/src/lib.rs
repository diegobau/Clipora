use std::error::Error;
use std::fmt;

mod ingest;
pub use ingest::*;

/// A rectangle in physical desktop pixels. Right and bottom edges are exclusive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// An owned, tightly packed, top-to-bottom RGBA image with absolute desktop bounds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub bounds: Rect,
    pub rgba: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FrameError {
    EmptyRectangle,
    DimensionsOverflow,
    InvalidBufferLength { expected: usize, actual: usize },
    CropOutsideFrame,
    CoordinateOverflow,
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyRectangle => write!(f, "rectangle dimensions must be non-zero"),
            Self::DimensionsOverflow => write!(f, "image dimensions exceed supported limits"),
            Self::InvalidBufferLength { expected, actual } => write!(f, "invalid RGBA buffer length: expected {expected} bytes, got {actual}"),
            Self::CropOutsideFrame => write!(f, "crop rectangle is outside the frame"),
            Self::CoordinateOverflow => write!(f, "rectangle coordinates exceed supported limits"),
        }
    }
}

impl Error for FrameError {}

impl Frame {
    /// Copies an absolute physical-screen rectangle from this frame.
    pub fn crop(&self, rect: Rect) -> Result<Frame, FrameError> {
        let source_len = rgba_len(self.bounds)?;
        if source_len != self.rgba.len() {
            return Err(FrameError::InvalidBufferLength { expected: source_len, actual: self.rgba.len() });
        }
        let source_right = edge(self.bounds.x, self.bounds.width)?;
        let source_bottom = edge(self.bounds.y, self.bounds.height)?;
        let right = edge(rect.x, rect.width)?;
        let bottom = edge(rect.y, rect.height)?;
        if rect.width == 0 || rect.height == 0 { return Err(FrameError::EmptyRectangle); }
        if rect.x < self.bounds.x || rect.y < self.bounds.y || right > source_right || bottom > source_bottom {
            return Err(FrameError::CropOutsideFrame);
        }
        let output_len = rgba_len(rect)?;
        let mut rgba = vec![0; output_len];
        let left = (rect.x as i64 - self.bounds.x as i64) as usize;
        let top = (rect.y as i64 - self.bounds.y as i64) as usize;
        let source_width = self.bounds.width as usize;
        let row_bytes = rect.width as usize * 4;
        for row in 0..rect.height as usize {
            let src = ((top + row) * source_width + left) * 4;
            let dst = row * row_bytes;
            rgba[dst..dst + row_bytes].copy_from_slice(&self.rgba[src..src + row_bytes]);
        }
        Ok(Frame { bounds: rect, rgba })
    }
}

/// Resource limits applied to an image before it enters history.
#[derive(Clone, Copy, Debug)]
pub struct IngestLimits {
    pub max_dimension: u32,
    pub max_pixels: u64,
    pub max_bytes: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IngestValidationError {
    Empty,
    DimensionLimit,
    PixelLimit,
    ByteLimit,
    InvalidBufferLength,
}

/// Validate dimensions and tightly packed RGBA length without allocating.
pub fn validate_ingest_frame(frame: &Frame, limits: IngestLimits) -> Result<(), IngestValidationError> {
    let (width, height) = (frame.bounds.width, frame.bounds.height);
    if width == 0 || height == 0 { return Err(IngestValidationError::Empty); }
    if width > limits.max_dimension || height > limits.max_dimension { return Err(IngestValidationError::DimensionLimit); }
    let pixels = u64::from(width) * u64::from(height);
    if pixels > limits.max_pixels { return Err(IngestValidationError::PixelLimit); }
    let bytes = pixels.checked_mul(4).ok_or(IngestValidationError::ByteLimit)?;
    if bytes > limits.max_bytes { return Err(IngestValidationError::ByteLimit); }
    if u64::try_from(frame.rgba.len()).ok() != Some(bytes) { return Err(IngestValidationError::InvalidBufferLength); }
    Ok(())
}

/// Validate a rectangle and return tightly packed RGBA storage size.
pub fn rgba_len(rect: Rect) -> Result<usize, FrameError> {
    if rect.width == 0 || rect.height == 0 { return Err(FrameError::EmptyRectangle); }
    edge(rect.x, rect.width)?;
    edge(rect.y, rect.height)?;
    (rect.width as usize).checked_mul(rect.height as usize).and_then(|n| n.checked_mul(4)).ok_or(FrameError::DimensionsOverflow)
}

fn edge(origin: i32, length: u32) -> Result<i64, FrameError> {
    let edge = origin as i64 + length as i64;
    if edge > i32::MAX as i64 + 1 { return Err(FrameError::CoordinateOverflow); }
    Ok(edge)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Frame {
        let bounds = Rect { x: -2, y: -1, width: 3, height: 2 };
        Frame { bounds, rgba: (0..24).collect() }
    }

    #[test]
    fn ingest_validation_checks_dimensions_pixels_bytes_and_buffer() {
        let limits = IngestLimits { max_dimension: 3, max_pixels: 6, max_bytes: 24 };
        assert_eq!(validate_ingest_frame(&sample(), limits), Ok(()));
        let mut frame = sample();
        frame.bounds.width = 0;
        assert_eq!(validate_ingest_frame(&frame, limits), Err(IngestValidationError::Empty));
        frame.bounds.width = 4;
        assert_eq!(validate_ingest_frame(&frame, limits), Err(IngestValidationError::DimensionLimit));
        frame.bounds.width = 3;
        assert_eq!(validate_ingest_frame(&frame, IngestLimits { max_pixels: 5, ..limits }), Err(IngestValidationError::PixelLimit));
        assert_eq!(validate_ingest_frame(&frame, IngestLimits { max_bytes: 23, ..limits }), Err(IngestValidationError::ByteLimit));
        frame.rgba.pop();
        assert_eq!(validate_ingest_frame(&frame, limits), Err(IngestValidationError::InvalidBufferLength));
    }

    #[test]
    fn crop_uses_absolute_signed_coordinates_and_copies_rows() {
        let crop = sample().crop(Rect { x: -1, y: -1, width: 2, height: 2 }).unwrap();
        assert_eq!(crop.bounds, Rect { x: -1, y: -1, width: 2, height: 2 });
        assert_eq!(crop.rgba, [4,5,6,7,8,9,10,11,16,17,18,19,20,21,22,23]);
    }

    #[test]
    fn crop_rejects_outside_empty_malformed_and_overflowing_rectangles() {
        let frame = sample();
        assert_eq!(frame.crop(Rect { x: -3, y: -1, width: 1, height: 1 }), Err(FrameError::CropOutsideFrame));
        assert_eq!(frame.crop(Rect { x: -2, y: -1, width: 0, height: 1 }), Err(FrameError::EmptyRectangle));
        let mut malformed = frame.clone(); malformed.rgba.pop();
        assert!(matches!(malformed.crop(frame.bounds), Err(FrameError::InvalidBufferLength { .. })));
        assert_eq!(frame.crop(Rect { x: i32::MAX, y: 0, width: 2, height: 1 }), Err(FrameError::CoordinateOverflow));
    }
}
