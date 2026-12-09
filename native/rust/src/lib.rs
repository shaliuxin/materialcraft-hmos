//! HarmonyOS FFI boundary for MaterialCraft.
//! The editor and all algorithms remain safe Rust; only the surface bridge is unsafe.
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unimplemented,
    clippy::todo,
    clippy::unreachable
)]

mod bridge;
mod input;
mod logging;
mod render;
mod startup;

use serde::Deserialize;
use std::{
    sync::{OnceLock, mpsc},
    time::Duration,
};

#[derive(Deserialize)]
struct Config {
    files: String,
    #[serde(default)]
    documents: String,
    #[serde(default = "default_scale")]
    scale: f32,
    #[serde(default)]
    language: String,
    #[serde(default, rename = "deviceType")]
    device_type: String,
    #[serde(default, rename = "widthVp")]
    width_vp: f32,
}

fn default_scale() -> f32 { 1.0 }

enum Message {
    Attach(usize, u32, u32),
    Resize(u32, u32),
    Detach,
    Frame,
    Active(bool),
    Input(input::Input),
    CloseRequest,
    Command { id: String, params: String },
}

static SENDER: OnceLock<mpsc::Sender<Message>> = OnceLock::new();
static RUNNING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn send(msg: Message) {
    if let Some(tx) = SENDER.get() {
        let _ = tx.send(msg);
    }
}

// ---- FFI exports (called from C++ bridge) ----

/// Initialize the native worker thread. Returns true on success.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mc_init(ptr: *const u8, len: usize, notify: bridge::Notify) -> bool {
    logging::init();
    log::info!("MaterialCraft: mc_init entry (len={len})");

    log::info!("MaterialCraft: step 1 - bridge::init");
    match bridge::init(notify) {
        Ok(()) => log::info!("MaterialCraft: step 1 ok"),
        Err(()) => log::warn!("MaterialCraft: step 1 - notify already set (mc_init called twice)"),
    }

    log::info!("MaterialCraft: step 2 - validate config ptr");
    if ptr.is_null() {
        log::error!("MaterialCraft: mc_init got null config pointer");
        return false;
    }
    let config_bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    let config_str = match std::str::from_utf8(config_bytes) {
        Ok(s) => s,
        Err(e) => {
            log::error!("MaterialCraft: invalid UTF-8 in config: {e}");
            return false;
        }
    };
    log::info!("MaterialCraft: step 3 - config = {config_str}");

    let config: Config = match serde_json::from_str(config_str) {
        Ok(c) => c,
        Err(e) => {
            log::error!("MaterialCraft: failed to parse config: {e}");
            return false;
        }
    };
    log::info!("MaterialCraft: step 4 - config parsed");

    let (tx, rx) = mpsc::channel::<Message>();
    if SENDER.set(tx).is_err() {
        log::warn!("MaterialCraft: SENDER already set; reusing previous worker channel");
    }
    RUNNING.store(true, std::sync::atomic::Ordering::SeqCst);

    log::info!("MaterialCraft: step 5 - spawning worker");
    std::thread::spawn(move || {
        worker_loop(rx, config);
    });

    log::info!("MaterialCraft: mc_init done");
    true
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn mc_attach(window: usize, w: u32, h: u32) {
    send(Message::Attach(window, w, h));
}

#[unsafe(no_mangle)]
pub extern "C" fn mc_resize(w: u32, h: u32) {
    send(Message::Resize(w, h));
}

#[unsafe(no_mangle)]
pub extern "C" fn mc_detach() {
    send(Message::Detach);
}

#[unsafe(no_mangle)]
pub extern "C" fn mc_frame() {
    send(Message::Frame);
}

#[unsafe(no_mangle)]
pub extern "C" fn mc_active(active: bool) {
    send(Message::Active(active));
}

