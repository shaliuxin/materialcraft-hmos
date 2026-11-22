//! `winit::cursor` — re-exported by winit as a private module whose contents
//! are `pub use`d into `winit::window`. egui-winit reaches for
//! `winit::window::Cursor` and `winit::window::CustomCursor`, so both the
//! `cursor-icon` crate and this module must line up.

pub use cursor_icon::CursorIcon;

use crate::error::{OsError, OsErrorKind};

/// A cursor image. egui-wgpu's `winit` feature converts egui cursors into this.
#[derive(Debug, Clone)]
pub enum Cursor {
    /// The platform default cursor.
    Default,
    /// An explicit image.
    Image(CustomCursor),
}

impl Default for Cursor {
    fn default() -> Self {
        Self::Default
    }
}

// egui-winit calls `window.set_cursor(custom)` with a `CustomCursor` and
// `window.set_cursor(icon)` with a `CursorIcon`; both go through
// `impl Into<Cursor>`.
impl From<CustomCursor> for Cursor {
    fn from(_: CustomCursor) -> Self {
        Cursor::Default
    }
}
impl From<CursorIcon> for Cursor {
    fn from(_: CursorIcon) -> Self {
        Cursor::Default
    }
}

/// A custom cursor image, as built by egui-winit from RGBA buffers.
///
/// egui-winit does `winit::window::CustomCursor::from_rgba(rgba, w, h, hx, hy)`
/// and passes the resulting `CustomCursorSource` to
/// `EventLoop::create_custom_cursor`.
#[derive(Debug, Clone)]
pub struct CustomCursor {
    pub(crate) kind: CustomCursorKind,
}

#[derive(Debug, Clone)]
pub(crate) enum CustomCursorKind {
    Static { rgba: Vec<u8>, width: u16, height: u16, hotspot: (i32, i32) },
}

/// The opaque cursor handed back by `EventLoop::create_custom_cursor`.
#[derive(Debug, Clone)]
pub struct CustomCursorSource;

impl CustomCursor {
    pub fn from_rgba(
        rgba: impl Into<Vec<u8>>,
        width: u16,
        height: u16,
        hotspot_x: u16,
        hotspot_y: u16,
    ) -> Result<CustomCursorSource, BadImage> {
        let rgba = rgba.into();
        let expected = (width as usize)
            .checked_mul(height as usize)
            .and_then(|n| n.checked_mul(4));
        if expected != Some(rgba.len()) {
            return Err(BadImage(BadImageKind::RgbaLengthMismatch));
        }
        let _ = CustomCursorKind::Static {
            rgba,
            width,
            height,
            hotspot: (hotspot_x as i32, hotspot_y as i32),
        };
        Ok(CustomCursorSource)
    }

    pub(crate) fn width(&self) -> u32 {
        match &self.kind {
            CustomCursorKind::Static { width, .. } => *width as u32,
        }
    }

    pub(crate) fn height(&self) -> u32 {
        match &self.kind {
            CustomCursorKind::Static { height, .. } => *height as u32,
        }
    }
}

/// Error returned when building a custom cursor fails.
#[derive(Debug)]
pub struct BadImage(pub(crate) BadImageKind);

#[derive(Debug)]
pub(crate) enum BadImageKind {
    DimensionsTooLarge,
    RgbaLengthMismatch,
}

impl std::fmt::Display for BadImage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("winit stub: BadImage")
    }
}
impl std::error::Error for BadImage {}

impl From<BadImage> for OsError {
    fn from(value: BadImage) -> Self {
        let _ = value;
        OsError(OsErrorKind::Misc("winit stub: BadImage"))
    }
}