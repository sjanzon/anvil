<script lang="ts">
  import { onMount } from "svelte";
  import { api, type LogFile } from "$lib/api";
  import { i18n } from "$lib/i18n.svelte";
  import { levelOf, rig } from "$lib/store.svelte";

  let { file = $bindable<string | null>(null) }: { file?: string | null } = $props();

  const t = $derived(i18n.t.logs);

  type Kind = "error" | "access" | "console" | "server" | "slow" | "query";

  /** Known services in the order they appear in the list */
  const SERVICES: [key: string, name: string][] = [
    ["apache", "Apache"],
    ["php", "PHP"],
    ["mariadb", "MariaDB"],
    ["mysql", "MySQL"],
    ["postgresql", "PostgreSQL"],
    ["mailpit", "Mailpit"],
  ];

  interface Entry {
    file: LogFile;
    service: string | null;
    kind: Kind | null;
  }

  /** Split a file name into service and kind, e.g. `apache_error.log` → Apache / Error */
  function describe(f: LogFile): Entry {
    const base = f.name.replace(/\.log$/, "");
    for (const [key] of SERVICES) {
      if (base === key) return { file: f, service: key, kind: "server" };
      if (base.startsWith(`${key}_`)) {
        const rest = base.slice(key.length + 1);
        const kind = (["error", "access", "console", "slow", "query"] as const).find((k) => k === rest) ?? null;
        return { file: f, service: key, kind };
      }
    }
    return { file: f, service: null, kind: null };
  }

  const KIND_ORDER: (Kind | null)[] = ["error", "server", "slow", "query", "access", "console", null];

  const groups = $derived.by(() => {
    const entries = rig.logFiles.map(describe);
    const result: { name: string; entries: Entry[] }[] = [];
    for (const [key, name] of SERVICES) {
      const list = entries.filter((e) => e.service === key);
      if (list.length) result.push({ name, entries: sortEntries(list) });
    }
    const rest = entries.filter((e) => e.service === null);
    if (rest.length) result.push({ name: t.other, entries: rest });
    return result;
  });

  function sortEntries(list: Entry[]) {
    return [...list].sort((a, b) => KIND_ORDER.indexOf(a.kind) - KIND_ORDER.indexOf(b.kind));
  }

  function title(e: Entry) {
    if (e.kind) return t.kinds[e.kind];
    // Unknown file: drop the service prefix, make the rest readable
    const base = e.file.name.replace(/\.log$/, "");
    const rest = e.service ? base.slice(e.service.length + 1) : base;
    return rest.replace(/[_-]+/g, " ");
  }

  function serviceName(key: string | null) {
    return SERVICES.find(([k]) => k === key)?.[1] ?? null;
  }

  const current = $derived(rig.logFiles.map(describe).find((e) => e.file.name === file) ?? null);

  function formatSize(bytes: number) {
    if (bytes === 0) return "0 B";
    if (bytes < 1024) return `${bytes} B`;
    const kb = bytes / 1024;
    if (kb < 1024) return `${kb.toFixed(kb < 10 ? 1 : 0).replace(".", i18n.t.decimal)} KB`;
    const mb = kb / 1024;
    return `${mb.toFixed(1).replace(".", i18n.t.decimal)} MB`;
  }

  let filter = $state("");
  let follow = $state(true);
  // Remember line wrapping so the setting survives a restart
  let wrap = $state(localStorage.getItem("anvil.logWrap") !== "0");
  $effect(() => localStorage.setItem("anvil.logWrap", wrap ? "1" : "0"));
  let scroller: HTMLDivElement | undefined = $state();

  const lines = $derived(file ? (rig.logs[file] ?? []) : []);
  const shown = $derived.by(() => {
    const needle = filter.trim().toLowerCase();
    return needle ? lines.filter((l) => l.toLowerCase().includes(needle)) : lines;
  });

  // Keep sizes up to date while the page is open
  onMount(() => {
    rig.run(() => rig.refreshLogFiles());
    const timer = setInterval(() => rig.run(() => rig.refreshLogFiles()), 2000);
    return () => clearInterval(timer);
  });

  // Without a selection, open the first file with content
  $effect(() => {
    if (file && rig.logFiles.some((f) => f.name === file)) return;
    const first = groups.flatMap((g) => g.entries).find((e) => e.file.size > 0) ?? groups[0]?.entries[0];
    if (first) file = first.file.name;
  });

  // When switching files, fetch the latest state from the backend
  $effect(() => {
    if (file) {
      const name = file;
      follow = true;
      rig.run(() => rig.loadLog(name));
    }
  });

  // Auto-scroll to the end while "follow" is active
  $effect(() => {
    shown.length;
    if (follow && scroller) {
      queueMicrotask(() => scroller && (scroller.scrollTop = scroller.scrollHeight));
    }
  });

  // Clearing in two steps: first click asks, second click clears
  let confirming = $state(false);
  let confirmTimer: ReturnType<typeof setTimeout> | undefined;

  function clearClicked() {
    if (!file) return;
    if (confirming) {
      const name = file;
      disarm();
      rig.clearLog(name);
      return;
    }
    confirming = true;
    confirmTimer = setTimeout(disarm, 4000);
  }

  function disarm() {
    confirming = false;
    clearTimeout(confirmTimer);
  }

  // Switching files cancels a pending confirmation
  $effect(() => {
    file;
    disarm();
  });

  /** Scrolling up means the user wants to read: pause following */
  function onScroll() {
    if (!scroller) return;
    const atBottom = scroller.scrollHeight - scroller.scrollTop - scroller.clientHeight < 24;
    follow = atBottom;
  }
