<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import {
    Scan, ChevronDown, Folder, Send, Settings, Plus, Check,
    Sparkles, Search, Monitor, X, Command, Info, RefreshCw
  } from "@lucide/svelte";
  import {
    isTauri, loadProviders, loadSessions, createSession, getPreference,
    savePreference, type Provider, type Session, demoProviders
  } from "./lib";

  let providers: Provider[] = $state(demoProviders);
  let selectedProvider = $state("claude-code");
  let sessions: Session[] = $state([]);
  let selectedSession = $state("");
  let toolbarMenu = $state<"provider" | "session" | "settings" | null>(null);
  let sessionSearch = $state("");
  let prompt = $state("");
  let selecting = $state(false);
  let selection = $state({ x: 15, y: 37, width: 62, height: 40 });
  let dragging = $state(false);
  let dragStart = $state({ x: 0, y: 0 });
  let status = $state("Ready");
  let showInfo = $state(false);
  let opacity = $state(0.22);

  const activeProvider = $derived(providers.find(p => p.id === selectedProvider) ?? providers[0]);
  const activeSession = $derived(sessions.find(s => s.id === selectedSession));
  const filteredSessions = $derived(sessions.filter(s => s.title.toLowerCase().includes(sessionSearch.toLowerCase())));

  onMount(async () => {
    try {
      providers = await loadProviders();
      const savedProvider = await getPreference("default_provider");
      if (savedProvider && providers.some(p => p.id === savedProvider)) selectedProvider = savedProvider;
      const savedOpacity = await getPreference("selection_opacity");
      if (savedOpacity) opacity = Number(savedOpacity);
      await refreshSessions();
    } catch (error) {
      status = `Could not load local data: ${String(error)}`;
    }
  });

  async function refreshSessions() {
    if (!isTauri) { sessions = []; selectedSession = ""; return; }
    sessions = await loadSessions(selectedProvider);
    if (!sessions.some(s => s.id === selectedSession)) selectedSession = sessions[0]?.id ?? "";
  }

  async function chooseProvider(provider: Provider) {
    selectedProvider = provider.id;
    toolbarMenu = null;
    await savePreference("default_provider", provider.id);
    await refreshSessions();
  }

  async function newSession() {
    const title = prompt.trim().slice(0, 48) || `${activeProvider.name} session`;
    if (!isTauri) {
      status = "Run the desktop app to create a persistent session.";
      toolbarMenu = null;
      return;
    }
    try {
      const created = await createSession(selectedProvider, title);
      await refreshSessions();
      selectedSession = created.id;
      toolbarMenu = null;
      status = "Local session created";
    } catch (error) {
      status = `Session creation failed: ${String(error)}`;
    }
  }

  function beginSelection(event: PointerEvent) {
    if (!selecting) return;
    const target = event.currentTarget as HTMLElement;
    const rect = target.getBoundingClientRect();
    dragStart = { x: event.clientX - rect.left, y: event.clientY - rect.top };
    selection = { x: dragStart.x / rect.width * 100, y: dragStart.y / rect.height * 100, width: 0, height: 0 };
    dragging = true;
    target.setPointerCapture(event.pointerId);
  }

  function moveSelection(event: PointerEvent) {
    if (!dragging) return;
    const target = event.currentTarget as HTMLElement;
    const rect = target.getBoundingClientRect();
    const x = event.clientX - rect.left;
    const y = event.clientY - rect.top;
    selection = {
      x: Math.min(dragStart.x, x) / rect.width * 100,
      y: Math.min(dragStart.y, y) / rect.height * 100,
      width: Math.abs(x - dragStart.x) / rect.width * 100,
      height: Math.abs(y - dragStart.y) / rect.height * 100
    };
  }

  function endSelection() {
    dragging = false;
    selecting = false;
    status = "Area marked · native capture integration is not enabled yet";
  }

  async function submitPrompt() {
    if (!prompt.trim()) { status = "Write a prompt first"; return; }
    if (!selectedSession) {
      status = "Choose an existing session or create a new one first";
      toolbarMenu = "session";
      return;
    }
    status = "Prompt prepared · provider execution adapter is not enabled yet";
    showInfo = true;
  }

  function toggleSelection() {
    selecting = !selecting;
    toolbarMenu = null;
    status = selecting ? "Drag over the preview to mark an area" : "Selection mode closed";
  }

  function handleKeydown(event: KeyboardEvent) {
    if ((event.metaKey || event.ctrlKey) && event.shiftKey && event.code === "Space") {
      event.preventDefault();
      toggleSelection();
    }
    if (event.key === "Escape") {
      toolbarMenu = null;
      selecting = false;
    }
    if ((event.metaKey || event.ctrlKey) && event.key === "Enter") {
      event.preventDefault();
      submitPrompt();
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<main class="app-shell">
  <div class="desktop-preview" aria-label="Desktop context preview">
    <div class="editor-window">
      <div class="editor-top"><span class="traffic red"></span><span class="traffic yellow"></span><span class="traffic green"></span><span class="editor-title">workspace — App.tsx</span></div>
      <div class="editor-body">
        <aside class="fake-sidebar">
          <span>EXPLORER</span><b>⌄ src</b><p>　components</p><p>　hooks</p><p>　utils</p><p>　App.tsx</p><p>　main.ts</p><b>⌄ packages</b><p>　agent-core</p><p>　shared-types</p>
        </aside>
        <section class="code-area">
          <div class="tab">App.tsx　×</div>
          <pre><span class="muted">01</span>  <span class="pink">import</span> &#123; useState &#125; <span class="pink">from</span> <span class="green">'react'</span>;
<span class="muted">02</span>
<span class="muted">03</span>  <span class="purple">export default function</span> <span class="yellow">App</span>() &#123;
<span class="muted">04</span>    <span class="pink">const</span> [ready, setReady] = useState(<span class="blue">true</span>);
<span class="muted">05</span>
<span class="muted">06</span>    <span class="pink">return</span> (
<span class="muted">07</span>      &lt;<span class="yellow">main</span> className=<span class="green">"workspace"</span>&gt;
<span class="muted">08</span>        &lt;<span class="yellow">Header</span> /&gt;
<span class="muted">09</span>        &lt;<span class="yellow">AgentPanel</span> ready=&#123;ready&#125; /&gt;
<span class="muted">10</span>      &lt;/<span class="yellow">main</span>&gt;
<span class="muted">11</span>    );
<span class="muted">12</span>  &#125;</pre>
        </section>
      </div>
    </div>
  </div>

  <div class="toolbar-wrap">
    <div class="toolbar">
      <button class:active={selecting} class="tool-icon select-button" title="Select screen area (Ctrl/⌘ + Shift + Space)" onclick={toggleSelection}><Scan size={18}/><ChevronDown size={12}/></button>
      <span class="separator"></span>
      <button class="tool-select provider-select" onclick={() => toolbarMenu = toolbarMenu === "provider" ? null : "provider"}>
        <span class="provider-mark">{activeProvider?.id === "claude-code" || activeProvider?.id === "claude-web" ? "✳" : activeProvider?.id === "codex" ? "◎" : activeProvider?.id === "gemini" ? "✦" : "◈"}</span>
        <span>{activeProvider?.name ?? "Select AI"}</span><ChevronDown size={13}/>
      </button>
      <span class="separator"></span>
      <button class="tool-select session-select" onclick={() => toolbarMenu = toolbarMenu === "session" ? null : "session"}>
        <Folder size={16}/><span class="session-name">{activeSession?.title ?? "Choose session"}</span><ChevronDown size={13}/>
      </button>
      <span class="separator"></span>
      <button class="send-button" title="Submit (Ctrl/⌘ + Enter)" onclick={submitPrompt}><Send size={17}/></button>
      <button class="tool-icon settings-button" title="Settings" onclick={() => toolbarMenu = toolbarMenu === "settings" ? null : "settings"}><Settings size={17}/></button>
    </div>

    {#if toolbarMenu === "provider"}
      <div class="popover provider-popover">
        <div class="popover-heading">AI tools <span class="live-dot"></span></div>
        {#each providers as provider}
          <button class="menu-row" class:selected={selectedProvider === provider.id} onclick={() => chooseProvider(provider)}>
            <span class="provider-mark small">{provider.id.includes("claude") ? "✳" : provider.id === "codex" ? "◎" : provider.id.includes("gemini") ? "G" : "◈"}</span>
            <span class="menu-label">{provider.name}</span>
            {#if selectedProvider === provider.id}<Check size={15}/>{/if}
            {#if provider.kind === "local"}<span class:detected={provider.installed} class="provider-status">{provider.installed ? "Found" : "Not found"}</span>{/if}
          </button>
        {/each}
        <div class="popover-foot"><Info size={13}/> Provider availability is checked locally</div>
      </div>
    {:else if toolbarMenu === "session"}
      <div class="popover session-popover">
        <div class="popover-heading">Sessions <button class="tiny-action" onclick={refreshSessions} title="Refresh"><RefreshCw size={13}/></button></div>
        <div class="search-box"><Search size={14}/><input bind:value={sessionSearch} placeholder="Search sessions..." /></div>
        {#if filteredSessions.length}
          {#each filteredSessions as session}
            <button class="menu-row" class:selected={selectedSession === session.id} onclick={() => { selectedSession = session.id; toolbarMenu = null; }}>
              <Folder size={15}/><span class="menu-label">{session.title}</span>
              {#if selectedSession === session.id}<span class="active-label">Active</span>{/if}
            </button>
          {/each}
        {:else}
          <div class="empty-state">No saved sessions for {activeProvider?.name}.</div>
        {/if}
        <button class="new-session" onclick={newSession}><Plus size={15}/> New Session</button>
      </div>
    {:else if toolbarMenu === "settings"}
      <div class="popover settings-popover">
        <div class="popover-heading">Preferences</div>
        <label class="setting-label">Selection tint opacity <strong>{Math.round(opacity * 100)}%</strong></label>
        <input class="range" type="range" min="0.08" max="0.45" step="0.01" bind:value={opacity} oninput={() => savePreference("selection_opacity", String(opacity))}/>
        <p class="setting-note">Lower opacity keeps more of the underlying screen visible.</p>
        <button class="menu-row" onclick={() => showInfo = !showInfo}><Info size={14}/> About integrations</button>
      </div>
    {/if}
  </div>

  <section class="selection-stage" onpointerdown={beginSelection} onpointermove={moveSelection} onpointerup={endSelection} aria-label="Screen selection preview">
    <div class="selection-hint">{#if selecting} <Scan size={13}/> Drag to select an area {:else} <span class="hint-dot"></span> Screen context preview {/if}</div>
    <div class="selection-box" style={`left:${selection.x}%;top:${selection.y}%;width:${selection.width}%;height:${selection.height}%;--tint:${opacity}`} class:selecting>
      <div class="selection-text">
        <textarea bind:value={prompt} placeholder="Type your prompt here..." aria-label="Prompt for selected area" onpointerdown={(e) => e.stopPropagation()}></textarea>
      </div>
      <span class="handle top-left"></span><span class="handle top-right"></span><span class="handle bottom-left"></span><span class="handle bottom-right"></span>
      <span class="dimension-tag">Selected area</span>
    </div>
  </section>

  <div class="status-bar"><span class="status-indicator"></span>{status}<span class="status-spacer"></span><kbd>⌘/Ctrl</kbd><span>+</span><kbd>Enter</kbd><span class="status-help">Send prompt</span></div>

  {#if showInfo}
    <div class="notice">
      <button class="notice-close" onclick={() => showInfo = false}><X size={14}/></button>
      <strong>Integration status</strong>
      <p>This build includes local provider discovery and persistent session metadata. Sending screenshots to agents and browser website automation are intentionally not wired yet. See docs/INTEGRATIONS.md before enabling those capabilities.</p>
    </div>
  {/if}
</main>
