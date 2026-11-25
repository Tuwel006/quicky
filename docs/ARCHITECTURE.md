# Architecture

## Runtime boundaries

```text
Svelte UI
  |
  | Tauri invoke/events
  v
Rust application core
  |-- Provider discovery
  |-- Session metadata
  |-- Preferences
  |-- Window lifecycle (next milestone)
  |-- Platform capture abstraction (next milestone)
  |-- Provider adapters (next milestone)
  |
  +-- SQLite metadata database
  +-- OS credential vault (planned)
  +-- Local agent processes (planned)
  +-- Browser extension via native messaging (planned)
```

## Module ownership

| Module | Responsibility |
|---|---|
| `src/App.svelte` | Toolbar and selection workbench UI |
| `src/lib.ts` | Typed frontend/backend boundary |
| `src-tauri/src/lib.rs` | Tauri commands, SQLite and provider discovery |
| `src-tauri/src/platform/` | Future OS-specific capture/window implementations |
| `src-tauri/src/agents/` | Future agent adapter implementations |
| `docs/INTEGRATIONS.md` | Provider-specific integration contracts |

## Database

- `providers`: known provider catalog.
- `sessions`: local references and metadata. It does not hold provider conversation transcripts.
- `preferences`: simple key/value preferences.

Secrets must live in the OS credential vault, not SQLite.

## Selection and capture lifecycle (target)

1. User invokes the overlay.
2. Platform layer requests screen capture permission if required.
3. A native screen frame is acquired.
4. User selects a region.
5. Region pixels are copied to an in-memory buffer.
6. User types the prompt in the selection surface.
7. User chooses provider and session.
8. Adapter submits prompt plus image.
9. Buffer is released as soon as safe.
10. No screenshot is added to history by default.

The current code implements only an in-window selection preview, not steps 2–5 or 8–9.