</script>

<div class="logs">
  <aside aria-label={t.filesLabel}>
    {#each groups as group (group.name)}
      <div class="group">
        <p>{group.name}</p>
        {#each group.entries as e (e.file.name)}
          <button
            class:active={file === e.file.name}
            class:blank={e.file.size === 0}
            aria-current={file === e.file.name}
            title={e.kind ? t.kindHints[e.kind] : e.file.name}
            onclick={() => (file = e.file.name)}
          >
            <span class="name">{title(e)}</span>
            <span class="size">{formatSize(e.file.size)}</span>
          </button>
        {/each}
      </div>
    {:else}
      <p class="hint">{t.none}</p>
    {/each}
  </aside>

  <section class="viewer">
    {#if current}
      <header>
        <div class="heading">
          <h2>
            {#if serviceName(current.service)}<span class="svc">{serviceName(current.service)}</span>{/if}
            {title(current)}
          </h2>
          <code>{current.file.name}</code>
        </div>
        <div class="tools">
          <input type="search" placeholder={t.filter} bind:value={filter} aria-label={t.filterLabel} />
          <button
            class="btn icon"
            class:primary={follow}
            aria-pressed={follow}
            title={follow ? t.following : t.paused}
            aria-label={follow ? t.following : t.paused}
            onclick={() => (follow = !follow)}
          >
            <svg viewBox="0 0 20 20" aria-hidden="true"><path d="M10 3v10m-4-4 4 4 4-4M4 17h12" /></svg>
          </button>
          <button
            class="btn icon"
            class:primary={wrap}
            aria-pressed={wrap}
            title={t.wrap}
            aria-label={t.wrap}
            onclick={() => (wrap = !wrap)}
          >
            <svg viewBox="0 0 20 20" aria-hidden="true"
              ><path d="M3 5h14M3 10h11a3 3 0 0 1 0 6h-4m2-2-2 2 2 2M3 15h4" /></svg
            >
          </button>
          <span class="sep" aria-hidden="true"></span>
          <button
            class="btn icon"
            class:armed={confirming}
            title={confirming ? t.clearConfirmHint : t.clear}
            aria-label={confirming ? t.clearConfirmHint : t.clear}
            onclick={clearClicked}
            onblur={disarm}
            onkeydown={(e) => e.key === "Escape" && disarm()}
          >
            <svg viewBox="0 0 20 20" aria-hidden="true"><path d="M4 6h12M8 6V4h4v2M6 6l1 11h6l1-11" /></svg>
            {#if confirming}<span>{t.clearConfirm}</span>{/if}
          </button>
          <button
            class="btn icon"
            title={t.editorHint}
            aria-label={t.editorHint}
            onclick={() => rig.run(() => api.openLog(current.file.name))}
          >
            <svg viewBox="0 0 20 20" aria-hidden="true"><path d="M12 3h5v5m0-5-8 8m6 0v5H4V5h5" /></svg>
          </button>
          <button
            class="btn icon"
            title={t.folderHint}
            aria-label={t.folderHint}
            onclick={() => rig.run(() => api.openFolder("logs"))}
          >
            <svg viewBox="0 0 20 20" aria-hidden="true"
              ><path d="M3 6a1 1 0 0 1 1-1h4l2 2h6a1 1 0 0 1 1 1v7a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V6Z" /></svg
            >
          </button>
        </div>
      </header>
    {/if}

    <div class="lines" class:nowrap={!wrap} bind:this={scroller} onscroll={onScroll}>
      {#if !file}
        <p class="empty">{rig.logFiles.length ? t.pick : t.none}</p>
      {:else if shown.length === 0}
        <p class="empty">{filter ? t.noMatch(filter) : t.empty}</p>
      {:else}
        {#each shown as line, i (i)}
          <div class="line {levelOf(line)}">{line}</div>
        {/each}
      {/if}
    </div>
  </section>
</div>

<style>
  .logs {
    display: grid;
    grid-template-columns: 12.5rem minmax(0, 1fr);
    gap: 0.75rem;
    height: 100%;
    min-height: 0;
  }

  aside {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    min-height: 0;
    overflow-y: auto;
  }
  .group {
    display: grid;
    gap: 0.1rem;
  }
  .group p {
    margin: 0 0 0.2rem;
    padding: 0 0.6rem;
    font-size: var(--t-small);
    font-family: var(--display);
    font-size: 0.875rem;
    font-weight: 600;
    color: var(--faint);
  }
  aside button {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 0.5rem;
    width: 100%;
    min-height: 2rem;
    padding: 0.3rem 0.6rem;
    border: 0;
    border-radius: 8px;
    background: none;
    color: var(--muted);
    font-size: var(--t-base);
    text-align: left;
    transition:
      color 0.15s,
      background 0.15s;
  }
  aside button:hover {
    color: var(--text);
    background: var(--hover-tint);
  }
  aside button.active {
    background: var(--face);
    color: var(--text);
    box-shadow:
      inset 0 1px 0 var(--edge-hi),
      inset 3px 0 0 var(--heat-3);
  }
  aside button.blank .name {
    opacity: 0.6;
  }
  .name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .size {
    flex: none;
    font-family: var(--mono);
    font-size: 0.6875rem;
    color: var(--faint);
  }
  .hint {
    margin: 0;
    padding: 0 0.6rem;
    font-size: var(--t-base);
    color: var(--faint);
  }

  .viewer {
    container: viewer / inline-size;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    background: var(--rail);
    border: 1px solid var(--line);
    border-radius: var(--r-unit);
    overflow: hidden;
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    padding: 0.5rem 0.6rem 0.5rem 0.9rem;
    border-bottom: 1px solid var(--line);
    background: var(--panel);
  }
  .heading {
    display: flex;
    align-items: baseline;
    gap: 0.6rem;
    flex: 1 1 auto;
    min-width: 0;
  }
  h2 {
    margin: 0;
    font-family: var(--display);
    font-size: 0.9375rem;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .svc {
    color: var(--muted);
    font-weight: 500;
    margin-right: 0.3rem;
  }
  .heading code {
    font-family: var(--mono);
    font-size: 0.6875rem;
    color: var(--faint);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .tools {
    display: flex;
    align-items: center;
    gap: 0.3rem;
    flex: 0 1 auto;
    min-width: 0;
  }
  .tools input {
    flex: 0 1 11rem;
    width: 11rem;
    min-width: 5rem;
    height: 2rem;
    padding: 0 0.6rem;
    background: var(--rail);
    border: 1px solid var(--line);
    border-radius: 8px;
    font-size: var(--t-base);
  }

  .btn.icon {
    flex: none;
    width: 2rem;
    padding: 0;
    justify-content: center;
  }
  .btn.icon svg {
    width: 1rem;
    height: 1rem;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .btn.icon.armed {
    width: auto;
    padding: 0 0.6rem;
    gap: 0.35rem;
    background: var(--err);
    border-color: var(--err);
    color: #fff;
    font-weight: 600;
  }
  .btn.icon.armed:hover {
    background: var(--err);
    filter: brightness(1.1);
  }
  .sep {
    flex: none;
    width: 1px;
    height: 1.2rem;
    margin: 0 0.2rem;
    background: var(--line);
  }

  /* Narrow window: drop the file name so the bar stays on one line */
  @container viewer (max-width: 34rem) {
    .heading code {
      display: none;
    }
  }

  .lines {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 0.5rem 0;
    font-family: var(--mono);
    font-size: 0.75rem;
    line-height: 1.6;
    user-select: text;
  }
  .line {
    padding: 0 0.9rem;
    white-space: pre-wrap;
    word-break: break-all;
    color: var(--log-text);
  }
  /* Without wrapping: lines as wide as the longest entry, horizontally scrollable */
  .nowrap .line {
    width: max-content;
    min-width: 100%;
    box-sizing: border-box;
    white-space: pre;
    word-break: normal;
  }
  .line:hover {
    background: var(--hover-tint);
  }
  .line.warn {
    color: var(--amber);
  }
  .line.error {
    color: var(--err);
  }
  .empty {
    margin: 0;
    padding: 1rem 0.9rem;
    font-family: var(--ui);
    font-size: var(--t-base);
    color: var(--faint);
  }
</style>
