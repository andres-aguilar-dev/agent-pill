// Screaming architecture: every module is a domain. Files are camelCase.
#![allow(non_snake_case)]

mod claudeCode;
mod finishSound;
mod floatingWindow;
mod launchAtLogin;
mod menuBar;
mod sessions;
mod singleInstance;
mod t3Code;

#[tauri::command]
fn listSessions() -> Vec<sessions::agentSession::AgentSession> {
    sessions::sessionCollector::collectSessions()
}

pub fn run() {
    if !singleInstance::instanceLock::acquire() {
        return;
    }
    tauri::Builder::default()
        .plugin(floatingWindow::positionMemory::plugin())
        .plugin(launchAtLogin::loginItem::plugin())
        .invoke_handler(tauri::generate_handler![
            listSessions,
            floatingWindow::screenshotZoom::windowZoom
        ])
        .setup(|app| {
            floatingWindow::floatingPanel::setup(app)?;
            floatingWindow::positionMemory::saveOnMove(app.handle());
            launchAtLogin::loginItem::enableOnFirstLaunch(app.handle());
            finishSound::soundSetting::load(app.handle());
            menuBar::menuBarItem::setup(app)?;
            sessions::sessionPoller::start(app.handle().clone());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Agent Pill");
}
