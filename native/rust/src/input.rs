//! Platform input → egui events.
//! Mirrors the mapping proven on device in SolidCraft (2026-11-03), which fixed the
//! "menu/ribbon clicks don't register" and "wheel zoom dead" symptoms that a naive
//! down/up-only mapping produces.
use egui::{Event, ImeEvent, Key, Modifiers, PointerButton, Pos2, TouchDeviceId, TouchId, TouchPhase};
use serde::Deserialize;
use std::collections::BTreeMap;

/// OHOS reports ~6 units per wheel notch; egui's standard notch is ~50 points. Multiply by 8.
const WHEEL_POINTS_PER_UNIT: f32 = 8.0;

/// Platform coords arrive in physical pixels from the C++ bridge; egui events are in points.
#[derive(Deserialize, Default, Debug, Clone)]
pub struct Contact {
    pub id: u64,
    pub x: f32,
    pub y: f32,
    /// True when the contact is the one that just lifted (its last position). Only that contact
    /// carries a usable position on the UP event; the rest are already gone from `points`.
    #[serde(default)]
    pub up: i32,
}

#[derive(Deserialize, Default, Debug, Clone)]
pub struct Input {
    pub kind: String,
    #[serde(default)]
    pub points: Vec<Contact>,
    #[serde(default)]
    pub zoom: f32,
    #[serde(default)]
    pub dx: f32,
    #[serde(default)]
    pub dy: f32,
    #[serde(default)]
    pub action: i32, // 0 down, 1 up, 2 move, 3 cancel
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub y: f32,
    /// Which mouse button (1 = right, 2 = middle, else primary).
    #[serde(default)]
    pub button: i32,
    #[serde(default)]
    pub code: i32,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub ctrl: bool,
    #[serde(default)]
    pub shift: bool,
    #[serde(default)]
    pub alt: bool,
    /// IME sub-op: commit / preedit / delete / enter (only for kind == "ime").
    #[serde(default)]
    pub op: String,
    #[serde(default)]
    pub up: i32,
    /// IME delete length in characters (kind == "ime", op == "delete").
    #[serde(default)]
    pub len: i32,
}

/// Tracks pointer/touch continuity across frames so we can synthesise the release event egui needs.
#[derive(Default)]
pub struct State {
    pressed: Option<PointerButton>,
    last_pointer: Option<Pos2>,
    touches: BTreeMap<u64, Pos2>,
    touch_pointer: Option<u64>,
    pub modifiers: Modifiers,
}

impl State {
    fn move_pointer(&mut self, pos: Pos2, events: &mut Vec<Event>) {
        self.last_pointer = Some(pos);
        events.push(Event::PointerMoved(pos));
    }

    /// Drop every held pointer. Emitted on window blur or an explicit cancel.
    pub fn cancel(&mut self, events: &mut Vec<Event>) {
        let release = self.pressed.take().zip(self.last_pointer.take());
        self.touches.clear();
        self.touch_pointer = None;
        self.modifiers = Modifiers::NONE;
        if let Some((button, pos)) = release {
            events.push(Event::PointerButton {
                pos,
                button,
                pressed: false,
                modifiers: self.modifiers,
            });
        }
        events.push(Event::PointerGone);
    }

    /// Convert a batch of raw platform inputs into egui events.
    ///
    /// Used by the render loop where events have been queued as raw JSON payloads.
    pub fn take(&mut self, inputs: &mut Vec<Input>, scale: f32, events: &mut Vec<Event>) {
        for input in inputs.drain(..) {
            self.push(input, scale, events);
        }
    }

