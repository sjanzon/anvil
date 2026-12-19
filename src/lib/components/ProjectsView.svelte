<script lang="ts">
  // Every folder in www/ is a site at name.localhost (VirtualDocumentRoot in httpd.conf).
  import { onMount } from "svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { api, type Project } from "$lib/api";
  import { i18n } from "$lib/i18n.svelte";
  import { rig } from "$lib/store.svelte";
  import { files } from "$lib/files.svelte";
  import HelpButton from "./HelpButton.svelte";
  import ProjectFiles from "./ProjectFiles.svelte";

  let { onInstall }: { onInstall: () => void } = $props();

  const t = $derived(i18n.t.projects);

  let projects = $state<Project[]>([]);
  let loaded = $state(false);
  let name = $state("");
  let nameError = $state<string | null>(null);
  /** Host names in the current HTTPS certificate */
  let certNames = $state<string[]>([]);

  const apache = $derived(rig.services.find((s) => s.id === "apache"));
  const running = $derived(apache?.status === "running");
  const port = $derived(apache?.port ?? 80);
  const httpsPort = $derived(apache?.httpsPort ?? null);

  /** A project created after the last Apache start has no certificate yet */
  const httpsPending = $derived(
    running &&
      httpsPort !== null &&
      certNames.length > 0 &&
      projects.some((p) => p.valid && !certNames.includes(`${p.name.toLowerCase()}.localhost`)),
  );

  function siteUrl(project: Project, https = false): string {
    if (!project.valid) return `http://localhost${port === 80 ? "" : `:${port}`}/${project.name}/`;
    const host = `${project.name.toLowerCase()}.localhost`;
    if (https) return `https://${host}${httpsPort === 443 ? "" : `:${httpsPort}`}/`;
    return `http://${host}${port === 80 ? "" : `:${port}`}/`;
  }

  async function load() {
    projects = await api.listProjects();
    loaded = true;
    if (rig.https) certNames = (await api.tlsStatus()).names;
  }

  onMount(() => {
    rig.run(load);
    // Folders are often created in Explorer: refresh when coming back to the window
    const refresh = () => rig.run(load);
    window.addEventListener("focus", refresh);
    return () => window.removeEventListener("focus", refresh);
  });

  // Reload the certificate names after Apache (re)started
  $effect(() => {
    if (running) rig.run(load);
  });

  const VALID = /^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$/i;

  function validate(value: string): string | null {
    const v = value.trim();
    if (!v) return null;
    return VALID.test(v) ? null : t.invalidName;
  }

  async function create(event: SubmitEvent) {
    event.preventDefault();
    const value = name.trim();
    nameError = validate(value);
    if (!value || nameError) return;
    try {
      await api.createProject(value);
      name = "";
      rig.notify(t.created(value), "success");
      await load();
    } catch (error) {
      nameError = String(error);
    }
  }

  const relative = $derived(new Intl.RelativeTimeFormat(i18n.lang, { numeric: "auto" }));

  function ago(seconds: number | null): string {
    if (!seconds) return "";
    const diff = seconds - rig.now / 1000;
    const abs = Math.abs(diff);
    if (abs < 60) return relative.format(Math.round(diff), "second");
    if (abs < 3600) return relative.format(Math.round(diff / 60), "minute");
    if (abs < 86400) return relative.format(Math.round(diff / 3600), "hour");
    if (abs < 86400 * 30) return relative.format(Math.round(diff / 86400), "day");
    return new Date(seconds * 1000).toLocaleDateString(i18n.lang);
  }
</script>

