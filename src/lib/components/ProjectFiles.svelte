<script lang="ts">
  // Files of one project: tree on the left, editor with tabs on the right.
  import { onMount } from "svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { api } from "$lib/api";
  import { files } from "$lib/files.svelte";
  import { i18n } from "$lib/i18n.svelte";
  import { rig } from "$lib/store.svelte";
  import FileTree from "./FileTree.svelte";
  import CodeEditor from "./CodeEditor.svelte";

  let { url, running }: { url: string | null; running: boolean } = $props();

  const t = $derived(i18n.t.files);
  const project = $derived(files.project!);
  const tab = $derived(files.activeTab);

  let tree: FileTree;

  // Tree width, adjustable and remembered
  const WIDTH_KEY = "anvil.files.treeWidth";
  let width = $state(Number(localStorage.getItem(WIDTH_KEY)) || 240);
  let dragging = $state(false);

  function startDrag(event: PointerEvent) {
    const handle = event.currentTarget as HTMLElement;
    handle.setPointerCapture(event.pointerId);
    dragging = true;
    const startX = event.clientX;
    const startWidth = width;
    const move = (e: PointerEvent) => (width = Math.min(480, Math.max(170, startWidth + e.clientX - startX)));
    const up = () => {
      dragging = false;
      localStorage.setItem(WIDTH_KEY, String(width));
      handle.removeEventListener("pointermove", move);
      handle.removeEventListener("pointerup", up);
    };
    handle.addEventListener("pointermove", move);
    handle.addEventListener("pointerup", up);
  }

  function onResizeKey(event: KeyboardEvent) {
    const step = event.key === "ArrowLeft" ? -16 : event.key === "ArrowRight" ? 16 : 0;
    if (!step) return;
    event.preventDefault();
    width = Math.min(480, Math.max(170, width + step));
    localStorage.setItem(WIDTH_KEY, String(width));
  }

  onMount(() => {
    // Back from Explorer or VS Code: catch changes the watcher may have missed
    const refresh = () => rig.run(() => files.refresh());
    window.addEventListener("focus", refresh);
    return () => window.removeEventListener("focus", refresh);
  });

  function onTabKey(event: MouseEvent, path: string) {
    // Middle click closes, like in a browser
    if (event.button === 1) {
      event.preventDefault();
      files.close(path);
    }
  }

  // ---------------------------------------------------------------------------
  // Questions before something unsaved is lost

  // A question about one file is shown only while that file is open; switching
  // away from a "close?" question cancels it.
  $effect(() => {
    const p = files.prompt;
    if (p?.kind === "close" && p.path !== files.active) files.prompt = null;
  });
  const prompt = $derived(
    files.prompt && "path" in files.prompt && files.prompt.path !== files.active ? null : files.prompt,
  );

  const promptTab = $derived(
    files.prompt && "path" in files.prompt ? files.tabs.find((x) => x.path === (files.prompt as { path: string }).path) : undefined,
  );

  async function saveAndContinue() {
    const p = files.prompt;
    if (!p) return;
    if (p.kind === "close") {
      if (await files.save(p.path)) files.close(p.path);
    } else if (p.kind === "conflict") {
      await files.save(p.path, true);
    } else if (await files.saveAll()) {
      files.prompt = null;
      if (p.kind === "leave") files.leave(true);
      else api.quitApp();
    }
  }

  function discard() {
    const p = files.prompt;
    if (!p) return;
    if (p.kind === "close") files.close(p.path, true);
    else if (p.kind === "conflict") files.reload(p.path);
    else if (p.kind === "leave") files.leave(true);
    else api.quitApp();
  }

  const promptText = $derived.by(() => {
    const p = files.prompt;
    if (!p) return "";
    const n = files.dirtyTabs.length;
    if (p.kind === "close") return t.closePrompt(promptTab?.name ?? "");
    if (p.kind === "conflict") return t.conflictPrompt(promptTab?.name ?? "");
    if (p.kind === "leave") return t.leavePrompt(n);
    return t.quitPrompt(n);
  });

  function onkeydown(event: KeyboardEvent) {
    if (!event.ctrlKey || event.altKey) return;
    const key = event.key.toLowerCase();
    // Ctrl+Shift+S is taken: it starts or stops all services
    if (key === "w" && !event.shiftKey && files.active) {
      event.preventDefault();
      files.close(files.active);
    } else if (key === "tab" && files.tabs.length > 1) {
      event.preventDefault();
      const i = files.tabs.findIndex((x) => x.path === files.active);
      const next = (i + (event.shiftKey ? -1 : 1) + files.tabs.length) % files.tabs.length;
      files.active = files.tabs[next].path;
    }
  }
