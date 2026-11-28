//! Menu bar item: the app has no Dock icon or window chrome, so this is where it can be quit and
//! where opening at login and the finish sound are turned on or off.
use tauri::{
    image::Image,
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    App,
};

use crate::{
    finishSound::{
        finishChime::{self, FinishSound},
        soundSetting,
    },
    launchAtLogin::loginItem,
};

const OPEN_AT_LOGIN: &str = "openAtLogin";
const SOUND_WHEN_DONE: &str = "soundWhenDone";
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
    let soundWhenDone = CheckMenuItem::with_id(
        handle,
        SOUND_WHEN_DONE,
        "Sound When a Session Ends",
        true,
        soundSetting::isEnabled(),
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(handle, QUIT, "Quit Agent Pill", true, Some("CmdOrCtrl+Q"))?;
    let menu = Menu::with_items(
        handle,
        &[
            &openAtLogin,
            &soundWhenDone,
            &PredefinedMenuItem::separator(handle)?,
            &quit,
        ],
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
            SOUND_WHEN_DONE => {
                let enabled = !soundSetting::isEnabled();
                soundSetting::setEnabled(app, enabled);
                let _ = soundWhenDone.set_checked(enabled);
                if enabled {
                    finishChime::playNow(app, FinishSound::Done);
                }
            }
            QUIT => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}