#[unsafe(no_mangle)]
pub extern "C" fn mc_close() {
    RUNNING.store(false, std::sync::atomic::Ordering::SeqCst);
    send(Message::Detach);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn mc_input(ptr: *const u8, len: usize) {
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    if let Ok(input) = serde_json::from_slice::<input::Input>(bytes) {
        send(Message::Input(input));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn mc_reply(
    id: u64, ok: bool,
    text_ptr: *const u8, text_len: usize,
    _data_ptr: *const u8, _data_len: usize,
) {
    let text = if text_ptr.is_null() {
        String::new()
    } else {
        let slice = unsafe { std::slice::from_raw_parts(text_ptr, text_len) };
        String::from_utf8_lossy(slice).into_owned()
    };
    bridge::reply(id, ok, text);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn mc_open(
    name_ptr: *const u8, name_len: usize,
    data_ptr: *const u8, data_len: usize,
) {
    let name = if name_ptr.is_null() {
        String::new()
    } else {
        let slice = unsafe { std::slice::from_raw_parts(name_ptr, name_len) };
        String::from_utf8_lossy(slice).into_owned()
    };
    let data = if data_ptr.is_null() {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(data_ptr, data_len) }.to_vec()
    };
    // Forward to bridge as an open-file request
    let _ = bridge::request("open_file", &name, &data);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn mc_drop(
    name_ptr: *const u8, name_len: usize,
    data_ptr: *const u8, data_len: usize,
    _x: f32, _y: f32,
) {
    let name = if name_ptr.is_null() {
        String::new()
    } else {
        let slice = unsafe { std::slice::from_raw_parts(name_ptr, name_len) };
        String::from_utf8_lossy(slice).into_owned()
    };
    let data = if data_ptr.is_null() {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(data_ptr, data_len) }.to_vec()
    };
    let _ = bridge::request("drop_file", &name, &data);
}

#[unsafe(no_mangle)]
pub extern "C" fn mc_command(ptr: *const u8, len: usize) {
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    if let Ok(cmd) = std::str::from_utf8(bytes) {
        bridge::handle_command(cmd);
    }
}

/// Request a host window close. Injected on the next frame so the app's unsaved-changes prompt
/// can run; the app confirms (or the host proceeds) and then the platform terminates.
#[unsafe(no_mangle)]
pub extern "C" fn mc_request_close() {
    send(Message::CloseRequest);
}

/// Run an engine command (e.g. `file.open`, `file.save`) with a JSON params object on the worker.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mc_run(
    id_ptr: *const u8,
    id_len: usize,
    params_ptr: *const u8,
    params_len: usize,
) {
    let id = if id_ptr.is_null() {
        String::new()
    } else {
        let slice = unsafe { std::slice::from_raw_parts(id_ptr, id_len) };
        String::from_utf8_lossy(slice).into_owned()
    };
    let params = if params_ptr.is_null() {
        String::new()
    } else {
        let slice = unsafe { std::slice::from_raw_parts(params_ptr, params_len) };
        String::from_utf8_lossy(slice).into_owned()
    };
    send(Message::Command { id, params });
}

// ---- Worker loop ----

fn worker_loop(rx: mpsc::Receiver<Message>, config: Config) {
    log::info!("MaterialCraft worker starting (device: {}, scale: {})",
               config.device_type, config.scale);

    // OHOS PORT FIX: upstream resolves user data to `$HOME/Documents/MaterialCraft/<sub>`
    // (user_directory.rs). On OHOS the process HOME is unset/read-only, so every write there
    // fails with "permission denied" (the status bar showed "Autosave failed: permission denied").
    // `data_root::install` is the documented hook ("only the desktop app calls this, once,
    // before any window"); point it at the sandbox `files` dir from the ArkTS config so
    // autosave/settings have a writable home.
    let data_root = std::path::PathBuf::from(&config.files);
    match materialcraft_ui_egui::data_root::install(data_root.clone()) {
        Ok(()) => log::info!("MaterialCraft data root installed: {}", data_root.display()),
        Err(e) => log::error!("MaterialCraft data root install failed: {e}"),
    }

    let scale = if config.scale.is_finite() && config.scale > 0.0 {
        config.scale
    } else {
        1.0
    };

    let mut gpu = render::GpuRender::new();
    gpu.set_language(config.language.clone());
    let mut input_state = input::State::default();
    let mut attached = false;
    let mut active = true;
    let mut first_frame = startup::FirstFrame::new();
    // The real editor app. Created on the worker; the frame loop drives step/draw on it.
    let mut app: Option<materialcraft_ui_egui::MaterialCraftApp> = None;

    // egui reports seconds since the Context was created. Seed from a monotonic clock so the
    // first frame does not compute a huge dt.
    let started = std::time::Instant::now();

    while RUNNING.load(std::sync::atomic::Ordering::SeqCst) {
        match rx.recv_timeout(Duration::from_millis(16)) {
            Ok(Message::Attach(window, w, h)) => {
                match gpu.attach(window, w, h) {
                    Ok(()) => {
                        attached = true;
                        first_frame.invalidate();
                        log::info!("MaterialCraft attached: {}x{}", w, h);
                        render::request_vsync();
                    }
                    Err(e) => {
                        log::error!("MaterialCraft attach failed: {e}");
                    }
                }
            }
            Ok(Message::Resize(w, h)) => {
                gpu.resize(w, h);
                if attached {
                    render::request_vsync();
                }
            }
            Ok(Message::Detach) => {
                gpu.detach();
                attached = false;
            }
            Ok(Message::Input(input)) => {
                gpu.push_input(input);
            }
            Ok(Message::Active(flag)) => {
                active = flag;
            }
            Ok(Message::CloseRequest) => {
                gpu.request_close();
                if attached {
                    render::request_vsync();
                }
            }
            Ok(Message::Command { id, params }) => {
                gpu.push_command(id, params);
                if attached {
                    render::request_vsync();
                }
            }
            Ok(Message::Frame) => {
                if attached && active {
                    let painted = gpu.render_frame(&mut app, &mut input_state, scale, started.elapsed().as_secs_f64());
                    if painted {
                        first_frame.update(true);
                    }
                    // Re-arm the loop: schedule the next vsync tick so the editor keeps
                    // animating. The C++ side guards against duplicate pending frames.
                    render::request_vsync();
                }
            }
            _ => {}
        }
    }

    gpu.detach();
    log::info!("MaterialCraft worker stopped");
}
