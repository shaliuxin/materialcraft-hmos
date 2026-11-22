//! `winit::application_handler`.

use crate::event::{StartCause, WindowEvent};
use crate::event_loop::ActiveEventLoop;
use crate::window::WindowId;

/// egui-winit implements `ApplicationHandler` for its `WinitState`; the
/// trait must exist with default bodies so that impl compiles.
pub trait ApplicationHandler<T = ()> {
    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {}
    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {}
    fn can_create_surfaces(&mut self, _event_loop: &ActiveEventLoop) {}
    fn new_events(&mut self, _event_loop: &ActiveEventLoop, _cause: StartCause) {}
    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        _event: WindowEvent,
    ) {
    }
    fn user_event(&mut self, _event_loop: &ActiveEventLoop, _event: T) {}
    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: crate::event::DeviceId,
        _event: crate::event::DeviceEvent,
    ) {
    }
    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {}
    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {}
    fn memory_warning(&mut self, _event_loop: &ActiveEventLoop) {}
}
