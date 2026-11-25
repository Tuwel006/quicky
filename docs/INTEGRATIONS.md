# Integration contracts and constraints

## Local coding agents

Provider adapters should expose a capability-based interface rather than assuming all agents support the same operations.

Suggested Rust contract:

```rust
pub struct AgentCapabilities {
    pub accepts_images: bool,
    pub can_list_sessions: bool,
    pub can_resume_session: bool,
    pub supports_streaming: bool,
}

pub trait AgentAdapter {
    fn id(&self) -> &'static str;
    fn detect(&self) -> Result<Detection, AgentError>;
    fn capabilities(&self) -> AgentCapabilities;
    // Add async submit/resume/list methods once provider-specific protocols are verified.
}
```

Do not assume a CLI can accept image bytes on stdin. Some tools only accept image paths or use provider-specific attachment conventions. Verify each supported CLI version and document any temporary-file behavior.

### Claude Code
- Detect the `claude` executable.
- Check supported CLI options against the installed version.
- Do not assume its local session store is a stable public API.
- Prefer documented CLI mechanisms for continuing/resuming conversations.

### Codex
- Detect the `codex` executable.
- Verify image input and resume behavior against the installed version.
- Do not assume ChatGPT consumer subscription entitlements imply API access.

### GitHub Copilot
- The available CLI and agent capabilities can vary by product/version.
- Verify the installed command and supported image/session workflow before enabling the adapter.

## Browser providers

ChatGPT, Claude.ai and Gemini consumer websites do not share a universal public interface for message injection. A browser extension can help, but each website needs a separate adapter and compatibility tests. Keep login and cookies inside the user's browser. Never request website passwords.

For a robust supported integration, consider official APIs where the user explicitly configures API credentials. API billing and consumer subscriptions are separate.

## Capability matrix

A provider should declare:
- text input
- image input
- session listing
- session resume
- streaming response
- working-directory support
- authentication status support

Disable UI actions that a provider cannot support.
