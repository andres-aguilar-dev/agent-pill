//! Clicking a ring brings the app the session lives in to the front: T3 Code or Cursor for their
//! threads and chats, and for a Claude Code session the app that launched it (Terminal, iTerm, Ghostty, VS Code, Cursor…).
//! It opens the app, not the session itself: none of them has a link to a specific session.
use std::{path::PathBuf, process::Command};

use crate::{claudeCode::claudeSessionReader, sessions::agentSession::SessionSource};

const T3_CODE_BUNDLE_ID: &str = "com.t3tools.t3code";
const CURSOR_BUNDLE_ID: &str = "com.todesktop.230313mzl4w4u92";
/// More than enough to climb from `claude` to its app (shell, login, terminal…).
const MAX_ANCESTORS: usize = 16;

#[tauri::command]
pub fn openSessionApp(source: SessionSource, id: String) {
    let opened = match source {
        SessionSource::T3Code => Command::new("/usr/bin/open")
            .args(["-b", T3_CODE_BUNDLE_ID])
            .spawn(),
        SessionSource::Cursor => Command::new("/usr/bin/open")
            .args(["-b", CURSOR_BUNDLE_ID])
            .spawn(),
        SessionSource::ClaudeCode => {
            let Some(app) = claudeSessionReader::findPid(&id).and_then(hostAppOf) else {
                return;
            };
            Command::new("/usr/bin/open").arg(app).spawn()
        }
    };
    if let Err(error) = opened {
        eprintln!("couldn't open the session's app: {error}");
    }
}

/// Climbs the process's parents until one runs from inside an `.app` bundle.
fn hostAppOf(pid: i32) -> Option<PathBuf> {
    let mut current = pid;
    for _ in 0..MAX_ANCESTORS {
        if let Some(app) = executablePath(current).as_deref().and_then(appBundleOf) {
            return Some(app);
        }
        current = parentPid(current).filter(|&p| p > 1)?;
    }
    None
}

/// `/Applications/Cursor.app/Contents/Frameworks/Cursor Helper.app/…` → `/Applications/Cursor.app`:
/// the outermost bundle, so helpers of Electron apps open the app itself.
fn appBundleOf(executable: &str) -> Option<PathBuf> {
    let end = executable.find(".app/")? + ".app".len();
    Some(PathBuf::from(&executable[..end]))
}

fn executablePath(pid: i32) -> Option<String> {
    let mut buffer = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // SAFETY: the buffer is as large as the size we pass.
    let length =
        unsafe { libc::proc_pidpath(pid, buffer.as_mut_ptr().cast(), buffer.len() as u32) };
    (length > 0).then(|| String::from_utf8_lossy(&buffer[..length as usize]).into_owned())
}

fn parentPid(pid: i32) -> Option<i32> {
    let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_bsdinfo>() as i32;
    // SAFETY: `info` is a `proc_bsdinfo`, the struct PROC_PIDTBSDINFO fills, and `size` is its size.
    let written = unsafe {
        libc::proc_pidinfo(
            pid,
            libc::PROC_PIDTBSDINFO,
            0,
            (&mut info as *mut libc::proc_bsdinfo).cast(),
            size,
        )
    };
    (written == size).then_some(info.pbi_ppid as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn findsTheOutermostBundle() {
        assert_eq!(
            appBundleOf("/Applications/Cursor.app/Contents/Frameworks/Cursor Helper (Plugin).app/Contents/MacOS/x"),
            Some(PathBuf::from("/Applications/Cursor.app"))
        );
        assert_eq!(
            appBundleOf("/System/Applications/Utilities/Terminal.app/Contents/MacOS/Terminal"),
            Some(PathBuf::from("/System/Applications/Utilities/Terminal.app"))
        );
        assert_eq!(appBundleOf("/bin/zsh"), None);
    }

    #[test]
    fn climbsFromThisProcessToSomething() {
        // The test runner itself: its parents end at launchd or an app, never loop forever.
        let _ = hostAppOf(std::process::id() as i32);
        assert!(parentPid(std::process::id() as i32).is_some());
    }
}
