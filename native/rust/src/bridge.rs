//! Bridge between ArkTS platform and Rust worker via C++ N-API.
use std::sync::{
    Mutex, OnceLock,
    atomic::{AtomicU64, Ordering},
    mpsc,
};

pub type Notify = extern "C" fn(u64, *const u8, usize, *const u8, usize);

static NOTIFY: OnceLock<Notify> = OnceLock::new();
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

pub type Reply = Result<(String, Vec<u8>), String>;

struct PendingEntry {
    reply: mpsc::Sender<Reply>,
}
static PENDING: OnceLock<Mutex<std::collections::HashMap<u64, PendingEntry>>> = OnceLock::new();

fn pending() -> &'static Mutex<std::collections::HashMap<u64, PendingEntry>> {
    PENDING.get_or_init(|| Mutex::new(std::collections::HashMap::new()))
}

/// Install the platform notify callback.
///
/// Returns `Err(())` when a callback was already installed — `mc_init` can run
/// more than once if the page is recreated (hot reload, ability restart), and
/// the second `OnceLock::set` would otherwise be silently dropped.
pub fn init(notify: Notify) -> Result<(), ()> {
    NOTIFY.set(notify).map_err(|_| ())
}

pub fn notify(id: u64, kind: &str, text: &str, data: &[u8]) {
    if let Some(f) = NOTIFY.get() {
        let message = serde_json::json!({"kind": kind, "text": text}).to_string();
        f(
            id,
            message.as_ptr(),
            message.len(),
            data.as_ptr(),
            data.len(),
        );
    }
}

/// Send a request to the platform and wait for reply (blocking).
pub fn request(kind: &str, text: &str, data: &[u8]) -> Reply {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let (tx, rx) = mpsc::channel();
    {
        let mut map = pending().lock().unwrap_or_else(|p| p.into_inner());
        map.insert(id, PendingEntry { reply: tx });
    }
    notify(id, kind, text, data);
    rx.recv().unwrap_or_else(|_| Err("platform disconnected".into()))
}

/// Reply to a platform request.
pub fn reply(id: u64, ok: bool, text: String) {
    if let Some(entry) = pending()
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .remove(&id)
    {
        let result = if ok {
            Ok((text, Vec::new()))
        } else {
            Err(text)
        };
        let _ = entry.reply.send(result);
    }
}

/// Handle a command string from the platform.
pub fn handle_command(cmd: &str) {
    // Commands are fire-and-forget; no reply expected
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    notify(id, "command", cmd, &[]);
}
