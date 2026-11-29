# Architecture

## Tech stack

- **Tauri 2** (Rust) for the window, the data sources and the menu bar item
- **React 18 + TypeScript + Vite** for the pill, **Motion** for the animations
- **rusqlite** (bundled SQLite) to read T3 Code's database, read-only
- Plugins: **window-state** (position) and **autostart** (LaunchAgent)
- **Biome**, **rustfmt** and **Clippy** for formatting and linting

## Project structure

Screaming architecture: folders are named after what the app does, never after technical layers (no `components/`,
`utils/` or `services/`). Files are camelCase, Rust included (`#![allow(non_snake_case)]` in `lib.rs`).

```
src-tauri/src/
  sessions/        agentSession.rs (the common model) · sessionCollector.rs (joins the sources)
                   sessionPoller.rs (polls every 1.5 s, emits on change) · demoSessions.rs (AGENT_PILL_DEMO)
                   dismissedSessions.rs (right-click → Dismiss: hidden until a new run)
  claudeCode/      claudeSessionReader.rs: ~/.claude/sessions/*.json
  t3Code/          t3ThreadReader.rs: ~/.t3/userdata/statev2.sqlite
  cursor/          cursorChatReader.rs: Cursor's globalStorage/state.vscdb (agent chats)
  floatingWindow/  floatingPanel.rs (above everything, every Space) · positionMemory.rs · screenshotZoom.rs
                   pointerRelay.rs (mouse position → page, for hover) · handCursor.rs (the pointing hand)
  sessionApp/      sessionAppOpener.rs: a clicked ring brings its app to the front
  launchAtLogin/   loginItem.rs: the LaunchAgent
  menuBar/         menuBarItem.rs: Open at Login, Sound When a Session Ends, Quit
  finishSound/     finishChime.rs (spots sessions that just ended, plays the system sound) · soundSetting.rs
  singleInstance/  instanceLock.rs: one pill at a time (a file lock)
src/
  sessions/        agentSession.ts (mirrors the Rust model) · useSessions.ts · useNow.ts · formatElapsed.ts
  sessionRing/     sessionRing.tsx/.css: one ring
  floatingWidget/  floatingWidget.tsx/.css (the pill) · orientation.ts · useFitWindow.ts · motionPresets.ts
                   silenceWindowResize.ts · useRelayedHover.ts
scripts/           make-icons.swift: app icon, menu bar icon and README logo, drawn from code
```

## Data flow

1. `sessionPoller` calls `sessionCollector` every 1.5 s on a background thread.
2. Each reader maps its source to `AgentSession { id, source, title, status, startedAt, endedAt }` and returns an empty
   list if the source is missing or changed.
3. When the serialized list differs from the last one, it's emitted as `sessions:updated`; the frontend also asks for
   it once on start (`listSessions`).
4. `FloatingWidget` renders a `SessionRing` per session inside `AnimatePresence`, and `useFitWindow` resizes the native
   window to the pill.
5. `pointerRelay` sends the mouse position while it's over the pill (`pill:pointer`); `useRelayedHover` turns it into
   the hovered ring and asks `setHandCursor` for the hand. Clicking a ring calls `openSessionApp`;
   right-clicking it pops a native menu whose Dismiss calls `dismissSession`.
