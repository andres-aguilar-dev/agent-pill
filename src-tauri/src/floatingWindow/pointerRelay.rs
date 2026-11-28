//! WebKit only tracks the mouse in the key window, and the pill never becomes key (its app never
//! activates, so it doesn't steal focus), so CSS `:hover` never fires on it. This polls where the
//! mouse is and, while it's over the pill, sends its position to the page in CSS pixels; once it
//! leaves, it sends `null` once. No event tap or global monitor, so no extra permissions.
use std::{sync::Mutex, thread, time::Duration};

use tauri::{AppHandle, Emitter, Manager};

use super::{floatingPanel::PILL_LABEL, screenshotZoom};

const POINTER_EVENT: &str = "pill:pointer";
const INTERVAL: Duration = Duration::from_millis(40);

pub fn start(app: AppHandle) {
    thread::spawn(move || loop {
        thread::sleep(INTERVAL);
        let handle = app.clone();
        // AppKit reads (window frame, mouse location) belong on the main thread.
        if app.run_on_main_thread(move || relay(&handle)).is_err() {
            return;
        }
    });
}

/// The last position sent; `None` once the page knows the mouse left.
static LAST: Mutex<Option<(f64, f64)>> = Mutex::new(None);

fn relay(app: &AppHandle) {
    let position = pointerOverPill(app);
    let Ok(mut last) = LAST.lock() else { return };
    if *last != position {
        *last = position;
        let _ = app.emit(POINTER_EVENT, position);
    }
}

#[cfg(target_os = "macos")]
fn pointerOverPill(app: &AppHandle) -> Option<(f64, f64)> {
    use objc2_app_kit::{NSEvent, NSWindow};

    let window = app.get_webview_window(PILL_LABEL)?;
    let nsWindow = window.ns_window().ok()? as *const NSWindow;
    // SAFETY: we're on the main thread and Tauri hands us this window's pointer.
    let frame = unsafe { &*nsWindow }.frame();
    let mouse = NSEvent::mouseLocation();
    // Both are global Cocoa points (origin bottom-left); the page wants top-left CSS pixels.
    let x = mouse.x - frame.origin.x;
    let y = frame.origin.y + frame.size.height - mouse.y;
    let inside = (0.0..frame.size.width).contains(&x) && (0.0..frame.size.height).contains(&y);
    let zoom = screenshotZoom::zoom();
    inside.then_some((x / zoom, y / zoom))
}

#[cfg(not(target_os = "macos"))]
fn pointerOverPill(_app: &AppHandle) -> Option<(f64, f64)> {
    None
}
