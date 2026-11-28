//! `AGENT_PILL_ZOOM=2` renders the pill bigger (webview zoom), for sharp screenshots on a 1x display.
use tauri::WebviewWindow;

const MAX_ZOOM: f64 = 4.0;

pub fn zoom() -> f64 {
    std::env::var("AGENT_PILL_ZOOM")
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
        .map_or(1.0, |z| z.clamp(1.0, MAX_ZOOM))
}

pub fn apply(window: &WebviewWindow) -> tauri::Result<()> {
    let zoom = zoom();
    if zoom > 1.0 {
        window.set_zoom(zoom)?;
    }
    Ok(())
}

/// The frontend sizes the window in CSS pixels, so it multiplies them by this.
#[tauri::command]
pub fn windowZoom() -> f64 {
    zoom()
}
