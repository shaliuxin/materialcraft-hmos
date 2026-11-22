//! `winit::monitor`.

use crate::dpi::{PhysicalPosition, PhysicalSize};

#[derive(Debug, Clone)]
pub struct MonitorHandle {
    pub(crate) name: Option<String>,
    pub(crate) size: PhysicalSize<u32>,
    pub(crate) position: PhysicalPosition<i32>,
    pub(crate) scale_factor: f64,
}
impl PartialEq for MonitorHandle {
    fn eq(&self, other: &Self) -> bool {
        self.position == other.position && self.size == other.size
    }
}
impl Eq for MonitorHandle {}
impl MonitorHandle {
    pub fn new(
        name: Option<String>,
        size: PhysicalSize<u32>,
        position: PhysicalPosition<i32>,
        scale_factor: f64,
    ) -> Self {
        Self { name, size, position, scale_factor }
    }
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub fn size(&self) -> PhysicalSize<u32> {
        self.size
    }
    pub fn position(&self) -> PhysicalPosition<i32> {
        self.position
    }
    pub fn scale_factor(&self) -> f64 {
        self.scale_factor
    }
}

#[derive(Debug, Clone)]
pub struct VideoModeHandle {
    pub(crate) inner: MonitorHandle,
}
impl PartialEq for VideoModeHandle {
    fn eq(&self, other: &Self) -> bool {
        self.inner == other.inner
    }
}
impl Eq for VideoModeHandle {}
impl VideoModeHandle {
    pub(crate) fn new(monitor: MonitorHandle) -> Self {
        Self { inner: monitor }
    }
    pub fn size(&self) -> PhysicalSize<u32> {
        self.inner.size()
    }
    pub fn bit_depth(&self) -> u16 {
        32
    }
    pub fn monitor(&self) -> MonitorHandle {
        self.inner.clone()
    }
}
