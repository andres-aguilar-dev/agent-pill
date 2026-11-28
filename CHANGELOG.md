# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows [Semantic Versioning](https://semver.org/).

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

[0.1.1]: https://github.com/andres-aguilar-dev/agent-pill/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/andres-aguilar-dev/agent-pill/releases/tag/v0.1.0
