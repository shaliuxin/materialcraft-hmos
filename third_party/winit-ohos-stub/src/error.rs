//! `winit::error`.

use std::error::Error;
use std::fmt;

/// winit's `OsError`. egui-winit converts it into an `anyhow::Error`; only the
/// type needs to exist here.
#[derive(Debug)]
pub struct OsError(pub(crate) OsErrorKind);

#[derive(Debug)]
pub(crate) enum OsErrorKind {
    Misc(&'static str),
}

impl OsError {
    pub(crate) fn misc(msg: &'static str) -> Self {
        Self(OsErrorKind::Misc(msg))
    }
}

impl fmt::Display for OsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("winit stub: OsError")
    }
}
impl Error for OsError {}

/// winit's `EventLoopError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventLoopError {
    AlreadyRunning,
    RecreationAttempt,
}

impl fmt::Display for EventLoopError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("winit stub: EventLoopError")
    }
}
impl Error for EventLoopError {}
