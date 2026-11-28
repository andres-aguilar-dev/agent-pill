//! The pointing hand over a ring. The pill's app is never active, and macOS ignores cursor changes
//! from a background app, so CSS `cursor: pointer` never shows. The window server's
//! `SetsCursorInBackground` connection property (private, the one apps like Hammerspoon use) lets
//! this app set it anyway; the page asks for the hand when the relayed hover enters a ring and for
//! the arrow when it leaves.
use tauri::AppHandle;

pub fn setup() {
    #[cfg(target_os = "macos")]
    allowInBackground();
}

#[tauri::command]
pub fn setHandCursor(app: AppHandle, on: bool) {
    #[cfg(target_os = "macos")]
    let _ = app.run_on_main_thread(move || {
        use objc2_app_kit::NSCursor;
        if on {
            NSCursor::pointingHandCursor().set();
        } else {
            NSCursor::arrowCursor().set();
        }
    });
    #[cfg(not(target_os = "macos"))]
    let _ = (app, on);
}

#[cfg(target_os = "macos")]
fn allowInBackground() {
    use objc2_foundation::NSString;
    use std::ffi::c_void;

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn _CGSDefaultConnection() -> i32;
        fn CGSSetConnectionProperty(
            cid: i32,
            target: i32,
            key: *const c_void,
            value: *const c_void,
        ) -> i32;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        static kCFBooleanTrue: *const c_void;
    }

    let key = NSString::from_str("SetsCursorInBackground");
    // SAFETY: private but long-stable SkyLight calls; NSString is toll-free bridged to CFString and
    // outlives the call. If it ever fails, the cursor just stays an arrow.
    unsafe {
        let connection = _CGSDefaultConnection();
        let keyPtr = &*key as *const NSString as *const c_void;
        CGSSetConnectionProperty(connection, connection, keyPtr, kCFBooleanTrue);
    }
}
