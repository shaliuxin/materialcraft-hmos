//! `winit::event_loop`.

use crate::error::EventLoopError;
use crate::window::WindowId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ControlFlow {
    #[default]
    Wait,
    /// Wait until a specific deadline, then resume polling.
    WaitUntil(Instant),
    Poll,
    /// Exit the event loop, with a code the platform may propagate to the OS.
    /// Real winit gates this behind `winit::platform::windows::ExitOnKeyDown`
    /// style extensions; eframe names it unconditionally, so it is always
    /// present here.
    ExitWithCode(i32),
    /// Exit the event loop with a default success code.
    Exit,
}

/// `winit::event_loop::ActiveEventLoop`. Never instantiated on HarmonyOS — the
/// port owns the OHOS `NativeWindow` and never builds a winit window — but the
/// trait methods must exist with real winit's signatures because eframe's
/// `ApplicationHandler` impls receive `&ActiveEventLoop`.
#[derive(Debug, Clone, Copy)]
pub struct ActiveEventLoop;

/// Real winit's `ActiveEventLoop` implements `HasDisplayHandle` directly, and eframe
/// casts `&ActiveEventLoop` to `&dyn HasDisplayHandle` to create its wgpu
/// surface. On HarmonyOS the display handle comes from the OHOS `NativeWindow`,
/// so `display_handle()` returns `Err(Unavailable)`.
impl raw_window_handle::HasDisplayHandle for ActiveEventLoop {
    fn display_handle(
        &self,
    ) -> Result<raw_window_handle::DisplayHandle<'_>, raw_window_handle::HandleError> {
        Err(raw_window_handle::HandleError::Unavailable)
    }
}

impl ActiveEventLoop {
    pub fn exit(&self) {}
    pub fn control_flow(&self) -> ControlFlow {
        ControlFlow::Wait
    }
    pub fn set_control_flow(&self, _: ControlFlow) {}
    pub fn create_proxy(&self) -> EventLoopProxy<()> {
        EventLoopProxy::stub()
    }
    pub fn create_window(
        &self,
        _window_attributes: crate::window::WindowAttributes,
    ) -> Result<crate::window::Window, crate::error::OsError> {
        unreachable!("winit ActiveEventLoop::create_window is stubbed out on HarmonyOS")
    }
    pub fn create_custom_cursor(
        &self,
        _custom_cursor: crate::cursor::CustomCursorSource,
    ) -> crate::cursor::CustomCursor {
        unreachable!("winit ActiveEventLoop::create_custom_cursor is stubbed out on HarmonyOS")
    }
    pub fn available_monitors(&self) -> MonitorHandleIterator {
        MonitorHandleIterator { done: false }
    }
    pub fn primary_monitor(&self) -> Option<crate::monitor::MonitorHandle> {
        None
    }
    /// eframe reads the system theme at startup.
    pub fn system_theme(&self) -> Option<crate::window::Theme> {
        None
    }
    /// eframe reaches the display handle through this for surface creation.
    pub fn owned_display_handle(&self) -> OwnedDisplayHandle {
        OwnedDisplayHandle::stub()
    }
}

/// Opaque owned display handle. eframe holds one to build a wgpu surface; on
/// HarmonyOS the real surface comes from the OHOS `NativeWindow`, so this is
/// never dereferenced. Must be `Clone` because eframe boxes it as
/// `Box<dyn EguiDisplayHandle>`.
#[derive(Debug, Clone)]
pub struct OwnedDisplayHandle;
impl OwnedDisplayHandle {
    fn stub() -> Self {
        Self
    }
}
impl raw_window_handle::HasDisplayHandle for OwnedDisplayHandle {
    fn display_handle(
        &self,
    ) -> Result<raw_window_handle::DisplayHandle<'_>, raw_window_handle::HandleError> {
        Err(raw_window_handle::HandleError::Unavailable)
    }
}

#[derive(Debug)]
pub struct MonitorHandleIterator {
    done: bool,
}
impl MonitorHandleIterator {
    pub fn new() -> Self {
        Self { done: false }
    }
}
impl Default for MonitorHandleIterator {
    fn default() -> Self {
        Self::new()
    }
}
impl Iterator for MonitorHandleIterator {
    type Item = crate::monitor::MonitorHandle;
    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            None
        } else {
            self.done = true;
            None
        }
    }
}

#[derive(Debug, Clone)]
pub struct EventLoopWindowTarget<T: 'static = ()> {
    _marker: std::marker::PhantomData<fn() -> T>,
}
impl<T: 'static> Default for EventLoopWindowTarget<T> {
    fn default() -> Self {
        Self { _marker: std::marker::PhantomData }
    }
}
impl<T: 'static> EventLoopWindowTarget<T> {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn available_monitors(&self) -> MonitorHandleIterator {
        MonitorHandleIterator { done: false }
    }
    pub fn primary_monitor(&self) -> Option<crate::monitor::MonitorHandle> {
        None
    }
}

