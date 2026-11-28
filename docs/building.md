# Building Agent Pill

There are no prebuilt downloads: Agent Pill is built from source on the Mac it runs on.

## Requirements

| Tool  | Version          | Notes                                                                   |
| ----- | ---------------- | ----------------------------------------------------------------------- |
| Node  | **26**           | pinned in `.nvmrc` (`nvm use`)                                          |
| pnpm  | **12** (12.14.0) | pinned in `package.json`; `corepack enable` installs that exact version |
| Rust  | stable           | via [rustup](https://rustup.rs)                                         |
| macOS | 13+              | plus the Xcode Command Line Tools (`xcode-select --install`)            |

## Commands

```bash
nvm use               # Node 26 (see .nvmrc)
pnpm install
pnpm tauri dev        # development
pnpm demo             # development with fake sessions in every status (AGENT_PILL_DEMO=1)
pnpm install-app:mac  # release build, installed in /Applications and opened
pnpm tauri build      # release build only (src-tauri/target/release/bundle/macos)
pnpm icons:mac        # regenerates the app and menu bar icons (scripts/make-icons.swift)
pnpm lint             # Biome + Clippy
pnpm format           # Biome + rustfmt
cd src-tauri && cargo test
```

## Installing

`pnpm install-app:mac` builds the app, quits the running copy, replaces `/Applications/Agent Pill.app` and opens it.
The first launch from `/Applications` registers it to open at login (see [How it works](how-it-works.md#opening-at-login)).

The app is signed ad hoc, not with an Apple Developer ID. On the Mac that built it that's enough; if you copy it to
another Mac, macOS will refuse to open it the first time: right-click the app › **Open**, or run
`xattr -dr com.apple.quarantine "/Applications/Agent Pill.app"`.

To uninstall: **Quit Agent Pill** from its menu bar icon, then delete the app, `~/Library/LaunchAgents/Agent Pill.plist`
and `~/Library/Application Support/dev.andres.agentpill`.

## Screenshots

The screenshots in the README come from the demo mode, zoomed so they're sharp on a 1x display:

```bash
AGENT_PILL_DEMO=1 AGENT_PILL_ZOOM=2 pnpm tauri dev
```

## CI

GitHub Actions runs Biome, the TypeScript check and the frontend build on Linux, and rustfmt, Clippy (warnings as
errors) and the Rust tests on macOS.
