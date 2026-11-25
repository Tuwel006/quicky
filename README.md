# Universal AI Overlay

A lightweight cross-platform desktop foundation for a screen-context AI launcher.

**Stack:** Rust · Tauri 2 · Svelte 5 · TypeScript · SQLite

## Current implementation status

This repository is a runnable foundation, not a claim that every planned integration is complete.

### Implemented
- Tauri 2 desktop shell and Svelte 5 UI.
- Compact floating toolbar visual direction.
- AI provider dropdown with local CLI discovery (`claude`, `codex`, `copilot`).
- Browser provider entries for ChatGPT, Claude.ai and Gemini.
- SQLite persistence for provider seed data, local session metadata and preferences.
- Create/switch local session metadata per provider.
- Selection rectangle interaction in the preview window.
- In-window keyboard shortcuts: Ctrl/⌘ + Shift + Space and Ctrl/⌘ + Enter.
- Editable prompt surface and keyboard submit shortcut within the app.
- Cross-platform Rust project structure.

### Not implemented yet
- Actual capture of the user's desktop or selected physical screen region.
- Sending image bytes to Claude Code, Codex or Copilot.
- Resuming actual external CLI conversations.
- Browser extension and authenticated website injection.
- System-wide global shortcut callback and native per-OS overlay behavior.
- Production-grade multi-monitor and Wayland support.

The preview is deliberately an in-app visual workbench. It is not yet a true desktop-wide transparent overlay. Implement and validate the platform capture/window lifecycle before treating it as production-ready.

## Prerequisites

Install:
- Node.js 20.19+ or 22.12+
- npm
- Rust stable toolchain (`rustup`)
- Tauri 2 platform prerequisites

Official prerequisites:
https://v2.tauri.app/start/prerequisites/

Linux additionally needs the WebKitGTK and appindicator development packages listed in the Tauri prerequisites for your distribution.

## Run in development

From this directory:

```bash
npm install
npm run tauri dev
```

For frontend-only development (no Rust commands/database):

```bash
npm run dev
```

## Type-check and build frontend

```bash
npm run build
```

## Build desktop bundles

```bash
npm run tauri build
```

Artifacts are written under `src-tauri/target/release/bundle/`.

## First test

1. Start with `npm run tauri dev`.
2. Open the provider dropdown. The Rust backend checks whether `claude`, `codex`, and `copilot` are on PATH.
3. Open the session dropdown and create a session.
4. Change the selected provider and confirm its session list is independent.
5. Change selection opacity in Settings and restart; the preference should persist.
6. Close and reopen the app; sessions and preferences should remain.

## Data location

The SQLite database is stored in the operating system's application data directory, in `universal-ai.sqlite3`. It stores metadata only. This build does not capture or persist screenshots.

## Architecture

See:
- `docs/ARCHITECTURE.md`
- `docs/ROADMAP.md`
- `docs/INTEGRATIONS.md`

## Security principles

- Never store provider API keys in SQLite.
- Use the OS credential store for secrets.
- Keep screenshot data in memory where possible.
- If a CLI requires a file path, use a short-lived restrictive temporary file and delete it immediately after use; document this behavior to the user.
- Do not automate private website internals without user consent; website DOM changes can break integrations.
- Treat prompts and screenshots as sensitive data. Do not log their contents.
