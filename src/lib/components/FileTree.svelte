<script lang="ts">
  // Folder tree of the open project. Folders load when they are opened.
  import { tick } from "svelte";
  import type { FileEntry } from "$lib/api";
  import { files, join } from "$lib/files.svelte";
  import { i18n } from "$lib/i18n.svelte";

  const t = $derived(i18n.t.files);

  type Editing = { kind: "new"; dir: string; folder: boolean } | { kind: "rename"; path: string; name: string };
  let editing = $state<Editing | null>(null);
  let value = $state("");
  let input = $state<HTMLInputElement | null>(null);
  /** Path of the entry whose delete button was clicked once */
  let confirming = $state<string | null>(null);
  let confirmTimer: ReturnType<typeof setTimeout> | undefined;

  export async function startNew(folder: boolean) {
    const dir = files.targetDir;
    if (dir && !files.expanded[dir]) await files.toggle(dir);
    editing = { kind: "new", dir, folder };
    value = "";
    await tick();
    input?.focus();
  }

  async function startRename(path: string) {
    const name = path.slice(path.lastIndexOf("/") + 1);
    editing = { kind: "rename", path, name };
    value = name;
    await tick();
    input?.focus();
    // Select the name without the extension, like Explorer
    const dot = name.lastIndexOf(".");
    input?.setSelectionRange(0, dot > 0 ? dot : name.length);
  }

  async function commit() {
    const e = editing;
    if (!e) return;
    const name = value.trim();
    editing = null;
    if (!name) return;
    if (e.kind === "new") await files.create(e.dir, name, e.folder);
    else if (name !== e.name) await files.rename(e.path, name);
  }

  function onInputKey(event: KeyboardEvent) {
    if (event.key === "Enter") {
      event.preventDefault();
      commit();
    } else if (event.key === "Escape") {
      event.preventDefault();
      editing = null;
    }
  }

  function askDelete(path: string) {
    if (confirming === path) {
      confirming = null;
      clearTimeout(confirmTimer);
      files.remove(path);
      return;
    }
    confirming = path;
    clearTimeout(confirmTimer);
    confirmTimer = setTimeout(() => (confirming = null), 3000);
  }

  function activate(path: string, entry: FileEntry) {
    files.selected = path;
    if (entry.dir) files.toggle(path);
    else files.openFile(path);
  }

  function onTreeKey(event: KeyboardEvent) {
    if (editing || !files.selected) return;
    if (event.key === "F2") {
      event.preventDefault();
      startRename(files.selected);
    } else if (event.key === "Delete") {
      event.preventDefault();
      askDelete(files.selected);
    }
  }

  function size(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`;
    return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
  }
</script>

{#snippet nameInput(depth: number, folder: boolean)}
  <div class="row editing" style:--depth={depth}>
    <span class="icon" class:dir={folder} aria-hidden="true"></span>
    <input
      bind:this={input}
      bind:value
      spellcheck="false"
      autocomplete="off"
      aria-label={folder ? t.newFolder : t.newFile}
      placeholder={folder ? t.folderPlaceholder : t.filePlaceholder}
      onkeydown={onInputKey}
      onblur={commit}
    />
  </div>
{/snippet}

{#snippet folder(dir: string, depth: number)}
  {#if editing?.kind === "new" && editing.dir === dir}
    {@render nameInput(depth, editing.folder)}
  {/if}
  {#each files.children[dir] ?? [] as entry (entry.name)}
    {@const path = join(dir, entry.name)}
    {#if editing?.kind === "rename" && editing.path === path}
      {@render nameInput(depth, entry.dir)}
    {:else}
      <div
        class="row"
        class:selected={files.selected === path}
        class:active={files.active === path}
        class:heavy={entry.heavy}
        style:--depth={depth}
      >
        <button
          class="entry"
          title={entry.dir ? path : `${path} · ${size(entry.size)}`}
          aria-expanded={entry.dir ? !!files.expanded[path] : undefined}
          onclick={() => activate(path, entry)}
          ondblclick={() => !entry.dir && files.openFile(path)}
        >
          {#if entry.dir}
            <span class="chevron" class:open={files.expanded[path]} aria-hidden="true"></span>
          {/if}
          <span class="icon" class:dir={entry.dir} aria-hidden="true"></span>
          <span class="name">{entry.name}</span>
          {#if files.tabs.find((tab) => tab.path === path)?.dirty}<span class="dot" title={t.unsaved}></span>{/if}
        </button>
        <span class="tools">
          <button class="tool" title="{t.rename} (F2)" aria-label={t.rename} onclick={() => startRename(path)}>
            <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3 11.5 10.5 4l1.5 1.5L4.5 13H3z M11.5 3l1.5 1.5" /></svg>
          </button>
          <button
            class="tool"
            class:confirm={confirming === path}
            title={confirming === path ? t.deleteConfirmHint : `${t.delete} (${t.deleteKey})`}
            aria-label={t.delete}
            onclick={() => askDelete(path)}
          >
            {#if confirming === path}
              <span class="confirm-text">{t.deleteConfirm}</span>
            {:else}
              <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 4.5h9 M6.5 4.5V3h3v1.5 M4.5 4.5l.6 8.5h5.8l.6-8.5" /></svg>
            {/if}
          </button>
        </span>
      </div>
      {#if entry.dir && files.expanded[path]}
        {@render folder(path, depth + 1)}
      {/if}
    {/if}
  {/each}
{/snippet}

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="tree" role="tree" tabindex="-1" aria-label={t.tree} onkeydown={onTreeKey}>
  {@render folder("", 0)}
  {#if files.children[""]?.length === 0 && !editing}
    <p class="empty">{t.emptyFolder}</p>
  {/if}
</div>

<style>
  .tree {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 0.35rem 0.3rem 1rem;
    outline: none;
  }
  .row {
    position: relative;
    display: flex;
    align-items: center;
    border-radius: 7px;
  }
  .row:hover {
    background: var(--hover-tint);
  }
  .row.selected {
    background: var(--face);
    box-shadow: inset 0 1px 0 var(--edge-hi);
  }
  .row.active::before {
    content: "";
    position: absolute;
    left: 0;
    top: 0.3rem;
    bottom: 0.3rem;
    width: 2px;
    border-radius: 2px;
    background: var(--glow);
  }
  .entry {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 0.35rem;
    min-width: 0;
    height: 1.75rem;
    padding: 0 0.4rem 0 calc(0.45rem + var(--depth) * 0.85rem);
    border: 0;
    background: none;
    color: var(--muted);
    font-size: var(--t-base);
    text-align: left;
  }
  .row:hover .entry,
  .row.selected .entry {
    color: var(--text);
  }
  .row.heavy .entry {
    opacity: 0.55;
  }
  .entry:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: -2px;
    border-radius: 7px;
  }
  .name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .dot {
    flex: none;
    width: 0.4rem;
    height: 0.4rem;
    border-radius: 50%;
    background: var(--heat-3);
    box-shadow: 0 0 6px var(--heat-3);
  }

  /* Files without a chevron line up with folder names */
  .chevron {
    flex: none;
    width: 0.7rem;
    height: 0.7rem;
    margin-left: -0.15rem;
    background: currentColor;
    clip-path: polygon(30% 15%, 75% 50%, 30% 85%);
    opacity: 0.7;
    transition: transform 0.15s var(--ease-out);
  }
  .chevron.open {
    transform: rotate(90deg);
  }
  .entry:not(:has(.chevron)) .icon {
    margin-left: 0.55rem;
  }
  .icon {
    flex: none;
    width: 0.8rem;
    height: 0.95rem;
    border: 1.5px solid currentColor;
    border-radius: 2px 5px 2px 2px;
    opacity: 0.6;
  }
  .icon.dir {
    width: 0.95rem;
    height: 0.75rem;
    border-radius: 2px;
    border-color: var(--temper-straw);
    background: color-mix(in srgb, var(--temper-straw) 18%, transparent);
    opacity: 0.9;
  }
  .row.active .icon:not(.dir) {
    border-color: var(--heat-3);
    opacity: 1;
  }

  .tools {
    display: none;
    flex: none;
    gap: 0.1rem;
    padding-right: 0.2rem;
  }
  .row:hover .tools,
  .row:focus-within .tools,
  .tool.confirm {
    display: flex;
  }
  .row:has(.tool.confirm) .tools {
    display: flex;
  }
  .tool {
    display: grid;
    place-items: center;
    min-width: 1.5rem;
    height: 1.5rem;
    padding: 0 0.2rem;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--faint);
  }
  .tool:hover {
    color: var(--text);
    background: var(--hover-tint);
  }
  .tool svg {
    width: 0.85rem;
    height: 0.85rem;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .tool.confirm {
    color: var(--err);
    background: color-mix(in srgb, var(--err) 12%, transparent);
  }
  .confirm-text {
    font-size: var(--t-small);
    font-weight: 600;
    padding: 0 0.2rem;
  }

  .editing {
    gap: 0.35rem;
    height: 1.9rem;
    padding-left: calc(0.45rem + var(--depth) * 0.85rem + 0.55rem);
  }
  .editing input {
    flex: 1;
    min-width: 0;
    height: 1.5rem;
    margin-right: 0.2rem;
    padding: 0 0.4rem;
    border: 1px solid var(--heat-3);
    border-radius: 6px;
    background: var(--rail);
    color: var(--text);
    font-family: var(--mono);
    font-size: var(--t-small);
    outline: none;
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--heat-3) 20%, transparent);
  }

  .empty {
    margin: 0.5rem 0.6rem;
    color: var(--faint);
    font-size: var(--t-base);
  }
</style>
