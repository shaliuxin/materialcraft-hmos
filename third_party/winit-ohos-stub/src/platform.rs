//! `winit::platform` — the extension-trait modules egui-winit imports under cfg
//! gates. On HarmonyOS none of these platforms exist, so each module is an
//! empty trait set. The modules must exist so the gated `use` paths resolve.

pub mod latin_layout {
    pub trait KeyEventExtLatinLayout {
        fn key_without_modifiers(&self) -> crate::keyboard::Key {
            crate::keyboard::Key::Unidentified(crate::keyboard::NativeKey::Unidentified)
        }
    }
    impl KeyEventExtLatinLayout for crate::event::KeyEvent {}
}

pub mod macos {
    pub trait KeyEventExtMacOS {}
    impl KeyEventExtMacOS for crate::event::KeyEvent {}
    pub trait WindowAttributesExtMacOS {}
    impl WindowAttributesExtMacOS for crate::window::WindowAttributes {}
    pub trait WindowExtMacOS {}
    impl WindowExtMacOS for crate::window::Window {}
}

pub mod scancode {
    pub trait PhysicalKeyExtScancode {
        fn scancode(&self) -> u32 {
            0
        }
    }
    impl PhysicalKeyExtScancode for crate::keyboard::PhysicalKey {}
}

pub mod startup_notify {
    pub trait WindowExtStartupNotify {}
    impl WindowExtStartupNotify for crate::window::Window {}
}

pub mod wayland {
    use crate::window::{Window, WindowAttributes};

    #[derive(Debug, Clone)]
    pub struct ImageClaimReservation {
        pub width: u32,
        pub height: u32,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct InputOriginToken;
    #[derive(Debug, Clone)]
    pub struct SelectionClaim;
    pub trait SelectionClaimToken {}
    impl SelectionClaimToken for SelectionClaim {}

    pub trait WindowAttributesExtWayland {}
    impl WindowAttributesExtWayland for WindowAttributes {}
    pub trait WindowExtWayland {}
    impl WindowExtWayland for Window {}
    pub trait ImageClaimerExtWayland {}
    impl ImageClaimerExtWayland for Window {}
}

pub mod windows {
    use crate::window::{Window, WindowAttributes};
    pub trait WindowAttributesExtWindows {}
    impl WindowAttributesExtWindows for WindowAttributes {}
    pub trait WindowExtWindows {}
    impl WindowExtWindows for Window {}
}

pub mod x11 {
    use crate::window::{Window, WindowAttributes};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum WindowType {
        Normal,
        Utility,
        Toolbar,
        Menu,
        Splash,
        DropdownMenu,
        Tooltip,
        Notification,
        Dialog,
    }

    pub trait WindowAttributesExtX11 {}
    impl WindowAttributesExtX11 for WindowAttributes {}
    pub trait WindowExtX11 {}
    impl WindowExtX11 for Window {}
}

pub mod modifier_supplement {
    use crate::event::KeyEvent;
    use crate::keyboard::Key;
    pub trait KeyEventExtModifierSupplement {
        fn key_without_modifiers(&self) -> Key {
            Key::Unidentified(crate::keyboard::NativeKey::Unidentified)
        }
    }
    impl KeyEventExtModifierSupplement for KeyEvent {}
}

/// eframe's non-iOS `run_and_return` path drives the loop with
/// `run_app_on_demand`. OHOS has no winit event loop, so this is unreachable.
pub mod run_on_demand {
    use crate::application_handler::ApplicationHandler;
    use crate::error::EventLoopError;

    /// Mirrors real winit 0.30: the trait carries a `UserEvent` associated
    /// type and is blanket-implemented over `EventLoop<T>` for every `T`, so
    /// eframe's `EventLoop<UserEvent>` satisfies it.
    pub trait EventLoopExtRunOnDemand {
        /// A type provided by the user that can be passed through
        /// `winit::event::Event::UserEvent`.
        type UserEvent: 'static;

        fn run_app_on_demand<A: ApplicationHandler<Self::UserEvent>>(
            &mut self,
            app: &mut A,
        ) -> Result<(), EventLoopError>;
    }

    impl<T: 'static> EventLoopExtRunOnDemand for crate::event_loop::EventLoop<T> {
        type UserEvent = T;

        fn run_app_on_demand<A: ApplicationHandler<T>>(
            &mut self,
            _app: &mut A,
        ) -> Result<(), EventLoopError> {
            unreachable!("winit run_on_demand is stubbed out on HarmonyOS")
        }
    }
}

/// eframe's `pump_eframe_app` path uses `pump_app_events`. Stubbed like
/// `run_on_demand`: unreachable on HarmonyOS.
pub mod pump_events {
    use crate::application_handler::ApplicationHandler;
    use crate::error::EventLoopError;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum PumpStatus {
        /// Continue running the external loop.
        Continue,
        /// Exit the external loop with this code.
        Exit(i32),
    }

    /// Same shape as real winit: `UserEvent` associated type, blanket impl.
    pub trait EventLoopExtPumpEvents {
        type UserEvent: 'static;

        fn pump_app_events<A: ApplicationHandler<Self::UserEvent>>(
            &mut self,
            timeout: Option<std::time::Duration>,
            app: &mut A,
        ) -> PumpStatus;
    }

    impl<T: 'static> EventLoopExtPumpEvents for crate::event_loop::EventLoop<T> {
        type UserEvent = T;

        fn pump_app_events<A: ApplicationHandler<T>>(
            &mut self,
            _timeout: Option<std::time::Duration>,
            _app: &mut A,
        ) -> PumpStatus {
            unreachable!("winit pump_events is stubbed out on HarmonyOS")
        }
    }
}

/// eframe references `EventLoopBuilderExtAndroid` under `#[cfg(target_os =
/// "android")]`, which never fires for OHOS. The module must still exist so
/// the gated `use` resolves when the cfg is evaluated.
pub mod android {
    use crate::event_loop::EventLoopBuilder;
    pub trait EventLoopBuilderExtAndroid {
        fn with_android_app(self, _app: ()) -> Self;
    }
    impl EventLoopBuilderExtAndroid for EventLoopBuilder {
        fn with_android_app(self, _app: ()) -> Self {
            self
        }
    }
}
