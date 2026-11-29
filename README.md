<p align="center"><img src="assets/logo.png" width="96" alt="" /></p>

<h1 align="center">Agent Pill</h1>

<p align="center">
  <strong>Your Claude Code, T3 Code and Cursor sessions, floating on screen: working, waiting for you, done.</strong><br />
  macOS · Tauri + Rust · reads everything locally, read-only
</p>

<p align="center">
  <a href="https://github.com/andres-aguilar-dev/agent-pill/actions/workflows/ci.yml"><img src="https://github.com/andres-aguilar-dev/agent-pill/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/andres-aguilar-dev/agent-pill/releases/latest"><img src="https://img.shields.io/github/v/release/andres-aguilar-dev/agent-pill?label=release" alt="Latest release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT license" /></a>
</p>

<p align="center">
  <img src="docs/screenshots/agent-pill.webp" width="760" alt="Agent Pill in vertical and horizontal mode: two sessions working, one waiting for an answer, one done and one failed" />
</p>

## Intro

When several coding agents run at once, you keep switching windows just to see which one finished or which one is
stuck on a question. Agent Pill is a small pill that floats above every app, on every Space and over full-screen apps,
with a ring per session. Glance at it, and get back to work.

## Features

- 🔵 **A ring per session**: spinning while it works, with the elapsed time
- 🟠 **Waiting for you**: a session that asks a question or needs an answer turns amber with a `?`
- 🟢 **Done or failed**: a green `✓` with how long it took, or a red `!`
- 👆 **Click a ring to jump to its app**: T3 Code, Cursor, or the terminal or editor running Claude Code
- 🧩 **Claude Code, T3 Code and Cursor** (its agent chats), without duplicates (Claude sessions started by T3 show
  once)
- 🧹 **Settled in T3, gone from the pill**: mark a finished thread as settled and it leaves
- ✋ **Right-click a ring to dismiss it**: it leaves until that session starts working again
- 📌 **Always on top**: every Space, over full-screen apps, never minimized, no Dock icon
- ↕️ **Vertical or horizontal**, dragged anywhere, and it remembers where you left it
- ✨ **Animated**: sessions enter, leave and reflow with springs
- 🔔 **A sound when a session ends** (done or failed), toggled from the menu bar icon
- 🚀 **Opens at login**, toggled from its menu bar icon
- 🔒 **Local and read-only**: no network, no extra permissions

<p align="center">
  <img src="docs/screenshots/agent-pill-demo.gif" width="500" alt="A session enters, works, fails and leaves while the pill grows and shrinks" />
</p>

## Quickstart

There are no prebuilt downloads: build it from source. You need **Node 26**, **pnpm 12** and **Rust** stable, plus the
[Tauri prerequisites](https://tauri.app/start/prerequisites/) for macOS.

```bash
git clone https://github.com/andres-aguilar-dev/agent-pill.git && cd agent-pill
corepack enable && pnpm install
pnpm tauri dev          # run it
pnpm demo               # run it with fake sessions
pnpm install-app:mac    # build it and install it in /Applications
```

## Docs

- [How it works](docs/how-it-works.md): where the sessions come from, statuses, permissions, privacy and limitations
- [Building](docs/building.md): requirements, commands, installing, screenshots
- [Architecture](docs/architecture.md): tech stack and project structure
- [Changelog](CHANGELOG.md)

## License

[MIT](LICENSE). Not affiliated with Anthropic, Anysphere (Cursor) or the makers of T3 Code; see [trademarks](docs/trademarks.md).

Claude Code sessions show Claude's official symbol, unaltered, only to identify where they come from (as other
developer tools do), and Cursor chats show Cursor's cube from its official brand assets, unaltered, the same way; T3
Code sessions show a "T3" text badge, with no logo.
