//! The window side of an app-drawn title bar (the `winit` feature): the
//! window attributes for one, placing macOS's traffic lights in it, and
//! handing a press on it to the platform to move or zoom the window.

use std::time::Instant;

use winit::window::{ResizeDirection, Window, WindowAttributes};

use crate::widgets::{OWN_FRAME, ResizeEdge, TitleBar};

impl From<ResizeEdge> for ResizeDirection {
    fn from(edge: ResizeEdge) -> Self {
        match edge {
            ResizeEdge::North => Self::North,
            ResizeEdge::South => Self::South,
            ResizeEdge::East => Self::East,
            ResizeEdge::West => Self::West,
            ResizeEdge::NorthEast => Self::NorthEast,
            ResizeEdge::NorthWest => Self::NorthWest,
            ResizeEdge::SouthEast => Self::SouthEast,
            ResizeEdge::SouthWest => Self::SouthWest,
        }
    }
}

impl TitleBar {
    /// Window attributes for a title bar the app draws: on macOS a
    /// see-through native bar with the content running up under it, on the
    /// other Unixes no frame at all. Windows keeps its native frame.
    pub fn apply(attributes: WindowAttributes) -> WindowAttributes {
        #[cfg(target_os = "macos")]
        let attributes = {
            use winit::platform::macos::WindowAttributesExtMacOS;
            attributes
                .with_titlebar_transparent(true)
                .with_title_hidden(true)
                .with_fullsize_content_view(true)
        };
        #[cfg(all(unix, not(target_os = "macos")))]
        let attributes = attributes.with_decorations(false);
        attributes
    }

    /// Centre the window buttons in a strip `height` tall, and note the room
    /// they take and whether the window is maximised. Every frame: AppKit
    /// lays the buttons out again whenever it lays out the window's frame (a
    /// resize, full screen, a change of key window), so this puts them back,
    /// and only moves them when they moved. `ui_scale` is the interface scale
    /// the strip is drawn at: AppKit places the buttons in the screen's
    /// points, which are that many of the interface's pixels.
    pub fn sync(&mut self, window: &Window, height: f32, ui_scale: f64) {
        #[cfg(target_os = "macos")]
        {
            let ui_scale = ui_scale as f32;
            self.inset = macos::place_buttons(window, height * ui_scale) / ui_scale;
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (height, ui_scale);
        if OWN_FRAME {
            self.maximised = window.is_maximized();
        }
    }

    /// Hand a press on the strip (where
    /// [`TitleStrip::drags_window_at`](crate::TitleStrip::drags_window_at)
    /// says) to the platform, to move the window or, on a double-click, zoom
    /// it. Returns whether it took the press, which is then not the UI's: a
    /// drag's release doesn't come back. `at` is where the press was, in
    /// logical pixels, and `now` when.
    pub fn press(&mut self, window: &Window, at: [f32; 2], now: Instant) -> bool {
        let double = self.double_press(at, now);
        #[cfg(target_os = "macos")]
        {
            // AppKit counts the clicks itself, by the system's settings.
            let _ = double;
            macos::press(window)
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            if double {
                window.set_maximized(!window.is_maximized());
                true
            } else {
                window.drag_window().is_ok()
            }
        }
        #[cfg(not(unix))]
        {
            let _ = (window, double);
            false
        }
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use objc2::MainThreadMarker;
    use objc2::rc::Retained;
    use objc2_app_kit::{
        NSApplication, NSEventType, NSView, NSWindow, NSWindowButton, NSWindowStyleMask,
    };
    use objc2_foundation::{NSPoint, NSUserDefaults, ns_string};
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use winit::window::Window;

    /// The traffic lights, leading to trailing.
    const BUTTONS: [NSWindowButton; 3] = [
        NSWindowButton::CloseButton,
        NSWindowButton::MiniaturizeButton,
        NSWindowButton::ZoomButton,
    ];

    fn ns_window(window: &Window) -> Option<Retained<NSWindow>> {
        let RawWindowHandle::AppKit(handle) = window.window_handle().ok()?.as_raw() else {
            return None;
        };
        // SAFETY: winit's AppKit handle points at its window's live view, and
        // this runs on the event loop's thread, which is the main thread.
        let view = unsafe { handle.ns_view.cast::<NSView>().as_ref() };
        view.window()
    }

    /// Centre the traffic lights in a strip `height` tall at the top of the
    /// window, leaving them where AppKit put them across. Returns the room
    /// they take from the leading edge, with the same margin after them as
    /// before them.
    pub(super) fn place_buttons(window: &Window, height: f32) -> f32 {
        let Some(window) = ns_window(window) else {
            return 0.0;
        };
        // In full screen they are in the bar that slides down over the
        // content, not in ours.
        if window.styleMask().contains(NSWindowStyleMask::FullScreen) {
            return 0.0;
        }
        let height = f64::from(height);
        // The native bar, which the buttons' y runs up from the bottom of: the
        // part of the frame the content's layout leaves out.
        let native = window.frame().size.height - window.contentLayoutRect().size.height;
        let (mut leading, mut trailing) = (None, 0.0_f64);
        for kind in BUTTONS {
            let Some(button) = window.standardWindowButton(kind) else {
                continue;
            };
            let frame = button.frame();
            let margin = ((height - frame.size.height) / 2.0).round();
            let y = native - margin - frame.size.height;
            if frame.origin.y != y {
                button.setFrameOrigin(NSPoint::new(frame.origin.x, y));
            }
            leading.get_or_insert(frame.origin.x);
            trailing = trailing.max(frame.origin.x + frame.size.width);
        }
        leading.map_or(0.0, |leading| (trailing + leading) as f32)
    }

    /// Move the window by the press being handled, or zoom it on a
    /// double-click. Returns whether the press was one to take.
    pub(super) fn press(window: &Window) -> bool {
        let Some(mtm) = MainThreadMarker::new() else {
            return false;
        };
        let Some(window) = ns_window(window) else {
            return false;
        };
        let Some(event) = NSApplication::sharedApplication(mtm).currentEvent() else {
            return false;
        };
        if event.r#type() != NSEventType::LeftMouseDown {
            return false;
        }
        if event.clickCount() == 2 {
            double_click(&window);
        } else {
            window.performWindowDragWithEvent(&event);
        }
        true
    }

    /// What System Settings › Desktop & Dock says a double-click on a title
    /// bar does. "Fill" has no public call, so it zooms, as does a setting
    /// never made.
    fn double_click(window: &NSWindow) {
        let action = NSUserDefaults::standardUserDefaults()
            .stringForKey(ns_string!("AppleActionOnDoubleClick"))
            .map(|action| action.to_string());
        match action.as_deref() {
            Some("None") => {}
            Some("Minimize") => window.performMiniaturize(None),
            _ => window.performZoom(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_edge_is_winits_resize_direction_of_the_same_name() {
        let pairs = [
            (ResizeEdge::North, ResizeDirection::North),
            (ResizeEdge::South, ResizeDirection::South),
            (ResizeEdge::East, ResizeDirection::East),
            (ResizeEdge::West, ResizeDirection::West),
            (ResizeEdge::NorthEast, ResizeDirection::NorthEast),
            (ResizeEdge::NorthWest, ResizeDirection::NorthWest),
            (ResizeEdge::SouthEast, ResizeDirection::SouthEast),
            (ResizeEdge::SouthWest, ResizeDirection::SouthWest),
        ];
        for (edge, direction) in pairs {
            assert_eq!(ResizeDirection::from(edge), direction);
        }
    }
}