    /// Convert one platform input into egui events.
    ///
    /// `scale` is physical-px per point; callers must pass a finite positive value.
    pub fn push(&mut self, input: Input, scale: f32, events: &mut Vec<Event>) {
        // Soft-keyboard IME comes through the HarmonyOS InputMethod framework, not raw key
        // events, and carries no coordinates. It must be handled before the coordinate checks
        // or it would be dropped as invalid input.
        if input.kind == "ime" {
            push_ime(self, input, events);
            return;
        }
        if input.kind == "blur" {
            self.cancel(events);
            return;
        }
        if !input.x.is_finite() || !input.y.is_finite() || !scale.is_finite() || scale <= 0.0 {
            return;
        }
        if input.kind == "key" {
            let old = self.modifiers;
            self.modifiers = Modifiers {
                ctrl: input.ctrl,
                shift: input.shift,
                alt: input.alt,
                command: input.ctrl,
                ..Default::default()
            };
            if old != self.modifiers {
                events.push(Event::ModifiersChanged(self.modifiers));
            }
        }
        let pos = Pos2::new(input.x / scale, input.y / scale);
        // Diagnosis (0.5.0 on-device input regression): log every converted input position so
        // hilog shows exactly where egui thinks the platform touch landed.
        log::info!(
            "MaterialCraft input kind={} pos=({:.1},{:.1}) scale={:.2} pts={}",
            input.kind,
            pos.x,
            pos.y,
            scale,
            input.points.len()
        );
        match input.kind.as_str() {
            "touch" => {
                let next: BTreeMap<u64, Pos2> = input
                    .points
                    .iter()
                    .map(|p| (p.id, Pos2::new(p.x / scale, p.y / scale)))
                    .collect();
                // Lift position: the bridge puts it in the top-level x/y because the lifted
                // contact isn't in `points` (Rust infers the lift from "this id vanished").
                let up_pos = if input.up != 0 {
                    Some(Pos2::new(input.x / scale, input.y / scale))
                } else {
                    None
                };
                for (&id, &p) in &self.touches {
                    if !next.contains_key(&id) {
                        let pos = up_pos.unwrap_or(p);
                        events.push(Event::Touch {
                            device_id: TouchDeviceId(0),
                            id: TouchId(id),
                            phase: TouchPhase::End,
                            pos,
                            force: None,
                        });
                        if self.touch_pointer == Some(id) {
                            if let Some(button) = self.pressed.take() {
                                // Move to the lift position first, then release: egui's click test
                                // uses the release-time pointer position, so a missing position
                                // makes `clicked()` permanently false.
                                self.last_pointer = Some(pos);
                                events.push(Event::PointerMoved(pos));
                                events.push(Event::PointerButton {
                                    pos,
                                    button,
                                    pressed: false,
                                    modifiers: self.modifiers,
                                });
                            }
                            // No PointerGone here: egui clears interact_pos in it, and a same-frame
                            // release + vanish leaves the press highlighted but unclicked.
                            self.last_pointer = Some(pos);
                            self.touch_pointer = None;
                        }
                    }
                }
                let multi = next.len() >= 2;
                if multi && (self.touch_pointer.is_some() || self.pressed.is_some()) {
                    let anchor = self
                        .touch_pointer
                        .and_then(|id| self.touches.get(&id).copied())
                        .or_else(|| next.values().next().copied())
                        .unwrap_or(Pos2::ZERO);
                    if let Some(button) = self.pressed.take() {
                        events.push(Event::PointerButton {
                            pos: anchor,
                            button,
                            pressed: false,
                            modifiers: self.modifiers,
                        });
                    }
                    if self.touch_pointer.take().is_some() {
                        events.push(Event::PointerGone);
                    }
                }
                for (&id, &p) in &next {
                    let phase = if self.touches.contains_key(&id) {
                        TouchPhase::Move
                    } else {
                        TouchPhase::Start
                    };
                    events.push(Event::Touch {
                        device_id: TouchDeviceId(0),
                        id: TouchId(id),
                        phase,
                        pos: p,
                        force: None,
                    });
                    if self.touch_pointer == Some(id) {
                        self.move_pointer(p, events);
                    }
                }
                // Single finger is treated as the primary pointer; multi-touch only navigates.
                if !multi && next.len() == 1 {
                    if let Some((&id, &p)) = next.iter().next() {
                        if self.touch_pointer.is_none() && self.pressed.is_none() {
                            self.touch_pointer = Some(id);
                            self.pressed = Some(PointerButton::Primary);
                            self.move_pointer(p, events);
                            events.push(Event::PointerButton {
                                pos: p,
                                button: PointerButton::Primary,
                                pressed: true,
                                modifiers: self.modifiers,
                            });
                        }
                    }
                }
                self.touches = next;
            }
            "pointer" => {
                let button = match input.button {
                    1 => PointerButton::Secondary,
                    2 => PointerButton::Middle,
                    _ => PointerButton::Primary,
                };
                self.move_pointer(pos, events);
                match input.action {
                    0 if self.pressed.is_none() => {
                        self.pressed = Some(button);
                        events.push(Event::PointerButton {
                            pos,
                            button,
                            pressed: true,
                            modifiers: self.modifiers,
                        });
                    }
                    1 => {
                        if let Some(b) = self.pressed.take() {
                            events.push(Event::PointerButton {
                                pos,
                                button: b,
                                pressed: false,
                                modifiers: self.modifiers,
                            });
                        }
                        // Same as touch: no PointerGone after release, or egui clears interact_pos
                        // and click detection dies (menu bar / ribbon clicks stop working).
                        self.last_pointer = Some(pos);
                    }
                    3 => self.cancel(events),
                    _ => {}
                }
            }
            "axis" => {
                // The bridge carries the pointer position in the axis event (physical pixels).
                // egui and the upstream navigator both decide "is the wheel over this viewport"
                // via pointer.hover_pos() + contains_pointer(): without a PointerMoved there is no
                // hover and the whole wheel is silently dropped. This is why wheel zoom did nothing.
                if input.x != 0.0 || input.y != 0.0 {
                    self.move_pointer(pos, events);
                }
                // A zoom ratio of 1.0 (or 0) means "not scaled"; don't turn the wheel into a zoom
                // event or the scroll gets eaten.
                if input.zoom.is_finite() && input.zoom > 0.0 && (input.zoom - 1.0).abs() > 1e-4 {
                    events.push(Event::Zoom(input.zoom));
                } else if input.dx != 0.0 || input.dy != 0.0 {
                    // Scroll amount is in wheel steps, not coordinates, so it must NOT be divided
                    // by scale. Upstream scales by exp(-scroll * 0.0015); a standard notch is ~50
                    // points (~7%) while OHOS reports ~6 units here, hence the x8 conversion.
                    events.push(Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        phase: TouchPhase::Move,
                        delta: egui::vec2(
                            input.dx * WHEEL_POINTS_PER_UNIT,
                            input.dy * WHEEL_POINTS_PER_UNIT,
                        ),
                        modifiers: self.modifiers,
                        source: egui::MouseWheelSource::Unknown,
                    });
                }
            }
            "key" => {
                let pressed = input.action == 0;
                if let Some(key) = key(input.code) {
                    events.push(Event::Key {
                        key,
                        physical_key: Some(key),
                        pressed,
                        repeat: false,
                        modifiers: self.modifiers,
                    });
                }
                if pressed
                    && !input.ctrl
                    && !input.alt
                    && !input.text.is_empty()
                    && !input.text.chars().any(char::is_control)
                {
                    events.push(Event::Text(input.text));
                }
            }
            _ => {}
        }
    }
}