</script>

<svelte:window {onkeydown} />

<header>
  <div class="title">
    <button class="back" onclick={() => files.leave()}>
      <span aria-hidden="true">←</span>
      {i18n.t.projects.title}
    </button>
    <h1>{project}</h1>
  </div>
  <div class="head-actions">
    {#if files.vscode}
      <button
        class="btn"
        title={t.vscodeHint}
        onclick={() => rig.run(() => api.openInVscode(project, files.active))}>{t.vscode}</button
      >
    {/if}
    <button class="btn" title={i18n.t.projects.folderHint} onclick={() => rig.run(() => api.openProject(project))}>
      {i18n.t.projects.folder}
    </button>
    <button class="btn" title={i18n.t.projects.terminalHint} onclick={() => rig.run(() => api.openTerminal(project))}>
      {i18n.t.projects.terminal}
    </button>
    <button class="btn primary" disabled={!running || !url} onclick={() => url && openUrl(url)}>
      {i18n.t.projects.open}
    </button>
  </div>
</header>

<div class="workbench" class:dragging style:--tree={`${width}px`}>
  <aside>
    <div class="bar">
      <span class="label">{t.files}</span>
      <button class="icon-btn" title={t.newFile} aria-label={t.newFile} onclick={() => tree.startNew(false)}>
        <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 2.5h5l3 3v8H4z M9 2.5v3h3 M8 8v4 M6 10h4" /></svg>
      </button>
      <button class="icon-btn" title={t.newFolder} aria-label={t.newFolder} onclick={() => tree.startNew(true)}>
        <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M2 4.5h4l1.5 1.5H14v7H2z M8 8v4 M6 10h4" /></svg>
      </button>
      <button class="icon-btn" title={t.refresh} aria-label={t.refresh} onclick={() => rig.run(() => files.refresh())}>
        <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M13 8a5 5 0 1 1-1.5-3.6 M13 2.5v2.5h-2.5" /></svg>
      </button>
    </div>
    <FileTree bind:this={tree} />
  </aside>

  <!-- A focusable separator is a valid splitter (WAI-ARIA window splitter pattern) -->
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_no_noninteractive_tabindex -->
  <div
    class="resize"
    role="separator"
    aria-orientation="vertical"
    aria-valuenow={width}
    aria-valuemin={170}
    aria-valuemax={480}
    aria-label={t.resize}
    tabindex="0"
    onpointerdown={startDrag}
    onkeydown={onResizeKey}
  ></div>

  <section class="pane">
    {#if files.tabs.length}
      <div class="tabs" role="tablist">
        {#each files.tabs as item (item.path)}
          <div class="tab" class:active={item.path === files.active} class:missing={item.missing}>
            <button
              role="tab"
              aria-selected={item.path === files.active}
              title={item.path}
              onclick={() => (files.active = item.path)}
              onauxclick={(e) => onTabKey(e, item.path)}
              onmousedown={(e) => e.button === 1 && e.preventDefault()}
            >
              {item.name}
            </button>
            <button
              class="close"
              class:dirty={item.dirty}
              title={item.dirty ? t.unsavedClose : t.close}
              aria-label={t.close}
              onclick={() => files.close(item.path)}
            >
              <span class="x" aria-hidden="true">×</span>
            </button>
          </div>
        {/each}
      </div>
    {/if}

    {#if prompt}
      <div class="prompt" role="alertdialog" aria-label={promptText}>
        <span>{promptText}</span>
        <span class="prompt-actions">
          <button class="btn primary" onclick={saveAndContinue}>
            {prompt.kind === "conflict" ? t.overwrite : prompt.kind === "close" ? t.save : t.saveAll}
          </button>
          <button class="btn" onclick={discard}>
            {prompt.kind === "conflict" ? t.reloadDisk : t.discard}
          </button>
          {#if prompt.kind === "conflict"}
            <button class="btn" onclick={() => files.keepMine(prompt.path)}>{t.keepMine}</button>
          {:else}
            <button class="btn" onclick={() => (files.prompt = null)}>{t.cancel}</button>
          {/if}
        </span>
      </div>
    {:else if tab?.external}
      <div class="prompt">
        <span>{t.externalChange(tab.name)}</span>
        <span class="prompt-actions">
          <button class="btn" onclick={() => files.reload(tab.path)}>{t.reloadDisk}</button>
          <button class="btn" onclick={() => files.keepMine(tab.path)}>{t.keepMine}</button>
        </span>
      </div>
    {:else if tab?.missing}
      <div class="prompt">
        <span>{t.missing(tab.name)}</span>
        <span class="prompt-actions">
          <button class="btn" onclick={() => files.save(tab.path)}>{t.saveAgain}</button>
          <button class="btn" onclick={() => files.close(tab.path, true)}>{t.close}</button>
        </span>
      </div>
    {/if}

    <CodeEditor />

    {#if !files.tabs.length}
      <div class="placeholder">
        <p>{t.pick}</p>
        <ul>
          <li><kbd>{i18n.t.nav.shortcut("S")}</kbd> {t.keySave}</li>
          <li><kbd>{i18n.t.nav.shortcut("F")}</kbd> {t.keySearch}</li>
          <li><kbd>{i18n.t.nav.shortcut("W")}</kbd> {t.keyClose}</li>
          <li><kbd>F2</kbd> {t.keyRename}</li>
        </ul>
      </div>
    {/if}

    {#if tab}
      <footer>
        <span>{t.position(files.cursor.line, files.cursor.col)}</span>
        <span class="spacer"></span>
        {#if tab.format.encoding === "latin1"}
          <span class="warn" title={t.latin1Hint}>Latin-1</span>
        {:else}
          <span>UTF-8{tab.format.bom ? " BOM" : ""}</span>
        {/if}
        <span>{tab.format.crlf ? "CRLF" : "LF"}</span>
        <span>{tab.language ?? t.plainText}</span>
      </footer>
    {/if}
  </section>
</div>

<style>
  header {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 1rem;
  }
  .title {
    display: grid;
    gap: 0.15rem;
    min-width: 0;
  }
  .back {
    justify-self: start;
    display: inline-flex;
    gap: 0.35rem;
    padding: 0;
    border: 0;
    background: none;
    color: var(--faint);
    font-size: var(--t-small);
  }
  .back:hover {
    color: var(--amber);
  }
  h1 {
    margin: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: var(--display);
    font-size: var(--t-title);
    font-weight: 700;
    line-height: 1.1;
  }
  .head-actions {
    display: flex;
    flex: none;
    gap: 0.4rem;
  }

  .workbench {
    flex: 1;
    min-height: 18rem;
    display: grid;
    grid-template-columns: var(--tree) 0.6rem minmax(0, 1fr);
    background: var(--rail);
    border: 1px solid var(--line);
    border-radius: var(--r-unit);
    overflow: hidden;
  }
  .workbench.dragging {
    cursor: col-resize;
    user-select: none;
  }

  aside {
    display: flex;
    flex-direction: column;
    min-height: 0;
    min-width: 0;
    background: var(--panel);
  }
  .bar {
    display: flex;
    align-items: center;
    gap: 0.1rem;
    height: 2.4rem;
    padding: 0 0.35rem 0 0.85rem;
    border-bottom: 1px solid var(--line);
  }
  .label {
    flex: 1;
    font-family: var(--display);
    font-size: 0.875rem;
    font-weight: 600;
    color: var(--faint);
  }
  .icon-btn {
    display: grid;
    place-items: center;
    width: 1.75rem;
    height: 1.75rem;
    border: 0;
    border-radius: 7px;
    background: none;
    color: var(--muted);
  }
  .icon-btn:hover {
    color: var(--text);
    background: var(--hover-tint);
  }
  .icon-btn svg {
    width: 1rem;
    height: 1rem;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.3;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .resize {
    position: relative;
    cursor: col-resize;
    background: var(--panel);
    outline: none;
  }
  .resize::after {
    content: "";
    position: absolute;
    top: 0;
    bottom: 0;
    left: calc(50% - 0.5px);
    width: 1px;
    background: var(--line);
    transition: background 0.15s;
  }
  .resize:hover::after,
  .resize:focus-visible::after,
  .dragging .resize::after {
    left: calc(50% - 1px);
    width: 2px;
    background: var(--heat-3);
  }

  .pane {
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }

  .tabs {
    display: flex;
    flex: none;
    height: 2.4rem;
    overflow-x: auto;
    overflow-y: hidden;
    background: var(--panel);
    border-bottom: 1px solid var(--line);
    scrollbar-width: thin;
  }
  .tab {
    position: relative;
    display: flex;
    align-items: center;
    flex: none;
    max-width: 14rem;
    border-right: 1px solid var(--line);
    color: var(--muted);
  }
  .tab > button[role="tab"] {
    min-width: 0;
    height: 100%;
    padding: 0 0.25rem 0 0.8rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    border: 0;
    background: none;
    color: inherit;
    font-size: var(--t-base);
  }
  .tab:hover {
    color: var(--text);
  }
  .tab.active {
    background: var(--rail);
    color: var(--text);
  }
  .tab.active::after {
    content: "";
    position: absolute;
    left: 0;
    right: 0;
    top: 0;
    height: 2px;
    background: var(--glow);
  }
  /* Covers the tab bar's bottom border, so the tab merges into the editor */
  .tab.active::before {
    content: "";
    position: absolute;
    left: 0;
    right: 0;
    bottom: -1px;
    height: 1px;
    background: var(--rail);
  }
  .tab.missing > button[role="tab"] {
    text-decoration: line-through;
    opacity: 0.7;
  }
  .close {
    display: grid;
    place-items: center;
    width: 1.4rem;
    height: 1.4rem;
    margin-right: 0.35rem;
    border: 0;
    border-radius: 5px;
    background: none;
    color: var(--faint);
    font-size: 1rem;
    line-height: 1;
  }
  .close:hover {
    color: var(--text);
    background: var(--hover-tint);
  }
  /* Unsaved: a glowing dot that turns into × under the pointer */
  .close.dirty .x {
    font-size: 0;
    width: 0.45rem;
    height: 0.45rem;
    border-radius: 50%;
    background: var(--heat-3);
    box-shadow: 0 0 6px var(--heat-3);
  }
  .close.dirty:hover .x {
    font-size: 1rem;
    width: auto;
    height: auto;
    background: none;
    box-shadow: none;
  }

  .prompt {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem 1rem;
    padding: 0.5rem 0.6rem 0.5rem 1rem;
    border-bottom: 1px solid color-mix(in srgb, var(--heat-3) 30%, var(--line));
    background: linear-gradient(90deg, color-mix(in srgb, var(--heat-3) 10%, transparent), transparent 70%), var(--face);
    box-shadow: inset 3px 0 0 var(--heat-3);
    font-size: var(--t-base);
  }
  .prompt-actions {
    display: flex;
    gap: 0.4rem;
  }

  .placeholder {
    position: absolute;
    inset: 0;
    display: grid;
    place-content: center;
    gap: 0.8rem;
    color: var(--faint);
    font-size: var(--t-base);
    text-align: center;
  }
  .placeholder p {
    margin: 0;
    color: var(--muted);
  }
  .placeholder ul {
    display: grid;
    gap: 0.35rem;
    margin: 0;
    padding: 0;
    list-style: none;
    text-align: left;
  }
  kbd {
    display: inline-block;
    min-width: 4.6rem;
    margin-right: 0.4rem;
    font-family: var(--mono);
    font-size: var(--t-small);
    color: var(--muted);
  }

  footer {
    display: flex;
    flex: none;
    gap: 1rem;
    height: 1.6rem;
    align-items: center;
    padding: 0 0.85rem;
    border-top: 1px solid var(--line);
    background: var(--panel);
    color: var(--faint);
    font-family: var(--mono);
    font-size: 0.6875rem;
  }
  .spacer {
    flex: 1;
  }
  .warn {
    color: var(--amber);
  }
</style>