#[derive(Debug)]
pub struct EventLoopProxy<T: 'static = ()> {
    _marker: std::marker::PhantomData<fn() -> T>,
}
/// Real winit implements `Clone` for `EventLoopProxy<T>` unconditionally (it only holds a
/// sender, never a `T`). A `#[derive(Clone)]` here would add a spurious `T: Clone` bound and
/// break eframe 0.37 (rev 079906a4), which clones `EventLoopProxy<UserEvent>` where
/// `UserEvent` is not `Clone` (egui.git wgpu_integration.rs:464).
impl<T: 'static> Clone for EventLoopProxy<T> {
    fn clone(&self) -> Self {
        Self {
            _marker: std::marker::PhantomData,
        }
    }
}
impl<T: 'static> EventLoopProxy<T> {
    fn stub() -> Self {
        EventLoopProxy { _marker: std::marker::PhantomData }
    }
    pub fn send_event(&self, event: T) -> Result<(), T> {
        Err(event)
    }
}

/// The winit event loop. Never constructed on HarmonyOS: the port owns the
/// OHOS `NativeWindow` directly and drives `egui_wgpu::Renderer` through
/// `egui_ctx.run_ui(...)`. `eframe::run_app` is likewise unused because
/// upstream `MaterialCraftApp` is driven by our own worker thread.
///
/// `T: 'static` mirrors real winit; eframe names it `EventLoop<UserEvent>` where
/// `UserEvent` is a local enum that would otherwise need a lifetime bound.
#[derive(Debug)]
pub struct EventLoop<T: 'static = ()> {
    _marker: std::marker::PhantomData<fn() -> T>,
}
impl<T: 'static> Default for EventLoop<T> {
    fn default() -> Self {
        Self { _marker: std::marker::PhantomData }
    }
}
impl<T: 'static> EventLoop<T> {
    pub fn new() -> Result<Self, EventLoopError> {
        Ok(Self::default())
    }
    /// eframe's `create_event_loop` builds its loop with
    /// `EventLoop::with_user_event().build()`. Real winit returns an
    /// `EventLoopBuilder<T>` here — not an `EventLoop` — which is why this stub
    /// must as well: `run.rs` then calls `.build()` on the result and hands the
    /// result to `hook(&mut builder)`.
    pub fn with_user_event() -> EventLoopBuilder<T>
    where
        T: 'static,
    {
        EventLoopBuilder::default()
    }
    pub fn window_target(&self) -> &EventLoopWindowTarget<T> {
        unreachable!("winit EventLoop is stubbed out on HarmonyOS")
    }
    pub fn create_proxy(&self) -> EventLoopProxy<T> {
        EventLoopProxy { _marker: std::marker::PhantomData }
    }
    pub fn run_app<A: crate::application_handler::ApplicationHandler<T>>(
        &self,
        _application: &mut A,
    ) -> Result<(), EventLoopError> {
        unreachable!("winit EventLoop::run_app is stubbed out on HarmonyOS")
    }
    pub fn set_control_flow(&self, _: ControlFlow) {}
    pub fn control_flow(&self) -> ControlFlow {
        ControlFlow::Wait
    }
}

/// Trait eframe's `EventLoopExt` uses to reach the underlying target.
pub trait EventLoopExt {}
impl<T> EventLoopExt for EventLoop<T> {}
impl<T> EventLoopExt for &EventLoop<T> {}

impl From<EventLoopError> for crate::error::OsError {
    fn from(_: EventLoopError) -> Self {
        crate::error::OsError::misc("winit stub: EventLoopError -> OsError")
    }
}

impl WindowId {
    pub fn dummy() -> Self {
        WindowId::MAIN
    }
}

/// winit re-exports `Instant` from `std::time` at the crate root; downstream
/// code names it as `winit::event_loop::Instant` in a few places.
pub type Instant = std::time::Instant;

/// eframe's `create_event_loop` builds via `EventLoop::with_user_event()` then
/// calls `.build()`. Real winit's `EventLoopBuilder<T: 'static>` is `#[derive(Default)]`,
/// and `build(&mut self)` takes `&mut self` (not `self`) — eframe's
/// `let mut builder = ...; hook(&mut builder); Ok(builder.build()?)` depends
/// on that exact call shape.
#[derive(Debug)]
pub struct EventLoopBuilder<T: 'static = ()> {
    _marker: std::marker::PhantomData<fn() -> T>,
}
impl<T: 'static> Default for EventLoopBuilder<T> {
    fn default() -> Self {
        Self { _marker: std::marker::PhantomData }
    }
}
impl<T: 'static> EventLoopBuilder<T> {
    pub fn new() -> Self {
        Self::default()
    }
    /// Builds a new event loop. Real winit initialises the display backend here
    /// and refuses to create a second loop per process; the stub just returns
    /// a fresh never-run `EventLoop<T>`.
    pub fn build(&mut self) -> Result<EventLoop<T>, EventLoopError> {
        Ok(EventLoop::default())
    }
}
