# Agent Pill

Widget flotante macOS (Tauri v2 + React/TS): sesiones T3 Code y Claude Code (working/waiting/done/failed).

- Screaming architecture: carpetas por dominio, nunca por tipo (`components/`, `utils/`, `services/` ✗).
- Archivos en camelCase, también en Rust (`#![allow(non_snake_case)]`).
- Marcas: Claude = símbolo oficial sin alterar (`sessionRing/claudeSymbol.svg`, fuera de Biome); T3 = solo texto.
- `~/.claude` y `~/.t3` solo lectura; nunca leer `*.key`. Formatos internos: si fallan → vacío, sin crash.

`src-tauri/src/`: `sessions/` modelo + poller 1.5s · `claudeCode/` `~/.claude/sessions/*.json` · `t3Code/` `statev2.sqlite` read-only · `floatingWindow/` sin Dock, nivel 25, todos los Spaces, recuerda la posición, hover relevado desde Rust (`:hover` no funciona: la ventana nunca es key) · `launchAtLogin/` LaunchAgent · `singleInstance/` flock · `menuBar/` ícono de barra de menús (salir, abrir al iniciar, sonido) · `finishSound/` sonido al terminar · `sessionApp/` clic en un anillo → abre la app (T3 o la que lanzó `claude`)
`src/`: `sessions/` tipos + hooks · `sessionRing/` anillo · `floatingWidget/` pill, drag, orientación, animaciones (`motion`), ventana ajustada al contenido

`pnpm tauri dev` · `pnpm install-app:mac` · `pnpm icons:mac` · `pnpm demo` (solo sesiones falsas) · `pnpm lint` · `pnpm format` · `cargo test` (en `src-tauri`)
