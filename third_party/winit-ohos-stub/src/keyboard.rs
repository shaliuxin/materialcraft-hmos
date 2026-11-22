//! `winit::keyboard`.
//!
//! Variant sets are copied verbatim from the pinned winit fork so that
//! `egui-winit`'s `match` arms stay exhaustive against the same key names.

use smol_str::SmolStr;

/// winit's logical key. egui-winit matches `Key::Character(..)` and
/// `Key::Named(NamedKey::Enter | NamedKey::Tab | NamedKey::Process)`, and
/// converts `NamedKey` into `egui::Key`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Key<Str = SmolStr> {
    Named(NamedKey),
    Character(Str),
    Unidentified(NativeKey),
    Dead(Option<char>),
}
impl From<NamedKey> for Key {
    fn from(value: NamedKey) -> Self {
        Key::Named(value)
    }
}
impl From<NativeKey> for Key {
    fn from(value: NativeKey) -> Self {
        Key::Unidentified(value)
    }
}
impl PartialEq<str> for Key<SmolStr> {
    fn eq(&self, other: &str) -> bool {
        match self {
            Key::Character(s) => s.as_str() == other,
            _ => false,
        }
    }
}
impl PartialEq<&str> for Key<SmolStr> {
    fn eq(&self, other: &&str) -> bool {
        self.eq(*other)
    }
}
impl PartialEq<NamedKey> for Key<SmolStr> {
    fn eq(&self, other: &NamedKey) -> bool {
        match self {
            Key::Named(n) => n == other,
            _ => false,
        }
    }
}

