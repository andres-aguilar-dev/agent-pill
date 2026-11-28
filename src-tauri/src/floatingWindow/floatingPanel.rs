//! Floating window: no Dock icon, above everything, on every Space and over full-screen apps.
use tauri::{App, Manager};

pub const PILL_LABEL: &str = "pill";

pub fn setup(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "macos")]
    app.set_activation_policy(tauri::ActivationPolicy::Accessory);

    let window = app
        .get_webview_window(PILL_LABEL)
        .ok_or("the pill window is missing")?;

    #[cfg(target_os = "macos")]
    makeOverlay(&window)?;
    super::screenshotZoom::apply(&window)?;

    Ok(())
}

#[cfg(target_os = "macos")]
fn makeOverlay(window: &tauri::WebviewWindow) -> Result<(), Box<dyn std::error::Error>> {
    use objc2_app_kit::{NSWindow, NSWindowCollectionBehavior};

    /// NSStatusWindowLevel: above normal and floating windows.
    const STATUS_WINDOW_LEVEL: isize = 25;

    let nsWindow = window.ns_window()? as *const NSWindow;
    // SAFETY: `setup` runs on the main thread and Tauri hands us this window's pointer.
    let nsWindow = unsafe { &*nsWindow };
    nsWindow.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Stationary,
    );
    nsWindow.setLevel(STATUS_WINDOW_LEVEL);
    Ok(())
}