{#if files.project}
  {@const current = projects.find((p) => p.name === files.project)}
  <ProjectFiles url={current ? siteUrl(current) : null} {running} />
{:else}
<header>
  <div>
    <h1>{t.title}<HelpButton page="projects" title={t.title} /></h1>
  </div>
  <div class="head-actions">
    <button class="btn" title={i18n.t.folders.terminalHint} onclick={() => rig.run(() => api.openTerminal())}>
      {t.terminal}
    </button>
    <button class="btn" onclick={() => rig.run(() => api.openFolder("www"))}>www</button>
  </div>
</header>

{#if apache?.installed && !running}
  <aside class="notice">
    <span>{t.apacheStopped}</span>
    <button class="btn primary" disabled={apache.status === "starting"} onclick={() => rig.run(() => api.start("apache"))}>
      {t.startApache}
    </button>
  </aside>
{:else if httpsPending}
  <aside class="notice">
    <span>{t.httpsPending}</span>
    <button class="btn" onclick={() => rig.run(() => api.restart("apache"))}>{t.restartApache}</button>
  </aside>
{/if}

<form class="create" onsubmit={create}>
  <label for="project-name">{t.newLabel}</label>
  <div class="row">
    <div class="input" class:invalid={nameError}>
      <input
        id="project-name"
        bind:value={name}
        placeholder={t.namePlaceholder}
        autocomplete="off"
        spellcheck="false"
        aria-invalid={nameError ? "true" : undefined}
        aria-describedby="project-name-hint"
        oninput={() => (nameError = validate(name))}
      />
      <span class="suffix">.localhost</span>
    </div>
    <button class="btn primary" type="submit" disabled={!name.trim() || !!nameError}>{t.create}</button>
    <span class="composer">
      {#if rig.composer}
        {t.composer(rig.composer)}
      {:else}
        {t.noComposer}
        <button type="button" class="link" onclick={onInstall}>{t.installComposer}</button>
      {/if}
      {#if rig.node}· {t.node(rig.node)}{/if}
    </span>
  </div>
  <p id="project-name-hint" class="hint" class:error={nameError}>{nameError ?? t.nameHint}</p>
</form>

{#if loaded && projects.length === 0}
  <p class="empty">{t.empty}</p>
{:else}
  <ul class="list">
    {#each projects as project (project.name)}
      <li>
        <div class="info">
          <strong>{project.name}</strong>
          <span class="meta">
            {#if project.valid}
              <button class="url" title={t.openHint} disabled={!running} onclick={() => openUrl(siteUrl(project))}>
                {siteUrl(project).replace(/\/$/, "")}
              </button>
              {#if httpsPort !== null}
                <button
                  class="url"
                  title={t.openHint}
                  disabled={!running}
                  onclick={() => openUrl(siteUrl(project, true))}>https</button
                >
              {/if}
            {:else}
              <span class="warn">{t.notHost(project.name)}</span>
            {/if}
            {#if !project.hasIndex}<span class="faint">· {t.noIndex}</span>{/if}
            {#if project.modified}<span class="faint">· {ago(project.modified)}</span>{/if}
          </span>
        </div>
        <div class="actions">
          <button class="btn" title={t.filesHint} onclick={() => rig.run(() => files.open(project.name))}>
            {t.files}
          </button>
          <button class="btn" title={t.folderHint} onclick={() => rig.run(() => api.openProject(project.name))}>
            {t.folder}
          </button>
          <button class="btn" title={t.terminalHint} onclick={() => rig.run(() => api.openTerminal(project.name))}>
            {t.terminal}
          </button>
          <button class="btn primary" disabled={!running} onclick={() => openUrl(siteUrl(project))}>{t.open}</button>
        </div>
      </li>
    {/each}
  </ul>
{/if}
{/if}

<style>
  header {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 1rem;
  }
  h1 {
    margin: 0;
    font-family: var(--display);
    font-size: var(--t-title);
    font-weight: 700;
    line-height: 1.1;
  }
  .head-actions {
    display: flex;
    gap: 0.4rem;
  }

  .notice {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    padding: 0.55rem 0.6rem 0.55rem 1rem;
    border: 1px solid color-mix(in srgb, var(--heat-3) 30%, var(--line));
    border-radius: 11px;
    background:
      linear-gradient(90deg, color-mix(in srgb, var(--heat-3) 10%, transparent), transparent 60%),
      var(--face-see-through, var(--face));
    box-shadow: inset 3px 0 0 var(--heat-3);
    font-size: var(--t-base);
  }

  .create {
    display: grid;
    gap: 0.35rem;
  }
  .create label {
    font-size: var(--t-small);
    color: var(--faint);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
  }
  .input {
    display: flex;
    align-items: center;
    height: 2.25rem;
    background: var(--rail);
    border: 1px solid var(--line);
    border-radius: var(--r-ctl);
    transition:
      border-color 0.15s,
      box-shadow 0.2s;
  }
  .input:focus-within {
    border-color: var(--heat-3);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--heat-3) 22%, transparent);
  }
  .input.invalid {
    border-color: var(--err);
  }
  .input input {
    width: 14rem;
    height: 100%;
    padding: 0 0 0 0.6rem;
    border: 0;
    background: none;
    color: var(--text);
    font-family: var(--display);
    font-size: 0.9375rem;
    outline: none;
  }
  .suffix {
    padding: 0 0.7rem 0 0.1rem;
    font-family: var(--display);
    font-size: 0.9375rem;
    color: var(--faint);
  }
  .composer {
    margin-left: auto;
    font-size: var(--t-small);
    color: var(--muted);
  }
  .hint {
    margin: 0;
    font-size: var(--t-small);
    color: var(--faint);
  }
  .hint.error {
    color: var(--err);
  }
  .link {
    padding: 0;
    border: 0;
    background: none;
    color: var(--amber);
    font-size: inherit;
  }

  .empty {
    margin: 0;
    padding: 1rem 1.1rem;
    border: 1px dashed var(--line-hi);
    border-radius: var(--r-unit);
    color: var(--muted);
    font-size: var(--t-base);
  }

  .list {
    display: grid;
    gap: 0.5rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  /* Each project is a bar of steel; it warms up under the pointer */
  .list li {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    padding: 0.8rem 0.8rem 0.8rem 1.25rem;
    overflow: hidden;
    background: var(--face-see-through, var(--face));
    border: 1px solid var(--line);
    border-radius: var(--r-unit);
    box-shadow: inset 0 1px 0 var(--edge-hi);
    transition: border-color 0.3s;
  }
  .list li::before {
    content: "";
    position: absolute;
    inset: 0;
    background: radial-gradient(70% 180% at 0% 50%, rgb(255 140 40 / 0.12), transparent 65%);
    opacity: 0;
    transition: opacity 0.5s;
    pointer-events: none;
  }
  .list li::after {
    content: "";
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    width: 3px;
    background: var(--glow);
    transform: scaleY(0);
    transition: transform 0.35s var(--ease-out);
  }
  .list li:hover,
  .list li:focus-within {
    border-color: var(--line-hi);
  }
  .list li:hover::before,
  .list li:focus-within::before {
    opacity: 1;
  }
  .list li:hover::after,
  .list li:focus-within::after {
    transform: scaleY(1);
  }
  .info {
    display: grid;
    gap: 0.15rem;
    min-width: 0;
  }
  .info strong {
    font-family: var(--display);
    font-size: 1.125rem;
    font-weight: 600;
  }
  .meta {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.4rem;
    font-size: var(--t-base);
    color: var(--muted);
  }
  .url {
    padding: 0;
    border: 0;
    background: none;
    color: var(--muted);
    font-family: var(--mono);
    font-size: var(--t-small);
  }
  .url:hover:not(:disabled) {
    color: var(--amber);
    text-decoration: underline;
  }
  .url:disabled {
    cursor: default;
  }
  .faint {
    color: var(--faint);
    font-size: var(--t-small);
  }
  .warn {
    color: var(--amber);
    font-size: var(--t-small);
  }
  .actions {
    position: relative;
    z-index: 1;
    display: flex;
    flex-shrink: 0;
    gap: 0.4rem;
  }
</style>
