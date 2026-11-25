# Roadmap

## Milestone 0 — Runnable foundation (this repository)
- [x] Tauri 2 + Svelte 5 + TypeScript shell
- [x] Provider catalog and local executable discovery
- [x] SQLite metadata and preferences
- [x] Session metadata create/list
- [x] UI interaction prototype

## Milestone 1 — True desktop overlay
- [ ] Toolbar as a compact transparent always-on-top window
- [ ] Separate full-screen transparent selection window
- [ ] Correct click-through and focus transitions
- [ ] Windows/macOS/X11/Wayland behavior matrix
- [ ] Global shortcut callback that shows/hides the toolbar
- [ ] Multi-monitor coordinate normalization and DPI scaling

## Milestone 2 — Native screen capture
- [ ] macOS ScreenCaptureKit implementation and permission flow
- [ ] Windows Graphics Capture implementation and permission flow
- [ ] Linux XDG portal/PipeWire implementation for Wayland
- [ ] X11 capture path
- [ ] Crop selected region into RAM
- [ ] Redaction and buffer lifetime tests
- [ ] No persistent screenshot storage by default

## Milestone 3 — Local agent adapters
- [ ] Claude Code text/image submission and session resume
- [ ] Codex text/image submission and session resume
- [ ] Copilot capability verification and adapter
- [ ] Process cancellation and output streaming
- [ ] Safe argument passing; never concatenate user input into shell commands

## Milestone 4 — Browser extension
- [ ] WebExtension background worker
- [ ] Native messaging bridge
- [ ] ChatGPT adapter
- [ ] Claude.ai adapter
- [ ] Gemini adapter
- [ ] Website compatibility tests and graceful failure states

## Milestone 5 — Product hardening
- [ ] OS credential vault
- [ ] Signed installers and update mechanism
- [ ] Accessibility and keyboard navigation
- [ ] Crash reporting without prompt/screenshot content
- [ ] Resource profiling on all three OS families
