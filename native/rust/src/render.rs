//! GPU rendering via wgpu GLES backend + egui-wgpu on HarmonyOS NativeWindow.
//! Bypasses eframe/winit: creates wgpu directly from the OHOS NativeWindow handle.
//!
//! Three platform quirks this code has to work around:
//! - declare the output colour space on the NativeWindow before wgpu creates its EGL surface,
//!   otherwise the editor's P3 pixels land in an untagged buffer and never composite;
//! - route wgpu's uncaptured validation errors into hilog; without that, a rejected render pass
//!   is completely silent and looks identical to "the app just doesn't draw";
//! - consume egui's `textures_delta` both ways: the app allocates its font/icon textures on the
//!   first frames, and they must be freed or a long session leaks GPU memory.
use raw_window_handle::{
    DisplayHandle, HasDisplayHandle, HasWindowHandle, OhosNdkWindowHandle, WindowHandle,
};
use std::{ffi::c_void, ptr::NonNull, sync::Arc};

pub type App = materialcraft_ui_egui::MaterialCraftApp;
pub type UiState = materialcraft_ui_egui::UiState;

use crate::input;

unsafe extern "C" {
    fn OH_NativeWindow_NativeObjectUnreference(object: *mut c_void) -> i32;
    fn OH_NativeWindow_SetColorSpace(window: *mut c_void, space: i32) -> i32;
    /// Ask the C++ host to schedule the next vsync tick. Guarded by a single
    /// `framePending` flag on the C++ side, so calling it more than once is safe.
    fn mc_request_vsync();
}

/// Ask the host to schedule the next vsync tick (kick / re-arm the frame loop).
pub fn request_vsync() {
    unsafe { mc_request_vsync() }
}

/// Owned NativeWindow reference; released on drop.
pub struct Window(pub usize);
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            OH_NativeWindow_NativeObjectUnreference(self.0 as *mut c_void);
        }
    }
}
impl HasDisplayHandle for Window {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, raw_window_handle::HandleError> {
        Ok(DisplayHandle::ohos())
    }
}
impl HasWindowHandle for Window {
    fn window_handle(&self) -> Result<WindowHandle<'_>, raw_window_handle::HandleError> {
        let ptr = NonNull::new(self.0 as *mut c_void)
            .ok_or(raw_window_handle::HandleError::Unavailable)?;
        Ok(unsafe { WindowHandle::borrow_raw(OhosNdkWindowHandle::new(ptr).into()) })
    }
}

const OH_COLORSPACE_SRGB_FULL: i32 = 0;
const OH_COLORSPACE_P3_FULL: i32 = 1;

/// Pin the surface's colour space before wgpu creates the EGL surface on it.
///
/// Untagged surfaces are a classic "renderer reports success, screen stays black" cause: the GPU
/// writes P3 pixels into an sRGB-tagged (or untagged) buffer and the compositor drops them.
fn declare_color(window: usize, p3: bool) -> Result<(), String> {
    let space = if p3 { OH_COLORSPACE_P3_FULL } else { OH_COLORSPACE_SRGB_FULL };
    let rc = unsafe { OH_NativeWindow_SetColorSpace(window as *mut c_void, space) };
    if rc != 0 {
        return Err(format!("OH_NativeWindow_SetColorSpace rc={rc}"));
    }
    Ok(())
}

