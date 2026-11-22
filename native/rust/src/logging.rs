//! HarmonyOS hilog bridge for the `log` crate.
//!
//! Without this every `log::error!` in the crate is silently dropped: the crate
//! only depends on `log`, which needs a sink. On HarmonyOS the sink is
//! `OH_LOG_Print` from `<hilog/log.h>`.
//!
//! Also installs a panic hook that dumps the panic message and a backtrace to
//! hilog before the process aborts. By default a panic in a `cdylib`/`staticlib`
//! on OHOS prints to stderr, which is not visible via `hilog`, so a crash looks
//! like an unexplained SIGABRT.

use std::ffi::{CString, c_char};
use std::os::raw::c_int;

// Values from OHOS `hilog/log.h`.
const LOG_APP: c_int = 0;
const LOG_DEBUG: c_int = 3;
const LOG_INFO: c_int = 4;
const LOG_WARN: c_int = 5;
const LOG_ERROR: c_int = 6;
const LOG_DOMAIN: u32 = 0x0000;

unsafe extern "C" {
    /// `int OH_LOG_Print(LogType, LogLevel, unsigned int domain, const char* tag,
    ///                   const char* fmt, ...)`
    fn OH_LOG_Print(
        log_type: c_int,
        level: c_int,
        domain: u32,
        tag: *const c_char,
        fmt: *const c_char,
        ...
    ) -> c_int;
}

/// Write one line to hilog. `msg` may contain NUL-free UTF-8; invalid input is
/// replaced rather than panicking (a panicking logger would be fatal).
pub fn hilog(level: c_int, msg: &str) {
    let tag = CString::new("MaterialCraft").unwrap_or_default();
    // `%{public}s` keeps the payload visible in `hilog` output; the default
    // `%s` is redacted as `<private>` in release builds.
    let fmt = CString::new("%{public}s").unwrap_or_default();
    let text = CString::new(msg).unwrap_or_else(|e| {
        let fallback = format!("<log message contained NUL: {} bytes>", e.into_vec().len());
        CString::new(fallback).unwrap_or_default()
    });
    unsafe {
        OH_LOG_Print(
            LOG_APP,
            level,
            LOG_DOMAIN,
            tag.as_ptr(),
            fmt.as_ptr(),
            text.as_ptr(),
        );
    }
}

struct HiLog;

impl log::Log for HiLog {
    fn enabled(&self, _metadata: &log::Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &log::Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let level = match record.level() {
            log::Level::Error => LOG_ERROR,
            log::Level::Warn => LOG_WARN,
            log::Level::Info => LOG_INFO,
            log::Level::Debug | log::Level::Trace => LOG_DEBUG,
        };
        hilog(level, &format!("[{}] {}", record.level(), record.args()));
    }

    fn flush(&self) {}
}

static LOGGER: HiLog = HiLog;

/// Install the hilog sink and the panic hook. Safe to call more than once; only
/// the first call takes effect (`set_logger` fails on the second).
pub fn init() {
    let _ = log::set_logger(&LOGGER);
    log::set_max_level(log::LevelFilter::Debug);

    std::panic::set_hook(Box::new(|info| {
        // `info` already contains the message plus source location when the
        // panic came from a `panic!`/`unwrap` site.
        hilog(LOG_ERROR, &format!("PANIC: {info}"));
        let backtrace = std::backtrace::Backtrace::force_capture();
        hilog(LOG_ERROR, &format!("PANIC BACKTRACE:\n{backtrace}"));
    }));
}
