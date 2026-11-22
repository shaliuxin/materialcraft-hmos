//! HarmonyOS stub of [`winit`] 0.30.13.
//!
//! See `Cargo.toml` for why this crate exists. Nothing here is ever called at
//! runtime; the items exist so that the `use winit::...;` statements in
//! `egui-winit`, `egui-wgpu` and `eframe` resolve and those crates type-check
//! on `aarch64-unknown-linux-ohos` / `x86_64-unknown-linux-ohos`.
//!
//! Every accessor panics. If one of these ever fires on a device, that means
//! the port started depending on a desktop windowing path and the stub must be
//! replaced by a real OHOS `NativeWindow` backend — not papered over.

#![allow(
    dead_code,
    unused_imports,
    unused_variables,
    unreachable_pub,
    clippy::unreadable_literal,
    unused_doc_comments
)]

pub mod application_handler;
pub mod cursor;
pub mod error;
pub mod event;
pub mod event_loop;
pub mod keyboard;
pub mod monitor;
pub mod platform;
pub mod window;

// eframe imports `winit::application::ApplicationHandler`; real winit keeps
// the trait in `application_handler` and re-exports the module as
// `application`. Provide both names.
pub mod application {
    pub use crate::application_handler::ApplicationHandler;
}

// External crates winit itself re-exports (`pub use dpi;` in its lib.rs).
pub use bitflags::bitflags;
pub use cursor_icon::CursorIcon;
pub use dpi;
pub use raw_window_handle as raw_window_handle;

// Flatten the submodules so downstream `use winit::{Event, window::Window, ...}`
// resolves exactly as it does against real winit.
pub use crate::application_handler::ApplicationHandler;
pub use crate::cursor::{Cursor, CustomCursor, CustomCursorSource};
pub use crate::error::{EventLoopError, OsError};
pub use crate::event::{DeviceEvent, Event, Force, Ime, KeyEvent, MouseButton, StartCause, Touch, TouchPhase, WindowEvent};
pub use crate::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy, EventLoopWindowTarget};
pub use crate::keyboard::{Key, KeyCode, NamedKey, PhysicalKey};
pub use crate::monitor::{MonitorHandle, VideoModeHandle};
pub use crate::window::{
    ActivationToken, CursorGrabMode, Fullscreen, Icon, ImePurpose, ResizeDirection, Theme, UserAttentionType, Window,
    WindowAttributes, WindowButtons, WindowId, WindowLevel,
};
