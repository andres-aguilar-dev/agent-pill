# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Cursor support: the agent chats of the Cursor app show up with Cursor's cube (working, waiting for an approval, done
  or stopped), and clicking one brings Cursor to the front
- Right-click a ring → **Dismiss** to remove it from the pill until that session starts working again
- Clicking a ring brings its app to the front: T3 Code, or the terminal or editor running the Claude Code session.
  Rings highlight on hover and show the pointing hand; dragging from a ring still works once the mouse moves

### Fixed

- A T3 thread waiting on an awaited background command (gray "Waiting" under Working in T3) showed as done

## [0.1.8] - 2026-11-28

### Added

- A sound when a session ends (Glass when done, Basso when it fails), with **Sound When a Session Ends** in the
  menu bar icon to turn it off or on

## [0.1.7] - 2026-11-28

### Added

- T3 threads marked as settled leave the pill right away once they're done

## [0.1.6] - 2026-11-28

### Changed

- Claude Code sessions show Claude's official symbol (unaltered) instead of the "CC" badge; T3 Code keeps its text
  badge

## [0.1.5] - 2026-11-28

### Fixed

- A T3 thread whose run had ended but whose subagents were still working in the background showed as done

## [0.1.4] - 2026-11-28

### Changed

- The Claude Code badge ("CC") is in Anthropic's orange, so Claude sessions stand out from T3 threads

## [0.1.3] - 2026-11-28

### Fixed

- Only one pill runs at a time: opening at login could start a second copy

## [0.1.2] - 2026-11-28

### Added

- Remembers where the pill was left, and falls back to a visible spot if that display is gone
- Opens at login (LaunchAgent, no extra permission), turned on the first time the installed app runs
- Menu bar icon with **Open at Login** and **Quit Agent Pill**
- App icon
- `AGENT_PILL_ZOOM` to take sharp screenshots on a 1x display
- README with screenshots, and docs for how it works, building and the architecture

### Fixed

- In horizontal mode the pill jumped to its new width when a session entered, instead of growing
- The orientation button could keep a focus ring
- Demo sessions re-rendered the pill every 1.5 s

## [0.1.1] - 2026-11-28

### Added

- Sessions enter and leave with an animation (scale and blur), the rest reflow smoothly, and the
  orientation switch and status badges animate too
- Demo mode (`pnpm demo`): fake sessions in every status, to try the design without running agents

### Changed

- The pill is a third narrower and the window always matches its size

## [0.1.0] - 2026-11-28

### Added

- Floating pill that stays above every app, on every Space and over full-screen apps, with no Dock icon
- Claude Code sessions from `~/.claude/sessions` and T3 Code threads from its local database, read-only
- A ring per session with its source, elapsed time and status: working, waiting for you, done or failed
- Drag it from anywhere, and switch between vertical and horizontal (remembered)

[0.1.8]: https://github.com/andres-aguilar-dev/agent-pill/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/andres-aguilar-dev/agent-pill/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/andres-aguilar-dev/agent-pill/compare/v0.1.5...v0.1.6
[0.1.5]: https://github.com/andres-aguilar-dev/agent-pill/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/andres-aguilar-dev/agent-pill/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/andres-aguilar-dev/agent-pill/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/andres-aguilar-dev/agent-pill/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/andres-aguilar-dev/agent-pill/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/andres-aguilar-dev/agent-pill/releases/tag/v0.1.0