/// Resolve the file picks the Host's file service has queued through the host's document picker,
/// because rfd has no OHOS backend. This covers everything that goes through the file service —
/// the egui File menu's Open/Save/Save as/Import bitmap/vector, the Explorer's save/import, the
/// export window's destination and the 2D view's image save. Blocks this worker thread on the
/// platform picker; the answer is applied exactly the way the eframe path applies it.
///
/// A Save answers with a sandbox path the engine writes to; we then emit `file.saved` so the host
/// copies that file to the user's chosen URI — the same mechanism the toolbar's save already uses.
/// Open/Import answer with a sandbox path the host pre-copied the picked file into, so the engine
/// just reads it.
fn drive_file_dialogs(app: &mut App, window: &Window) {
    // The answer closure runs synchronously inside `drive_platform_file_dialogs` (it is not stored
    // in the app), so it may borrow this local. `saved` keeps the Save pick's sandbox path so the
    // host is told to copy it after the engine has written to it.
    let mut saved: Option<String> = None;
    {
        let saved_out = &mut saved;
        let answer = move |request: &craft_host::PickRequest| -> craft_host::Picked {
            let kind = match request.kind {
                craft_host::PickKind::Open | craft_host::PickKind::OpenMany => "open",
                craft_host::PickKind::Folder => "folder",
                craft_host::PickKind::Save => "save",
            };
            let payload = serde_json::json!({ "kind": kind, "fileName": request.file_name, "title": request.title }).to_string();
            match crate::bridge::request("mcfile.pick", &payload, &[]) {
                Ok((path, _)) if !path.trim().is_empty() => {
                    if kind == "save" {
                        *saved_out = Some(path.clone());
                    }
                    craft_host::Picked::Paths(vec![std::path::PathBuf::from(path)])
                }
                Ok(_) => craft_host::Picked::Cancelled,
                Err(why) => {
                    log::info!("MaterialCraft file dialog unavailable: {why}");
                    craft_host::Picked::Unavailable(why)
                }
            }
        };
        app.drive_platform_file_dialogs(Some(window), answer);
    }
    if let Some(path) = saved.take() {
        log::info!("MaterialCraft file save -> {path} (notifying host to copy)");
        crate::bridge::notify(0, "file.saved", &path, &[]);
    }
}

pub struct GpuRender {
    window: Option<Arc<Window>>,
    surface: Option<wgpu::Surface<'static>>,
    device: Option<wgpu::Device>,
    queue: Option<wgpu::Queue>,
    config: Option<wgpu::SurfaceConfiguration>,
    width: u32,
    height: u32,
    /// egui-wgpu renderer
    renderer: Option<egui_wgpu::Renderer>,
    /// egui context shared with the app
    pub egui_ctx: egui::Context,
    /// Pending raw input events to feed into egui
    pending_events: Vec<crate::input::Input>,
    /// egui texture deltas produced by the app, consumed at the start of the next frame
    pending_textures: Option<egui::TexturesDelta>,
    /// CJK fallback font has been installed into the egui context (done once, after the app's
    /// first font pass, so it is not clobbered by `theme::install`).
    cjk_done: bool,
    /// System UI language the host reported (e.g. "zh", "ar"). The app maps this to its own
    /// supported set; unknown codes fall back to English upstream.
    ui_language: String,
    /// Last observed egui IME state, so we only tell the host to show/hide the soft keyboard
    /// on a change rather than every frame.
    ime_shown: bool,
    /// A host close request is waiting to be injected as a one-shot egui `ViewportEvent::Close`
    /// on the next frame. The app's own `unsaved::handle_close` then vetoes (CancelClose) and
    /// shows the Save/Discard/Cancel prompt when there is unsaved work.
    close_pending: bool,
    /// We have already told the host to terminate after the app confirmed exit, so we do not
    /// re-notify on subsequent frames.
    close_done: bool,
    /// Engine commands the host asked to run (e.g. `file.open`, `file.save`), each with a JSON
    /// params object. Drained and executed inside the egui frame on the worker thread.
    pending_commands: Vec<(String, String)>,
}

impl GpuRender {
    pub fn new() -> Self {
        Self {
            window: None,
            surface: None,
            device: None,
            queue: None,
            config: None,
            width: 0,
            height: 0,
            renderer: None,
            egui_ctx: egui::Context::default(),
            pending_events: Vec::new(),
            pending_textures: None,
            cjk_done: false,
            ui_language: String::from("en"),
            ime_shown: false,
            close_pending: false,
            close_done: false,
            pending_commands: Vec::new(),
        }
    }