/// The four soft-keyboard IME sub-operations → egui `Event::Ime` / key events.
///
/// - `commit`: confirmed-above-text (the Chinese word the user picked), handed to egui verbatim;
/// - `preedit`: the pinyin composition state (empty string = clear combination);
/// - `delete`: the IME's own backspace (only received outside combination);
/// - `enter`: the soft keyboard's return key.
fn push_ime(state: &mut State, input: Input, events: &mut Vec<Event>) {
    match input.op.as_str() {
        "commit" => {
            if !input.text.is_empty() {
                events.push(Event::Ime(ImeEvent::Commit(input.text)));
            }
        }
        "preedit" => {
            // An empty string means composition ended; egui clears its combination state on an
            // empty Preedit.
            events.push(Event::Ime(ImeEvent::Preedit {
                text: input.text,
                active_range_chars: None,
            }));
        }
        "delete" => {
            for _ in 0..input.len.max(0).min(64) as u32 {
                for &pressed in &[true, false] {
                    events.push(Event::Key {
                        key: Key::Backspace,
                        physical_key: Some(Key::Backspace),
                        pressed,
                        repeat: false,
                        modifiers: state.modifiers,
                    });
                }
            }
        }
        "enter" => {
            for &pressed in &[true, false] {
                events.push(Event::Key {
                    key: Key::Enter,
                    physical_key: Some(Key::Enter),
                    pressed,
                    repeat: false,
                    modifiers: state.modifiers,
                });
            }
        }
        _ => {}
    }
}

fn key(code: i32) -> Option<Key> {
    const LETTERS: [Key; 26] = [
        Key::A, Key::B, Key::C, Key::D, Key::E, Key::F, Key::G, Key::H, Key::I, Key::J, Key::K, Key::L,
        Key::M, Key::N, Key::O, Key::P, Key::Q, Key::R, Key::S, Key::T, Key::U, Key::V, Key::W, Key::X,
        Key::Y, Key::Z,
    ];
    const DIGITS: [Key; 10] = [
        Key::Num0, Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7,
        Key::Num8, Key::Num9,
    ];
    if (2017..=2042).contains(&code) {
        return LETTERS.get((code - 2017) as usize).copied();
    }
    if (2000..=2009).contains(&code) {
        return DIGITS.get((code - 2000) as usize).copied();
    }
    Some(match code {
        2012 => Key::ArrowUp,
        2013 => Key::ArrowDown,
        2014 => Key::ArrowLeft,
        2015 => Key::ArrowRight,
        2049 => Key::Tab,
        2050 => Key::Space,
        2054 => Key::Enter,
        2055 => Key::Backspace,
        2068 => Key::PageUp,
        2069 => Key::PageDown,
        2070 => Key::Escape,
        2071 => Key::Delete,
        2081 => Key::Home,
        2082 => Key::End,
        _ => return None,
    })
}
