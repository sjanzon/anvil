<script lang="ts">
  // Apache tab: modules and the most important httpd.conf values.
  // Everything is stored in anvil.json and written to httpd.conf when Apache starts.
  import { api, DEFAULT_MODULES, LOG_LEVELS, type ApacheConfig, type ApacheModule, type ApacheOverview, type LogLevel } from "$lib/api";
  import { i18n } from "$lib/i18n.svelte";
  import { rig } from "$lib/store.svelte";
  import Select from "./Select.svelte";
  import HelpButton from "./HelpButton.svelte";
  import "$lib/config-page.css";

  let { onInstall }: { onInstall: () => void } = $props();

  const t = $derived(i18n.t.apache);

  let data = $state<ApacheOverview | null>(null);
  let filter = $state("");

  const apache = $derived(rig.services.find((s) => s.id === "apache"));
  const apacheBusy = $derived(apache?.status === "starting" || apache?.status === "stopping");
  const config = $derived(data?.config);

  const loadedCount = $derived(data?.modules.filter((m) => m.loaded).length ?? 0);
  const visible = $derived(
    (data?.modules ?? []).filter((m) => m.name.includes(filter.trim().toLowerCase())),
  );
  // "Commonly used" = default selection plus everything that has a description
  const common = $derived(visible.filter((m) => m.default || t.modHints[m.name]));
  const other = $derived(visible.filter((m) => !m.default && !t.modHints[m.name]));

  // httpd.conf values that the reset button restores (modules have their own button)
  const CONF_KEYS = ["logLevel", "timeout", "threadsPerChild", "directoryIndex", "directoryListing", "accessLog"] as const;
  const confIsDefault = $derived(!!data && CONF_KEYS.every((k) => data!.config[k] === data!.defaults[k]));

  function resetConf() {
    save((c) => Object.assign(c, { ...$state.snapshot(data!.defaults), modules: c.modules }));
  }

  async function load() {
    data = await api.apacheOverview();
  }

  // On open and after Apache start, stop or restart, re-check whether httpd.conf is up to date
  $effect(() => {
    void apache?.status;
    void apache?.startedAt;
    rig.run(load);
  });

  /** Modify a copy of the config, save and reload. On error the saved state applies again. */
  async function save(change: (c: ApacheConfig) => void) {
    if (!data) return;
    const next = $state.snapshot(data.config) as ApacheConfig;
    change(next);
    await rig.run(() => api.setApacheConfig(next));
    await rig.run(load);
  }

  /** Required, hard-coded in the template or needed by a loaded module */
  function locked(m: ApacheModule) {
    return m.essential || m.fromTemplate || m.neededBy.length > 0;
  }

  function note(m: ApacheModule): string | null {
    if (m.essential) return t.essential;
    if (m.fromTemplate) return t.fromTemplate;
    if (m.neededBy.length) return t.neededBy(m.neededBy.join(", "));
    if (m.requires.length && !m.loaded) return t.requires(m.requires.join(", "));
    return null;
  }

  function badge(m: ApacheModule): string | null {
    if (m.essential || m.fromTemplate) return t.locked;
    if (m.loaded && !m.enabled) return t.auto;
    if (m.default) return t.isDefault;
    return null;
  }

  function toggleModule(name: string, on: boolean) {
    save((c) => {
      // Without a custom selection the default applies, including modules missing from this Apache version
      const set = new Set(c.modules ?? DEFAULT_MODULES);
      if (on) set.add(name);
      else set.delete(name);
      c.modules = [...set].sort();
    });
  }

  function numberInput(apply: (c: ApacheConfig, n: number) => void, max: number, reset: () => string) {
    return (event: Event) => {
      const input = event.currentTarget as HTMLInputElement;
      const n = Number(input.value);
      if (!Number.isInteger(n) || n < 1 || n > max) {
        rig.notify(t.numberInvalid(max));
        input.value = reset();
        return;
      }
      save((c) => apply(c, n));
    };
  }

  function indexInput(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const value = input.value.trim().split(/\s+/).filter(Boolean).join(" ");
    if (!value || !/^[\w.\-/ ]+$/.test(value)) {
      rig.notify(t.indexInvalid);
      input.value = data?.config.directoryIndex ?? "";
      return;
    }
    save((c) => (c.directoryIndex = value));
  }

  async function changeVersion(version: string) {
    await rig.run(() => api.setVersion("apache", version));
    await rig.load();
    if (apache?.status === "running") await rig.run(() => api.restart("apache"));
    await rig.run(load);
  }
</script>

