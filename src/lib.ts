import { invoke } from "@tauri-apps/api/core";

export type Provider = {
  id: string;
  name: string;
  kind: "local" | "browser" | "api";
  installed: boolean;
  executable: string | null;
  detail: string;
};

export type Session = {
  id: string;
  providerId: string;
  title: string;
  workingDirectory: string | null;
  externalSessionId: string | null;
  createdAt: number;
  lastUsedAt: number;
};

export const isTauri = "__TAURI_INTERNALS__" in window;

export async function loadProviders(): Promise<Provider[]> {
  if (!isTauri) return demoProviders;
  return invoke<Provider[]>("list_providers");
}

export async function loadSessions(providerId: string): Promise<Session[]> {
  if (!isTauri) return [];
  return invoke<Session[]>("list_sessions", { providerId });
}

export async function createSession(providerId: string, title: string): Promise<Session> {
  return invoke<Session>("create_session", { providerId, title });
}

export async function savePreference(key: string, value: string): Promise<void> {
  if (isTauri) await invoke("set_preference", { key, value });
}

export async function getPreference(key: string): Promise<string | null> {
  if (!isTauri) return null;
  return invoke<string | null>("get_preference", { key });
}

export const demoProviders: Provider[] = [
  { id: "claude-code", name: "Claude Code", kind: "local", installed: false, executable: "claude", detail: "Local CLI · detected by the desktop app" },
  { id: "codex", name: "OpenAI Codex", kind: "local", installed: false, executable: "codex", detail: "Local CLI · detected by the desktop app" },
  { id: "copilot", name: "GitHub Copilot", kind: "local", installed: false, executable: "copilot", detail: "Local CLI · detected by the desktop app" },
  { id: "chatgpt-web", name: "ChatGPT", kind: "browser", installed: false, executable: null, detail: "Browser extension integration planned" },
  { id: "claude-web", name: "Claude.ai", kind: "browser", installed: false, executable: null, detail: "Browser extension integration planned" },
  { id: "gemini-web", name: "Gemini", kind: "browser", installed: false, executable: null, detail: "Browser extension integration planned" }
];
