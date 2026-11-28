//! Menu bar item: the app has no Dock icon or window chrome, so this is where it can be quit and
//! where opening at login is turned on or off.
use tauri::{
    image::Image,
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    App,
};

use crate::launchAtLogin::loginItem;

const OPEN_AT_LOGIN: &str = "openAtLogin";
const QUIT: &str = "quit";

pub fn setup(app: &App) -> tauri::Result<()> {
    let handle = app.handle();
    let openAtLogin = CheckMenuItem::with_id(
        handle,
        OPEN_AT_LOGIN,
        "Open at Login",
        loginItem::isAvailable(),
        loginItem::isEnabled(handle),
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(handle, QUIT, "Quit Agent Pill", true, Some("CmdOrCtrl+Q"))?;
    let menu = Menu::with_items(
        handle,
        &[&openAtLogin, &PredefinedMenuItem::separator(handle)?, &quit],
    )?;

    TrayIconBuilder::with_id("agentPill")
        .icon_templated(Image::from_bytes(include_bytes!("../../icons/tray.png"))?)
        .tooltip("Agent Pill")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            OPEN_AT_LOGIN => {
                loginItem::setEnabled(app, !loginItem::isEnabled(app));
                let _ = openAtLogin.set_checked(loginItem::isEnabled(app));
            }
            QUIT => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}