<div class="config-page">
  <header>
    <div>
      <h1>{t.title}<HelpButton page="apache" title={t.title} /></h1>
    </div>
    {#if data?.version}
      <div class="version">
        <button class="btn small" title={t.openConfHint} onclick={() => rig.run(api.openApacheConf)}>{t.openConf}</button>
        <span>{t.version}</span>
        <Select
          label="Apache {t.version}"
          value={data.version}
          options={data.versions}
          disabled={apacheBusy}
          onchange={changeVersion}
        />
      </div>
    {/if}
  </header>

  {#if data && !data.version}
    <div class="empty">
      <p>{t.noApache}</p>
      <button class="btn primary" onclick={onInstall}>{t.installApache}</button>
    </div>
  {:else if data && config}
    {#if data.pending}
      <div class="pending" role="status">
        <span>{t.pending}</span>
        <button class="btn primary" disabled={apacheBusy} onclick={() => rig.run(() => api.restart("apache"))}>
          {t.restart}
        </button>
      </div>
    {/if}

    {#if data.missingPlaceholders.length}
      <p class="warn notice">{t.customTemplate(data.missingPlaceholders.map((p) => `{{${p}}}`).join(", "))}</p>
    {/if}

    <!-- httpd.conf -->
    <section>
      <div class="label">
        <h2>{t.conf}</h2>
        <p>{t.confHint}</p>
        <button class="btn small" title={t.resetValuesHint} disabled={confIsDefault} onclick={resetConf}>
          {t.resetValues}
        </button>
      </div>

      <div class="body">
        <div class="grid-row wide-caption">
          <span class="caption">{t.logLevel}</span>
          <div class="level">
            <Select
              label={t.logLevel}
              value={config.logLevel}
              options={[...LOG_LEVELS]}
              onchange={(v) => save((c) => (c.logLevel = v as LogLevel))}
            />
            <p class="note">{t.logLevelHints[config.logLevel]}</p>
          </div>
        </div>

        <div class="inputs">
          <label class="wide" title={t.directoryIndexHint}>
            <span>{t.directoryIndex}</span>
            <input type="text" spellcheck="false" value={config.directoryIndex} onchange={indexInput} />
          </label>
          <label title={t.timeoutHint}>
            <span>{t.timeout}</span>
            <input
              type="number"
              min="1"
              max="86400"
              value={config.timeout}
              onchange={numberInput((c, n) => (c.timeout = n), 86400, () => String(config.timeout))}
            />
          </label>
          <label title={t.threadsHint}>
            <span>{t.threads}</span>
            <input
              type="number"
              min="1"
              max="1920"
              value={config.threadsPerChild}
              onchange={numberInput(
                (c, n) => (c.threadsPerChild = n),
                1920,
                () => String(config.threadsPerChild),
              )}
            />
          </label>
        </div>

        <div class="switches">
          <label class="switch" title={t.directoryListingHint}>
            <input
              type="checkbox"
              checked={config.directoryListing}
              onchange={(e) => save((c) => (c.directoryListing = e.currentTarget.checked))}
            />
            <span class="track" aria-hidden="true"></span>
            <span>{t.directoryListing}</span>
          </label>
          <label class="switch" title={t.accessLogHint}>
            <input
              type="checkbox"
              checked={config.accessLog}
              onchange={(e) => save((c) => (c.accessLog = e.currentTarget.checked))}
            />
            <span class="track" aria-hidden="true"></span>
            <span>{t.accessLog}</span>
          </label>
        </div>
      </div>
    </section>

    <!-- Modules -->
    <section>
      <div class="label">
        <h2>{t.modules}</h2>
        <p>{t.modulesHint(loadedCount, data.modules.length)}</p>
        <button
          class="btn small"
          title={t.resetHint}
          disabled={config.modules === null}
          onclick={() => save((c) => (c.modules = null))}
        >
          {t.reset}
        </button>
      </div>

      <div class="body">
        <input class="filter" type="search" placeholder={t.filter} aria-label={t.filter} bind:value={filter} />

        {#each [{ title: t.common, list: common }, { title: t.other, list: other }] as group (group.title)}
          {#if group.list.length}
            <h3>{group.title}</h3>
            <div class="extensions">
              {#each group.list as mod (mod.name)}
                {@const info = note(mod)}
                {@const tag = badge(mod)}
                <label class="check" class:locked={locked(mod)} title={info ?? undefined}>
                  <input
                    type="checkbox"
                    checked={mod.loaded}
                    disabled={locked(mod)}
                    onchange={(e) => toggleModule(mod.name, e.currentTarget.checked)}
                  />
                  <span>
                    <code>{mod.name}</code>
                    {#if t.modHints[mod.name]}<small>{t.modHints[mod.name]}</small>{/if}
                    {#if info && !mod.essential}<small class="dep">{info}</small>{/if}
                  </span>
                  {#if tag}<em>{tag}</em>{/if}
                </label>
              {/each}
            </div>
          {/if}
        {/each}
        {#if visible.length === 0}
          <p class="note">{t.noMatch(filter)}</p>
        {/if}
      </div>
    </section>

    {#if !data.pending && apache?.status !== "running"}
      <p class="note footer">{t.pendingStopped}</p>
    {/if}
  {/if}
</div>

<style>
  .level {
    display: grid;
    justify-items: start;
  }
  .warn.notice {
    margin: 0;
    padding: 0.55rem 1rem;
    border: 1px solid color-mix(in srgb, var(--heat-3) 30%, var(--line));
    border-radius: 11px;
    background:
      linear-gradient(90deg, color-mix(in srgb, var(--heat-3) 10%, transparent), transparent 60%),
      var(--face);
    box-shadow: inset 3px 0 0 var(--heat-3);
    line-height: 1.45;
  }
  .grid-row.wide-caption {
    grid-template-columns: 6rem 1fr;
  }
  .check.locked {
    cursor: default;
  }
  .check.locked input {
    opacity: 0.6;
  }
  .check small.dep {
    color: var(--faint);
  }
</style>
