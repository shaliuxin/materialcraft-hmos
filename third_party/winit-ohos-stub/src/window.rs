//! `winit::window`.

use crate::cursor::{Cursor, CustomCursor as CustomCursorInner};
use crate::error::OsError;
use crate::monitor::{MonitorHandle, VideoModeHandle};
use bitflags::bitflags;
use std::path::PathBuf;

// egui-winit refers to `winit::window::CursorIcon` when setting the cursor.
pub use cursor_icon::CursorIcon;
// egui-winit imports `winit::window::CustomCursor` directly.
pub use crate::cursor::CustomCursor;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WindowId(u64);
impl WindowId {
    pub const MAIN: Self = WindowId(0);
}

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub enum WindowLevel {
    #[default]
    Normal,
    AlwaysOnTop,
    AlwaysOnBottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorGrabMode {
    None,
    Confined,
    Locked,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum ResizeDirection {
    East,
    North,
    NorthEast,
    NorthWest,
    South,
    SouthEast,
    SouthWest,
    West,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fullscreen {
    Exclusive(VideoModeHandle),
    Borderless(Option<MonitorHandle>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum UserAttentionType {
    #[default]
    Informational,
    Critical,
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
#[non_exhaustive]
pub enum ImePurpose {
    #[default]
    Normal,
    Password,
    Terminal,
}

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct WindowButtons: u32 {
        const CLOSE     = 1 << 0;
        const MINIMIZE = 1 << 1;
        const MAXIMIZE = 1 << 2;
    }
}

#[derive(Debug, Clone)]
pub struct WindowAttributes {
    pub inner_size: Option<crate::dpi::Size>,
    pub min_inner_size: Option<crate::dpi::Size>,
    pub max_inner_size: Option<crate::dpi::Size>,
    pub position: Option<crate::dpi::Position>,
    pub resizable: bool,
    pub enabled_buttons: WindowButtons,
    pub title: String,
    pub maximized: bool,
    pub visible: bool,
    pub transparent: bool,
    pub blur: bool,
    pub decorations: bool,
    pub window_icon: Option<Icon>,
    pub preferred_theme: Option<Theme>,
    pub resize_increments: Option<crate::dpi::Size>,
    pub content_protected: bool,
    pub window_level: WindowLevel,
    pub active: bool,
    pub cursor: Cursor,
    pub fullscreen: Option<Fullscreen>,
}
impl Default for WindowAttributes {
    fn default() -> Self {
        Self {
            inner_size: None,
            min_inner_size: None,
            max_inner_size: None,
            position: None,
            resizable: true,
            enabled_buttons: WindowButtons::all(),
            title: "winit window".to_owned(),
            maximized: false,
            visible: true,
            transparent: false,
            blur: false,
            decorations: true,
            window_icon: None,
            preferred_theme: None,
            resize_increments: None,
            content_protected: false,
            window_level: WindowLevel::default(),
            active: true,
            cursor: Cursor::default(),
            fullscreen: None,
        }
    }
}

/// egui-wgpu / eframe build windows through `WindowAttributes::default()`
/// and mutate it, so a mutable builder is required.
impl WindowAttributes {
    pub fn with_title<T: Into<String>>(mut self, title: T) -> Self {
        self.title = title.into();
        self
    }
    pub fn with_inner_size(mut self, size: impl Into<crate::dpi::Size>) -> Self {
        self.inner_size = Some(size.into());
        self
    }
    pub fn with_min_inner_size(mut self, size: impl Into<crate::dpi::Size>) -> Self {
        self.min_inner_size = Some(size.into());
        self
    }
    pub fn with_max_inner_size(mut self, size: impl Into<crate::dpi::Size>) -> Self {
        self.max_inner_size = Some(size.into());
        self
    }
    pub fn with_position(mut self, pos: impl Into<crate::dpi::Position>) -> Self {
        self.position = Some(pos.into());
        self
    }
    pub fn with_resize_increments(mut self, inc: impl Into<crate::dpi::Size>) -> Self {
        self.resize_increments = Some(inc.into());
        self
    }
    pub fn with_decorations(mut self, decorations: bool) -> Self {
        self.decorations = decorations;
        self
    }
    pub fn with_transparency(mut self, transparent: bool) -> Self {
        self.transparent = transparent;
        self
    }
    pub fn with_blur(mut self, blur: bool) -> Self {
        self.blur = blur;
        self
    }
    pub fn with_maximized(mut self, maximized: bool) -> Self {
        self.maximized = maximized;
        self
    }
    pub fn with_visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }
    pub fn with_window_level(mut self, level: WindowLevel) -> Self {
        self.window_level = level;
        self
    }
    pub fn with_active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
    pub fn with_cursor(mut self, cursor: Cursor) -> Self {
        self.cursor = cursor;
        self
    }
    pub fn with_window_icon(mut self, icon: Option<Icon>) -> Self {
        self.window_icon = icon;
        self
    }
    pub fn with_preferred_theme(mut self, theme: Option<Theme>) -> Self {
        self.preferred_theme = theme;
        self
    }
    pub fn with_content_protected(mut self, protected: bool) -> Self {
        self.content_protected = protected;
        self
    }
    pub fn with_fullscreen(mut self, fullscreen: Option<Fullscreen>) -> Self {
        self.fullscreen = fullscreen;
        self
    }
    pub fn with_transparent(mut self, transparent: bool) -> Self {
        self.transparent = transparent;
        self
    }
    pub fn with_resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }
    pub fn with_enabled_buttons(mut self, buttons: WindowButtons) -> Self {
        self.enabled_buttons = buttons;
        self
    }
}

/// `winit::window::Window`. egui-wgpu's `winit` feature and eframe hold one
/// of these; neither is exercised on HarmonyOS. Methods panic so a
/// desktop-windowing path cannot silently appear.
#[derive(Debug)]
pub struct Window {
    pub(crate) id: WindowId,
}

// wgpu requires `HasWindowHandle`/`HasDisplayHandle` to build a surface from a
// window. On HarmonyOS the real surface comes from the OHOS `NativeWindow` via
// `raw-window-handle`, never from this stub, so these report an error handle.
impl raw_window_handle::HasWindowHandle for Window {
    fn window_handle(
        &self,
    ) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
        Err(raw_window_handle::HandleError::Unavailable)
    }
}
impl raw_window_handle::HasDisplayHandle for Window {
    fn display_handle(
        &self,
    ) -> Result<raw_window_handle::DisplayHandle<'_>, raw_window_handle::HandleError> {
        Err(raw_window_handle::HandleError::Unavailable)
    }
}
impl Window {
    pub fn id(&self) -> WindowId {
        self.id
    }
    pub fn scale_factor(&self) -> f64 {
        unreachable!("winit Window::scale_factor is stubbed out on HarmonyOS")
    }
    pub fn inner_size(&self) -> crate::dpi::PhysicalSize<u32> {
        unreachable!("winit Window::inner_size is stubbed out on HarmonyOS")
    }
    pub fn outer_size(&self) -> crate::dpi::PhysicalSize<u32> {
        unreachable!("winit Window::outer_size is stubbed out on HarmonyOS")
    }
    pub fn set_outer_size(&self, _: impl Into<crate::dpi::Size>) {}
    pub fn request_inner_size(&self, _: impl Into<crate::dpi::Size>) -> Option<crate::dpi::PhysicalSize<u32>> {
        unreachable!("winit Window::request_inner_size is stubbed out on HarmonyOS")
    }
    pub fn set_min_inner_size(&self, _: Option<impl Into<crate::dpi::Size>>) {}
    pub fn set_max_inner_size(&self, _: Option<impl Into<crate::dpi::Size>>) {}
    pub fn set_resize_increments(&self, _: Option<impl Into<crate::dpi::Size>>) {}
    pub fn set_title(&self, _: &str) {}
    pub fn set_maximized(&self, _: bool) {
        unreachable!("winit Window::set_maximized is stubbed out on HarmonyOS")
    }
    pub fn set_minimized(&self, _: bool) {}
    pub fn set_visible(&self, _: bool) {}
    pub fn set_position(&self, _: impl Into<crate::dpi::Position>) {}
    pub fn set_outer_position(&self, _: impl Into<crate::dpi::Position>) {}
    pub fn pre_present_notify(&self) {}
    pub fn set_cursor(&self, _cursor: impl Into<crate::cursor::Cursor>) {}
    pub fn set_cursor_grab(&self, _: CursorGrabMode) -> Result<(), OsError> {
        unreachable!("winit Window::set_cursor_grab is stubbed out on HarmonyOS")
    }
    pub fn set_cursor_position<P: Into<crate::dpi::Position>>(
        &self,
        _position: P,
    ) -> Result<(), OsError> {
        unreachable!("winit Window::set_cursor_position is stubbed out on HarmonyOS")
    }
    pub fn set_ime_cursor_area<P: Into<crate::dpi::Position>, S: Into<crate::dpi::Size>>(
        &self,
        _position: P,
        _size: S,
    ) {
    }
    pub fn set_ime_purpose(&self, _: ImePurpose) {}
    pub fn focus(&self) {}
    pub fn set_theme(&self, _: Option<Theme>) {}
    pub fn set_window_icon(&self, _: Option<Icon>) {}
    pub fn set_content_protected(&self, _: bool) {}
    pub fn set_fullscreen(&self, _: Option<Fullscreen>) {}
    pub fn set_window_level(&self, _: WindowLevel) {}
    pub fn set_enabled_buttons(&self, _: WindowButtons) {}
    pub fn set_resizable(&self, _: bool) {}
    pub fn set_blur(&self, _: bool) {}
    pub fn set_transparent(&self, _: bool) {}
    pub fn title(&self) -> String {
        String::new()
    }
    pub fn fullscreen(&self) -> Option<Fullscreen> {
        None
    }
    pub fn is_maximized(&self) -> bool {
        false
    }
    pub fn is_minimized(&self) -> Option<bool> {
        Some(false)
    }
    pub fn has_focus(&self) -> bool {
        false
    }
    /// eframe's `is_invisible_or_minimized` reads `Option<bool>`, where
    /// `None` means "platform can't report visibility" (treated as visible).
    pub fn is_visible(&self) -> Option<bool> {
        Some(true)
    }
    /// eframe calls this after handling a `UserEvent::RequestRepaint`. A no-op
    /// here: the HarmonyOS port repaints from its own worker thread.
    pub fn request_redraw(&self) {}
    pub fn set_ime_allowed(&self, _: bool) {}
    pub fn set_cursor_hittest(&self, _hittest: bool) -> Result<(), OsError> {
        Ok(())
    }
    pub fn set_cursor_visible(&self, _: bool) {}
    pub fn set_decorations(&self, _: bool) {}
    pub fn inner_position(&self) -> Result<crate::dpi::PhysicalPosition<i32>, OsError> {
        unreachable!("winit Window::inner_position is stubbed out on HarmonyOS")
    }
    pub fn outer_position(&self) -> Result<crate::dpi::PhysicalPosition<i32>, OsError> {
        unreachable!("winit Window::outer_position is stubbed out on HarmonyOS")
    }
    pub fn current_monitor(&self) -> Option<MonitorHandle> {
        None
    }
    pub fn available_monitors(&self) -> crate::event_loop::MonitorHandleIterator {
        crate::event_loop::MonitorHandleIterator::new()
    }
    pub fn drag_window(&self) -> Result<(), OsError> {
        unreachable!("winit Window::drag_window is stubbed out on HarmonyOS")
    }
    pub fn drag_resize_window(&self, _: ResizeDirection) -> Result<(), OsError> {
        unreachable!("winit Window::drag_resize_window is stubbed out on HarmonyOS")
    }
    pub fn focus_window(&self) {}
    pub fn request_user_attention(&self, _: Option<UserAttentionType>) {}
    pub fn reset_ime_with_request(&self, _request_id: u64) {}
}

#[derive(Debug, Clone)]
pub struct Icon {
    pub(crate) rgba: Vec<u8>,
    pub(crate) width: u32,
    pub(crate) height: u32,
}
impl Icon {
    pub fn from_rgba(rgba: Vec<u8>, width: u32, height: u32) -> Result<Self, OsError> {
        let expected = (width as usize)
            .checked_mul(height as usize)
            .and_then(|n| n.checked_mul(4));
        if expected != Some(rgba.len()) {
            return Err(OsError::misc("winit stub: Icon::from_rgba buffer length mismatch"));
        }
        Ok(Self { rgba, width, height })
    }
    pub fn as_rgba(&self) -> &[u8] {
        &self.rgba
    }
    pub fn width(&self) -> u32 {
        self.width
    }
    pub fn height(&self) -> u32 {
        self.height
    }
}

/// Opaque token used to activate a window.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct ActivationToken {
    pub(crate) token: String,
}
impl ActivationToken {
    pub fn from_raw(token: String) -> Self {
        Self { token }
    }
    pub fn into_raw(self) -> String {
        self.token
    }
}
