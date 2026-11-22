//! `winit::event`.

use crate::dpi::PhysicalPosition;
use crate::keyboard::{Key, NativeKey, PhysicalKey};
use crate::window::WindowId;
use std::time::Instant;

/// Stand-in for `winit::event::DeviceEvent`. egui-winit names it in a `use`
/// and matches a couple of variants, so the variants it reads must exist.
#[derive(Debug, Clone)]
pub enum DeviceEvent {
    Added,
    Removed,
    MouseMotion { delta: (f64, f64) },
    MouseWheel { delta: MouseScrollDelta },
    Button { button: u16, state: ElementState },
    Key(crate::event::KeyEvent),
    Motion { device_id: DeviceId, delta: (f64, f64) },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ElementState {
    Pressed,
    Released,
}
impl ElementState {
    pub fn is_pressed(self) -> bool {
        self == ElementState::Pressed
    }
}

/// winit's own mouse button enum. egui-winit converts these; egui has its own
/// `PointerButton`, so the exact variant set only needs to be exhaustive over
/// what egui-winit matches.
#[derive(Debug, Hash, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Back,
    Forward,
    Other(u16),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MouseScrollDelta {
    LineDelta(f32, f32),
    PixelDelta(PhysicalPosition<f64>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchPhase {
    Started,
    Moved,
    Ended,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Force {
    Calibrated {
        force: f64,
        max_possible_force: f64,
        altitude_angle: Option<f64>,
    },
    Normalized(f64),
}

/// Mirrors `winit::event::Touch` field-for-field. egui-winit reads
/// `device_id`, `phase`, `location`, `force`, `id`.
#[derive(Debug, Clone, PartialEq)]
pub struct Touch {
    pub device_id: DeviceId,
    pub phase: TouchPhase,
    pub location: PhysicalPosition<f64>,
    pub force: Option<Force>,
    pub id: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DeviceId;
impl DeviceId {
    pub fn dummy() -> Self {
        DeviceId
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ime {
    Enabled,
    Preedit(String, Option<(usize, usize)>),
    Commit(String),
    Disabled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// `winit::event::StartCause`. winit 0.30 renamed its resume variant from
/// `ResumeTime` to `ResumeTimeReached`; eframe 0.37 matches the new name, so
/// the stub has to as well.
pub enum StartCause {
    /// The event loop was just created, or resumed from suspension.
    Init,
    /// Resume timing caused the event loop to resume, either from a call to
    /// `ControlFlow::WaitUntil`, `ControlFlow::Wait`, or a platform-specific
    /// resume.
    ResumeTimeReached { start: Instant, requested_resume: Instant },
    /// The event loop was resumed from a call to `pump_event_loop` that
    /// specified a timeout.
    WaitCancelled { start: Instant, requested_resume: Instant },
    /// The event loop was resumed from a call to `pump_event_loop` with no
    /// timeout, i.e. `ControlFlow::Poll`.
    Poll,
}

/// `winit::event::KeyEvent`'s shape. egui-winit reads `physical_key`,
/// `logical_key`, `state`, `text`, `location`, `repeat`, `platform_specific`.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct KeyEvent {
    pub physical_key: PhysicalKey,
    pub logical_key: Key,
    pub location: KeyLocation,
    pub state: ElementState,
    pub repeat: bool,
    pub text: Option<String>,
    pub platform_specific: PlatformSpecific,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum KeyLocation {
    #[default]
    Standard,
    Left,
    Right,
    Numpad,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct PlatformSpecific;
pub type ModifiersState = crate::keyboard::ModifiersState;

/// The window event enum. egui-winit matches `Touch`, `Ime`, `Focused` and
/// `Resized` explicitly; everything else lands in its catch-all arm, so only
/// the variants it names need to be present.
#[derive(Debug, Clone)]
pub enum WindowEvent {
    Resized(crate::dpi::PhysicalSize<u32>),
    CloseRequested,
    Destroyed,
    DroppedFile(std::path::PathBuf),
    HoveredFile(std::path::PathBuf),
    HoveredFileCancelled,
    Focused(bool),
    Ime(Ime),
    Touch(Touch),
    ScaleFactorChanged { scale_factor: f64, inner_size_writer: InnerSizeWriter },
    RedrawRequested,
    CursorMoved { device_id: DeviceId, position: PhysicalPosition<f64> },
    CursorEntered { device_id: DeviceId },
    CursorLeft { device_id: DeviceId },
    MouseInput { device_id: DeviceId, state: ElementState, button: MouseButton },
    MouseWheel { device_id: DeviceId, delta: MouseScrollDelta, phase: TouchPhase },
    ModifiersChanged(crate::keyboard::Modifiers),
    KeyboardInput { device_id: DeviceId, event: KeyEvent, is_synthetic: bool },
    /// The IME reset request completed.
    ImeResetCompleted { request_id: u64 },
    /// The system window theme has changed.
    ThemeChanged(Theme),
    /// Whether the window is occluded.
    Occluded(bool),
    /// The window has moved.
    Moved(PhysicalPosition<i32>),
    /// A windowing-platform gesture. OHOS has no equivalent; kept so
    /// downstream `match` arms stay exhaustive.
    AxisMotion { device_id: DeviceId, axis: AxisId, value: f64 },
    PinchGesture { device_id: DeviceId, delta: f64, phase: TouchPhase },
    PanGesture { device_id: DeviceId, delta: PhysicalPosition<f32>, phase: TouchPhase },
    RotationGesture { device_id: DeviceId, delta: f32, phase: TouchPhase },
    DoubleTapGesture { device_id: DeviceId },
    TouchpadPressure { device_id: DeviceId, pressure: f32, stage: i64 },
    ActivationTokenDone { device_id: DeviceId, token: crate::window::ActivationToken },
}

/// Handle returned by `WindowEvent::ScaleFactorChanged` so the app can push
/// a new inner size back to the compositor synchronously.
#[derive(Debug, Clone)]
pub struct InnerSizeWriter;

/// Axis identifier for `WindowEvent::AxisMotion`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AxisId {
    X,
    Y,
    WheelX,
    WheelY,
    WheelR,
}

/// Request to reset the IME (winit's `ImeReset`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImeReset {
    Default,
    Hankaku,
    Zenkaku,
    Hiragana,
    Katakana,
    Alphanumeric,
}

use crate::window::Theme;

/// Top-level event enum. `egui-winit` and `eframe` both match `Resumed`,
/// `Suspended`, `AboutToWait`, `WindowEvent { .. }`, `UserEvent`; the
/// remainder falls through their catch-alls.
#[derive(Debug, Clone)]
pub enum Event<T = ()> {
    Resumed,
    Suspended,
    AboutToWait,
    NewEvents(StartCause),
    LoopDestroyed,
    WindowEvent { window_id: WindowId, event: Box<WindowEvent> },
    UserEvent(T),
    DeviceEvent { device_id: DeviceId, event: DeviceEvent },
    MemoryWarning,
}