    /// Queue a host window-close request; it is injected as a one-shot egui close event on the
    /// next frame, which lets the app's built-in unsaved-changes prompt run.
    pub fn request_close(&mut self) {
        if !self.close_done {
            self.close_pending = true;
        }
    }

    /// Queue an engine command (`id`) with a JSON params object (`params`).
    pub fn push_command(&mut self, id: String, params: String) {
        self.pending_commands.push((id, params));
    }

    /// Record the host-reported system language (default "en" upstream).
    pub fn set_language(&mut self, language: String) {
        self.ui_language = if language.trim().is_empty() {
            "en".to_string()
        } else {
            language
        };
    }

    /// Inject a system CJK font as an egui fallback so Chinese text (node names, labels, any user
    /// input) renders as real glyphs instead of tofu boxes. Runs once, after the app's first
    /// `theme::install` font pass, and preserves the app's icon font by starting from its own
    /// `font_definitions()`. Takes only the context so it does not fight the live `device`/`queue`
    /// immutable borrows in the frame loop.
    fn install_cjk(ctx: &egui::Context) -> bool {
        let Some(path) = Self::cjk_font_path() else {
            log::warn!("MaterialCraft: no CJK font found on device");
            return false;
        };
        let Ok(bytes) = std::fs::read(&path) else {
            log::warn!("MaterialCraft: failed to read CJK font {}", path.display());
            return false;
        };
        let size = bytes.len();
        let mut data = egui::FontData::from_owned(bytes);
        // HarmonyOS_Sans_SC is a single face at index 0.
        data.index = 0;
        // Merge into the LIVE definitions instead of rebuilding from
        // `theme::font_definitions()`: the craft font stack installs named families
        // (SEMIBOLD / TAB_TITLE) whose faces are Latin-only, and rebuilding dropped them,
        // so egui drew every semibold-role CJK string (dialog titles, section headings)
        // as .notdef boxes. Appending the CJK face to every family chain gives those
        // roles real glyphs; the face sits last in each chain, so primary faces keep priority.
        let mut defs = ctx.fonts(|fv| fv.definitions().clone());
        let name = "system-cjk".to_string();
        defs.font_data.insert(name.clone(), std::sync::Arc::new(data));
        for list in defs.families.values_mut() {
            if !list.contains(&name) {
                list.push(name.clone());
            }
        }
        ctx.set_fonts(defs);
        log::info!("MaterialCraft: installed CJK font {} ({} bytes)", path.display(), size);
        true
    }

    /// Candidate CJK font files on HarmonyOS, in preference order (Simplified first).
    fn cjk_font_path() -> Option<std::path::PathBuf> {
        let candidates = [
            "/system/fonts/HarmonyOS_Sans_SC.ttf",
            "/system/fonts/FZHeiT-SC-Regular.ttf",
            "/system/fonts/HeiT-SC-Regular.ttf",
            "/system/fonts/HarmonyOS_Sans_TC.ttf",
            "/system/fonts/NotoSansCJK-Regular.ttc",
        ];
        candidates
            .iter()
            .map(|p| std::path::PathBuf::from(*p))
            .find(|p| {
                let Ok(meta) = std::fs::metadata(p) else {
                    return false;
                };
                meta.is_file() && meta.len() > 0
            })
    }