/// `Key::to_text()` returns the character(s) a logical key produces, if any.
/// egui-winit falls back to it when no physical or Latin mapping applies.
impl Key<SmolStr> {
    pub fn to_text(&self) -> Option<&str> {
        match self {
            Key::Character(s) => Some(s.as_str()),
            Key::Named(NamedKey::Space) => Some(" "),
            Key::Named(NamedKey::Enter) => Some("\n"),
            Key::Named(NamedKey::Tab) => Some("\t"),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NativeKey {
    Unidentified,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NativeKeyCode {
    Unidentified,
}

/// winit's `NamedKey`. `#[non_exhaustive]` because the upstream enum is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum NamedKey {
    Alt, AltGraph, CapsLock, Control,
    Fn, FnLock, NumLock, ScrollLock,
    Shift, Symbol, SymbolLock, Meta,
    Hyper, Super, Enter, Tab,
    Space, ArrowDown, ArrowLeft, ArrowRight,
    ArrowUp, End, Home, PageDown,
    PageUp, Backspace, Clear, Copy,
    CrSel, Cut, Delete, EraseEof,
    ExSel, Insert, Paste, Redo,
    Undo, Accept, Again, Attn,
    Cancel, ContextMenu, Escape, Execute,
    Find, Help, Pause, Play,
    Props, Select, ZoomIn, ZoomOut,
    BrightnessDown, BrightnessUp, Eject, LogOff,
    Power, PowerOff, PrintScreen, Hibernate,
    Standby, WakeUp, AllCandidates, Alphanumeric,
    CodeInput, Compose, Convert, FinalMode,
    GroupFirst, GroupLast, GroupNext, GroupPrevious,
    ModeChange, NextCandidate, NonConvert, PreviousCandidate,
    Process, SingleCandidate, HangulMode, HanjaMode,
    JunjaMode, Eisu, Hankaku, Hiragana,
    HiraganaKatakana, KanaMode, KanjiMode, Katakana,
    Romaji, Zenkaku, ZenkakuHankaku, Soft1,
    Soft2, Soft3, Soft4, ChannelDown,
    ChannelUp, Close, MailForward, MailReply,
    MailSend, MediaClose, MediaFastForward, MediaPause,
    MediaPlay, MediaPlayPause, MediaRecord, MediaRewind,
    MediaStop, MediaTrackNext, MediaTrackPrevious, New,
    Open, Print, Save, SpellCheck,
    Key11, Key12, AudioBalanceLeft, AudioBalanceRight,
    AudioBassBoostDown, AudioBassBoostToggle, AudioBassBoostUp, AudioFaderFront,
    AudioFaderRear, AudioSurroundModeNext, AudioTrebleDown, AudioTrebleUp,
    AudioVolumeDown, AudioVolumeUp, AudioVolumeMute, MicrophoneToggle,
    MicrophoneVolumeDown, MicrophoneVolumeUp, MicrophoneVolumeMute, SpeechCorrectionList,
    SpeechInputToggle, LaunchApplication1, LaunchApplication2, LaunchCalendar,
    LaunchContacts, LaunchMail, LaunchMediaPlayer, LaunchMusicPlayer,
    LaunchPhone, LaunchScreenSaver, LaunchSpreadsheet, LaunchWebBrowser,
    LaunchWebCam, LaunchWordProcessor, BrowserBack, BrowserFavorites,
    BrowserForward, BrowserHome, BrowserRefresh, BrowserSearch,
    BrowserStop, AppSwitch, Call, Camera,
    CameraFocus, EndCall, GoBack, GoHome,
    HeadsetHook, LastNumberRedial, Notification, MannerMode,
    VoiceDial, TV, TV3DMode, TVAntennaCable,
    TVAudioDescription, TVAudioDescriptionMixDown, TVAudioDescriptionMixUp, TVContentsMenu,
    TVDataService, TVInput, TVInputComponent1, TVInputComponent2,
    TVInputComposite1, TVInputComposite2, TVInputHDMI1, TVInputHDMI2,
    TVInputHDMI3, TVInputHDMI4, TVInputVGA1, TVMediaContext,
    TVNetwork, TVNumberEntry, TVPower, TVRadioService,
    TVSatellite, TVSatelliteBS, TVSatelliteCS, TVSatelliteToggle,
    TVTerrestrialAnalog, TVTerrestrialDigital, TVTimer, AVRInput,
    AVRPower, ColorF0Red, ColorF1Green, ColorF2Yellow,
    ColorF3Blue, ColorF4Grey, ColorF5Brown, ClosedCaptionToggle,
    Dimmer, DisplaySwap, DVR, Exit,
    FavoriteClear0, FavoriteClear1, FavoriteClear2, FavoriteClear3,
    FavoriteRecall0, FavoriteRecall1, FavoriteRecall2, FavoriteRecall3,
    FavoriteStore0, FavoriteStore1, FavoriteStore2, FavoriteStore3,
    Guide, GuideNextDay, GuidePreviousDay, Info,
    InstantReplay, Link, ListProgram, LiveContent,
    Lock, MediaApps, MediaAudioTrack, MediaLast,
    MediaSkipBackward, MediaSkipForward, MediaStepBackward, MediaStepForward,
    MediaTopMenu, NavigateIn, NavigateNext, NavigateOut,
    NavigatePrevious, NextFavoriteChannel, NextUserProfile, OnDemand,
    Pairing, PinPDown, PinPMove, PinPToggle,
    PinPUp, PlaySpeedDown, PlaySpeedReset, PlaySpeedUp,
    RandomToggle, RcLowBattery, RecordSpeedNext, RfBypass,
    ScanChannelsToggle, ScreenModeNext, Settings, SplitScreenToggle,
    STBInput, STBPower, Subtitle, Teletext,
    VideoModeNext, Wink, ZoomToggle, F1,
    F2, F3, F4, F5,
    F6, F7, F8, F9,
    F10, F11, F12, F13,
    F14, F15, F16, F17,
    F18, F19, F20, F21,
    F22, F23, F24, F25,
    F26, F27, F28, F29,
    F30, F31, F32, F33,
    F34, F35,
}

/// winit's `PhysicalKey`. egui-winit matches `Code(..)` and `Unidentified(..)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PhysicalKey {
    Code(KeyCode),
    Unidentified(NativeKeyCode),
}
impl From<KeyCode> for PhysicalKey {
    fn from(code: KeyCode) -> Self {
        PhysicalKey::Code(code)
    }
}

/// winit's `Modifiers`. egui-winit converts it to egui's `Modifiers` and
/// calls `.contains(CTRL)` / `.shift()` / `.alt()`.
bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct ModifiersState: u32 {
        const SHIFT     = 0b0000_0001;
        const CONTROL   = 0b0000_0010;
        const ALT       = 0b0000_0100;
        const SUPER     = 0b0000_1000;
        const CAPS_LOCK = 0b0001_0000;
        const NUM_LOCK  = 0b0010_0000;
        const SCROLL_LOCK = 0b0100_0000;
    }
}

/// Downstream code refers to `Modifiers` (winit's alias) and
/// `Modifiers::CTRL` / `.SHIFT` / `.ALT`.
pub type Modifiers = ModifiersState;
pub const SHIFT: ModifiersState = ModifiersState::SHIFT;
pub const CTRL: ModifiersState = ModifiersState::CONTROL;

impl ModifiersState {
    pub fn shift(&self) -> bool {
        self.contains(Self::SHIFT)
    }
    pub fn ctrl(&self) -> bool {
        self.contains(Self::CONTROL)
    }
    pub fn alt(&self) -> bool {
        self.contains(Self::ALT)
    }
    pub fn super_key(&self) -> bool {
        self.contains(Self::SUPER)
    }
    /// egui-winit reads `state.shift_key()` / `state.alt_key()` /
    /// `state.super_key()` / `state.state()` off the `Modifiers` carried by
    /// `WindowEvent::ModifiersChanged`. These mirror winit's real accessor
    /// names.
    pub fn shift_key(&self) -> bool {
        self.contains(Self::SHIFT)
    }
    pub fn alt_key(&self) -> bool {
        self.contains(Self::ALT)
    }
    pub fn ctrl_key(&self) -> bool {
        self.contains(Self::CONTROL)
    }
    /// egui-winit uses `control_key` (not `ctrl_key`) at the `ModifiersChanged`
    /// site; keep both so either name resolves.
    pub fn control_key(&self) -> bool {
        self.contains(Self::CONTROL)
    }
    /// egui-winit reads `state.state()`; return the bitflags value itself.
    pub fn state(&self) -> Self {
        *self
    }
}

/// winit's `KeyCode`. egui-winit maps these into `egui::Key`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum KeyCode {
    Backquote, Backslash, BracketLeft, BracketRight,
    Comma, Digit0, Digit1, Digit2,
    Digit3, Digit4, Digit5, Digit6,
    Digit7, Digit8, Digit9, Equal,
    IntlBackslash, IntlRo, IntlYen, KeyA,
    KeyB, KeyC, KeyD, KeyE,
    KeyF, KeyG, KeyH, KeyI,
    KeyJ, KeyK, KeyL, KeyM,
    KeyN, KeyO, KeyP, KeyQ,
    KeyR, KeyS, KeyT, KeyU,
    KeyV, KeyW, KeyX, KeyY,
    KeyZ, Minus, Period, Quote,
    Semicolon, Slash, AltLeft, AltRight,
    Backspace, CapsLock, ContextMenu, ControlLeft,
    ControlRight, Enter, SuperLeft, SuperRight,
    ShiftLeft, ShiftRight, Space, Tab,
    Convert, KanaMode, Lang1, Lang2,
    Lang3, Lang4, Lang5, NonConvert,
    Delete, End, Help, Home,
    Insert, PageDown, PageUp, ArrowDown,
    ArrowLeft, ArrowRight, ArrowUp, NumLock,
    Numpad0, Numpad1, Numpad2, Numpad3,
    Numpad4, Numpad5, Numpad6, Numpad7,
    Numpad8, Numpad9, NumpadAdd, NumpadBackspace,
    NumpadClear, NumpadClearEntry, NumpadComma, NumpadDecimal,
    NumpadDivide, NumpadEnter, NumpadEqual, NumpadHash,
    NumpadMemoryAdd, NumpadMemoryClear, NumpadMemoryRecall, NumpadMemoryStore,
    NumpadMemorySubtract, NumpadMultiply, NumpadParenLeft, NumpadParenRight,
    NumpadStar, NumpadSubtract, Escape, Fn,
    FnLock, PrintScreen, ScrollLock, Pause,
    BrowserBack, BrowserFavorites, BrowserForward, BrowserHome,
    BrowserRefresh, BrowserSearch, BrowserStop, Eject,
    LaunchApp1, LaunchApp2, LaunchMail, MediaPlayPause,
    MediaSelect, MediaStop, MediaTrackNext, MediaTrackPrevious,
    Power, Sleep, AudioVolumeDown, AudioVolumeMute,
    AudioVolumeUp, WakeUp, Meta, Hyper,
    Turbo, Abort, Resume, Suspend,
    Again, Copy, Cut, Find,
    Open, Paste, Props, Select,
    Undo, Hiragana, Katakana, F1,
    F2, F3, F4, F5,
    F6, F7, F8, F9,
    F10, F11, F12, F13,
    F14, F15, F16, F17,
    F18, F19, F20, F21,
    F22, F23, F24, F25,
    F26, F27, F28, F29,
    F30, F31, F32, F33,
    F34, F35,
    Unidentified(u16),
}

impl From<KeyCode> for u16 {
    fn from(code: KeyCode) -> Self {
        match code {
            KeyCode::Unidentified(n) => n,
            _ => 0,
        }
    }
}

pub type ScanCode = u32;