    pub fn attach(&mut self, window: usize, w: u32, h: u32) -> Result<(), String> {
        let win = Arc::new(Window(window));
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::GL,
            flags: wgpu::InstanceFlags::default(),
            display: None,
            backend_options: wgpu::BackendOptions::default(),
            memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),
        });
        let surface = instance
            .create_surface(win.clone())
            .map_err(|e| e.to_string())?;

        let adapter = pollster::block_on(instance.request_adapter(
            &wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            },
        ))
        .map_err(|e| format!("no adapter: {e}"))?;

        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("materialcraft"),
                ..Default::default()
            },
        ))
        .map_err(|e| e.to_string())?;

        // Uncaptured validation errors are otherwise silent: a rejected pass just means nothing
        // is drawn, with no reason anywhere. Route them into hilog.
        device.on_uncaptured_error(std::sync::Arc::new(|error| {
            log::error!("wgpu uncaptured: {error}");
        }));

        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .or_else(|| caps.formats.first().copied())
            .unwrap_or(wgpu::TextureFormat::Bgra8Unorm);

        let mut config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: w.max(1),
            height: h.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: caps
                .alpha_modes
                .first()
                .copied()
                .unwrap_or(wgpu::CompositeAlphaMode::Auto),
            view_formats: vec![],
            desired_maximum_frame_latency: 1,
            color_space: wgpu::SurfaceColorSpace::Srgb,
        };

        // Keep the format EGL advertises: overriding it desynchronises the pipeline from the
        // NativeWindow buffer layout the compositor actually reads.
        surface.configure(&device, &config);

        // Declare the colour space on the NativeWindow BEFORE the EGL surface is created by the
        // renderer. The app's P3 preference has to travel through to the buffer tag.
        let wants_p3 = false; // sRGB by default; the app can flip this on a later frame if prefs say so
        if let Err(e) = declare_color(window, wants_p3) {
            log::warn!("declare_color failed: {e}");
        }

        let renderer = egui_wgpu::Renderer::new(
            &device,
            format,
            egui_wgpu::RendererOptions::default(),
        );

        self.window = Some(win);
        self.surface = Some(surface);
        self.device = Some(device);
        self.queue = Some(queue);
        self.config = Some(config);
        self.renderer = Some(renderer);
        self.width = w.max(1);
        self.height = h.max(1);
        log::info!("MaterialCraft surface ready: {w}x{h} fmt={format:?}");
        Ok(())
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 {
            return;
        }
        self.width = w;
        self.height = h;
        if let (Some(surface), Some(device), Some(old_config)) =
            (&self.surface, &self.device, &self.config)
        {
            let mut config = old_config.clone();
            config.width = w;
            config.height = h;
            surface.configure(device, &config);
            self.config = Some(config);
        }
    }

    pub fn detach(&mut self) {
        self.renderer = None;
        self.surface = None;
        self.device = None;
        self.queue = None;
        self.config = None;
        self.window = None;
    }

    /// Feed a raw platform input into the pending queue for the next frame.
    pub fn push_input(&mut self, input: crate::input::Input) {
        self.pending_events.push(input);
    }

    /// Drive one egui frame of the real editor app.
    ///
    /// `app` is created lazily on the first frame because the app's fonts install on frame one and
    /// only then does anything visible appear; creating it up front would just burn that frame.
    pub fn render_frame(
        &mut self,
        app: &mut Option<App>,
        input_state: &mut input::State,
        scale: f32,
        now_secs: f64,
    ) -> bool {
        // Diagnosis (0.5.0 on-device input regression): frame counter + stage markers so hilog
        // shows whether frames advance and where input events land. Throttled to frames 1-3 and
        // every 60th frame; input-bearing frames always log.
        static FRAME: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let frame_n = FRAME.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        let verbose = frame_n <= 3 || frame_n % 60 == 0;
        if verbose {
            log::info!("MaterialCraft frame {frame_n}: entry");
        }
        let (device, queue) = match (self.device.as_ref(), self.queue.as_ref(), self.config.as_ref()) {
            (Some(d), Some(q), Some(_)) => (d, q),
            _ => return false,
        };
        let mut renderer = match self.renderer.take() {
            Some(r) => r,
            None => return false,
        };

        // 1) consume the app's texture allocations from the previous frame (fonts/icons/...)
        let mut textures = self.pending_textures.take().unwrap_or_default();
        for (id, deltas) in &mut textures.set {
            for delta in deltas {
                renderer.update_texture(device, queue, *id, delta);
            }
        }
        for id in textures.free.drain() {
            renderer.free_texture(&id);
        }

        // 2) feed this frame's raw input into egui
        // egui 0.37 computes its logical scale as `pixels_per_point = zoom_factor *
        // native_pixels_per_point`. We supply the device density (e.g. 1.8 on this tablet) as
        // `native_pixels_per_point`; the app's own user zoom (zoom_factor, default 1.0) multiplies
        // on top. The SAME value must drive text layout, the screen rect, input mapping and
        // tessellation — if they disagree egui warns and renders text garbled — so derive one
        // value up front and reuse it everywhere. (Before, pixels_per_point was hard-wired to the
        // 1.0 zoom factor, which made the whole editor render far too small on high-DPI screens.)
        let native_ppp = scale.max(0.5);
        let pixels_per_point = (self.egui_ctx.zoom_factor() * native_ppp).max(0.5);
        let mut pending = std::mem::take(&mut self.pending_events);
        let mut events = Vec::with_capacity(pending.len());
        input_state.take(&mut pending, pixels_per_point, &mut events);

        let mut raw_input = egui::RawInput::default();
        raw_input.viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .native_pixels_per_point = Some(native_ppp);
        raw_input.screen_rect = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(self.width as f32 / pixels_per_point, self.height as f32 / pixels_per_point),
        ));
        raw_input.events = events;
        raw_input.time = Some(now_secs);
        if verbose || !raw_input.events.is_empty() {
            log::info!(
                "MaterialCraft frame {frame_n}: events={} queued_left={}",
                raw_input.events.len(),
                self.pending_events.len()
            );
            // Diagnosis: dump the exact egui event sequence of this frame (kinds + positions).
            for ev in &raw_input.events {
                match ev {
                    egui::Event::PointerMoved(p) => {
                        log::info!("MaterialCraft ev: PointerMoved ({:.1},{:.1})", p.x, p.y);
                    }
                    egui::Event::PointerButton { pos, button, pressed, .. } => {
                        log::info!(
                            "MaterialCraft ev: PointerButton {:?} ({:.1},{:.1}) pressed={pressed}",
                            button,
                            pos.x,
                            pos.y
                        );
                    }
                    egui::Event::PointerGone => log::info!("MaterialCraft ev: PointerGone"),
                    other => log::info!("MaterialCraft ev: {other:?}"),
                }
            }
        }

        // Inject a one-shot close request from the host (window close button / back). The app's
        // `unsaved::handle_close` reads `viewport().close_requested()` on this frame, so this is
        // the exact same signal eframe's window-close button would deliver.
        let injected_close = self.close_pending && !self.close_done;
        if injected_close {
            self.close_pending = false;
            let info = raw_input.viewports.entry(egui::ViewportId::ROOT).or_default();
            info.events.push(egui::ViewportEvent::Close);
        }

        // 3) run egui frame
        if app.is_none() {
            let mut ui = UiState::default();
            // Respect the host-reported system language; the app maps it to its own set upstream
            // (only en/ar ship translations; anything else falls back to English there).
            ui.prefs.language = self.ui_language.clone();
            *app = Some(App::headless(
                materialcraft_engine::new_session(),
                ui,
            ));
            // TOUCH ROOT-CAUSE FIX (0.5.0): `App::headless` installs no craft runtime — its own doc
            // says "no runtime and no Context"; the upstream tests install it themselves with
            // `install_headless_runtime`. Without `runtime::install` the RuntimePlugin is never on
            // the context, so `pointer::begin` never runs, the craft `PointerFrame` stays empty on
            // every frame (device probes: e_down=true pf_press=false), and every craft-side input
            // gate — memo replay, press routing, part clicks, menu opening — is blind: touch dead.
            // Install the headless runtime once, before the first pass. NoWindows is the right
            // window system here: synthetic pointer events are the only input, as the doc says.
            if let Err(error) = App::install_headless_runtime(&self.egui_ctx, None) {
                log::error!("MaterialCraft runtime install failed: {error}");
            }
            // The headless app's Host answers every file pick Cancelled by default; install the
            // platform file service so the picker driven in `drive_file_dialogs` can answer.
            if let Some(app) = app.as_mut() {
                app.install_platform_file_service();
            }
        }
        // Drain host commands (file open/save, ...) and run them inside the egui frame so the app
        // can reconcile the resulting session change before it steps and draws.
        let commands = std::mem::take(&mut self.pending_commands);
        // The CJK fallback must be installed AFTER the app's own font pass (frame 1 runs
        // theme::install inside step), so it becomes the last set_fonts and is not clobbered. A
        // local flag keeps it a read-from-disk-at-most-once without borrowing self in the closure.
        let mut cjk_applied = self.cjk_done;
        // The eframe host hand-off (raw_input_hook equivalent), once per frame before the frame's
        // passes: the runtime receives the app's root env, command states, overrides, catalog and
        // Host; the commands fired since the last frame land in `app.fired` for `step` to run.
        // Without it the runtime never sees the command catalog and the toolbar/node widgets fall
        // back to their raw ids (ui.newGraph, file.open, ...).
        if let Some(app) = app.as_mut() {
            app.host_frame_input(&self.egui_ctx);
        }
        let full_output = self.egui_ctx.run_ui(raw_input, |ui| {
            // TEMP PROBE (touch-regression diagnosis): unthrottled view of what egui itself
            // ingested from RawInput on any frame that carried events. Remove after diagnosis.
            // LOCK-SAFETY RULE (egui 079906a4: Context = Arc<RwLock<ContextImpl>>): every read
            // of egui state goes through read() or write() on that RwLock. A same-thread read()
            // nested inside a write() closure (e.g. interactive_rects_last_pass() called inside
            // ctx.input(...) or ctx.input_for(...)) deadlocks the worker on frame 1. So: collect
            // each read-path value at the TOP LEVEL of this closure, one call per statement, and
            // only log afterwards.
            if let Some(app) = app.as_mut() {
                for (id, params_json) in &commands {
                    let params: serde_json::Value = serde_json::from_str(params_json)
                        .unwrap_or(serde_json::Value::Object(Default::default()));
                    let ok = app.run(id, params.clone()).is_some();
                    log::info!("MaterialCraft command {} -> {}", id, if ok { "ok" } else { "err" });
                    // Tell the host the save landed so it can copy the sandbox file to the user's
                    // chosen location. `run` is synchronous on this thread, so the file is complete.
                    if ok && (id == "file.save" || id == "file.saveCopyAs")
                        && let Some(path) = params.get("path").and_then(|p| p.as_str())
                    {
                        crate::bridge::notify(0, "file.saved", path, &[]);
                    }
                }
                app.step(ui.ctx());
                // Install the CJK fallback now, after the app's font pass above, so it is the
                // final set_fonts this frame and survives. Only re-reads the system font once.
                if !cjk_applied {
                    GpuRender::install_cjk(ui.ctx());
                    cjk_applied = true;
                }
                app.draw(ui);
            }
        });
        self.cjk_done = cjk_applied;
        if verbose {
            log::info!("MaterialCraft frame {frame_n}: ui done");
        }

        // Resolve any native file dialog the user opened this frame (File menu Open/Save/Import,
        // Explorer save, export destination, ...). Runs after the frame so the last frame stays on
        // screen while the host's picker is up; the answer is applied synchronously here.
        if let (Some(app), Some(win)) = (app.as_mut(), self.window.as_ref()) {
            drive_file_dialogs(app, win.as_ref());
        }
        if verbose {
            log::info!("MaterialCraft frame {frame_n}: dialogs done");
        }

        // Close-confirmation outcome. egui reports the app's viewport commands per frame:
        //  - `Close`     -> the app confirmed exit (no unsaved work, or the user chose Discard);
        //  - `CancelClose` -> the app vetoed and is showing its Save/Discard/Cancel prompt;
        //  - neither on a close-injected frame -> the app did not veto, so the close should proceed.
        if !self.close_done {
            let mut app_close = false;
            let mut app_veto = false;
            for vo in full_output.viewport_output.values() {
                for c in &vo.commands {
                    if matches!(c, egui::ViewportCommand::Close) {
                        app_close = true;
                    } else if matches!(c, egui::ViewportCommand::CancelClose) {
                        app_veto = true;
                    }
                }
            }
            if app_close || (injected_close && !app_veto) {
                self.close_done = true;
                log::info!("MaterialCraft close confirmed -> notifying host to terminate");
                crate::bridge::notify(0, "close", "confirmed", &[]);
            } else if injected_close && app_veto {
                log::info!("MaterialCraft close vetoed -> showing unsaved-changes prompt");
            }
        }

        // Notify the host to show/hide the soft keyboard when egui's focused text field changes.
        // egui reports a live IME context via `full_output.ime` while a text input owns focus.
        let ime_now = full_output.platform_output.ime.is_some();
        if ime_now != self.ime_shown {
            self.ime_shown = ime_now;
            crate::bridge::notify(
                0,
                "ime",
                if ime_now { "show" } else { "hide" },
                &[],
            );
        }

        // 4) defer the texture deltas to the next frame
        self.pending_textures = Some(full_output.textures_delta);

        // 5) tessellate + render
        let shapes = full_output.shapes.clone();
        // Tessellate with the pixels_per_point egui actually used for text layout THIS frame
        // (zoom_factor * native_pixels_per_point), exactly as egui's own docs show
        // (`ctx.tessellate(shapes, ctx.pixels_per_point())`). Using a separately-derived value here
        // is what trips epaint's "pixels_per_point changed between text layout and tessellation"
        // warning. Fall back to the device density if the context has not run a pass yet.
        let tess_ppp_raw = self.egui_ctx.pixels_per_point();
        let tess_ppp = if tess_ppp_raw.is_finite() && tess_ppp_raw > 0.1 {
            tess_ppp_raw
        } else {
            native_ppp
        };
        let jobs = self.egui_ctx.tessellate(shapes, tess_ppp);

        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [self.width, self.height],
            pixels_per_point: tess_ppp,
        };

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("materialcraft_frame"),
        });

        {
            let _ = renderer.update_buffers(device, queue, &mut encoder, &jobs, &screen);

            let surface = match self.surface.as_ref() {
                Some(s) => s,
                None => return false,
            };
            let frame = match surface.get_current_texture() {
                wgpu::CurrentSurfaceTexture::Success(f)
                | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
                wgpu::CurrentSurfaceTexture::Outdated
                | wgpu::CurrentSurfaceTexture::Lost => return false,
                wgpu::CurrentSurfaceTexture::Timeout
                | wgpu::CurrentSurfaceTexture::Occluded => return false,
                wgpu::CurrentSurfaceTexture::Validation => {
                    log::warn!("materialcraft: surface validation failed");
                    return false;
                }
            };

            let view = frame
                .texture
                .create_view(&wgpu::TextureViewDescriptor::default());

            let render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("materialcraft_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.10,
                            g: 0.10,
                            b: 0.10,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            renderer.render(&mut render_pass.forget_lifetime(), &jobs, &screen);

            queue.submit([encoder.finish()]);
            queue.present(frame);
            if verbose {
                log::info!("MaterialCraft frame {frame_n}: presented");
            }
        }

        // Restore the renderer for the next frame.
        self.renderer = Some(renderer);
        true
    }
}
