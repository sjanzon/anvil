<script lang="ts">
  // PHP tab: extensions, important php.ini values and Xdebug.
  // Everything is stored in anvil.json and written to php.ini when Apache starts.
  import { api, DEFAULT_EXTENSIONS, XDEBUG_MODES, type PhpConfig, type PhpOverview, type XdebugMode } from "$lib/api";
  import { i18n } from "$lib/i18n.svelte";
  import { rig } from "$lib/store.svelte";
  import { packages } from "$lib/packages.svelte";
  import Select from "./Select.svelte";
  import HelpButton from "./HelpButton.svelte";
  import InfoTip from "./InfoTip.svelte";
  import "$lib/config-page.css";

  let { onShowLog, onInstall }: { onShowLog: (file: string) => void; onInstall: () => void } = $props();

  const t = $derived(i18n.t.php);
  /** Explanation of both start options for the info mark */
  const startTip = $derived(`${t.startTrigger}: ${t.startTriggerHint}\n\n${t.startYes}: ${t.startYesHint}`);

  let data = $state<PhpOverview | null>(null);
  let filter = $state("");
  let installing = $state(false);

  const apache = $derived(rig.services.find((s) => s.id === "apache"));
  const apacheBusy = $derived(apache?.status === "starting" || apache?.status === "stopping");
  const config = $derived(data?.config);

  const enabledCount = $derived(data?.extensions.filter((e) => e.enabled).length ?? 0);
  const visible = $derived(
    (data?.extensions ?? []).filter((e) => e.name.includes(filter.trim().toLowerCase())),
  );
  // "Commonly used" = default selection plus everything that has a description
  const common = $derived(visible.filter((e) => e.default || t.extHints[e.name]));
  const other = $derived(visible.filter((e) => !e.default && !t.extHints[e.name]));

  // Must match debug_unlimited() in src-tauri/src/php.rs
  const debugUnlimited = $derived(
    !!data?.xdebug && !!config?.xdebug.enabled && config.xdebug.modes.includes("debug"),
  );

  // php.ini values and Xdebug values (without the on/off switch) that the reset buttons restore
  const INI_KEYS = ["memoryLimit", "uploadMaxFilesize", "postMaxSize", "maxExecutionTime", "timezone", "displayErrors", "opcache"] as const;
  const XDEBUG_KEYS = ["modes", "startWithRequest", "clientHost", "clientPort", "idekey"] as const;
  const iniIsDefault = $derived(
    !!data && INI_KEYS.every((k) => data!.config[k] === data!.defaults[k]),
  );
  const xdebugIsDefault = $derived(
    !!data &&
      XDEBUG_KEYS.every((k) => JSON.stringify(data!.config.xdebug[k]) === JSON.stringify(data!.defaults.xdebug[k])),
  );

  function resetIni() {
    save((c) => Object.assign(c, { ...$state.snapshot(data!.defaults), extensions: c.extensions, xdebug: c.xdebug }));
  }

  function resetXdebug() {
    save((c) => {
      const d = $state.snapshot(data!.defaults.xdebug);
      c.xdebug = { ...d, enabled: c.xdebug.enabled };
    });
  }

  const postTooSmall = $derived(
    config ? bytes(config.postMaxSize) < bytes(config.uploadMaxFilesize) : false,
  );

  async function load() {
    data = await api.phpOverview();
  }

  // On open and after Apache start, stop or restart, re-check whether php.ini is up to date
  $effect(() => {
    void apache?.status;
    void apache?.startedAt;
    rig.run(load);
  });

  /** Modify a copy of the config, save and reload. On error the saved state applies again. */
  async function save(change: (c: PhpConfig) => void) {
    if (!data) return;
    const next = $state.snapshot(data.config) as PhpConfig;
    change(next);
    await rig.run(() => api.setPhpConfig(next));
    await rig.run(load);
  }

  function toggleExtension(name: string, on: boolean) {
    save((c) => {
      // Without a custom selection the default applies, including extensions missing from this PHP version
      const set = new Set(c.extensions ?? DEFAULT_EXTENSIONS);
      if (on) set.add(name);
      else set.delete(name);
      c.extensions = [...set].sort();
    });
  }

  function toggleMode(mode: XdebugMode, on: boolean) {
    save((c) => {
      const set = new Set(c.xdebug.modes);
      if (on) set.add(mode);
      else set.delete(mode);
      c.xdebug.modes = XDEBUG_MODES.filter((m) => set.has(m));
    });
  }

  function bytes(size: string): number {
    if (size === "-1") return Infinity;
    const m = /^(\d+)([KMG]?)$/i.exec(size);
    if (!m) return NaN;
    const factor = { "": 1, K: 1024, M: 1024 ** 2, G: 1024 ** 3 }[m[2].toUpperCase() as "" | "K" | "M" | "G"];
    return Number(m[1]) * factor;
  }

  function sizeInput(key: "memoryLimit" | "uploadMaxFilesize" | "postMaxSize") {
    return (event: Event) => {
      const input = event.currentTarget as HTMLInputElement;
      const value = input.value.trim().toUpperCase();
      if (!/^(-1|\d+[KMG]?)$/.test(value)) {
        rig.notify(t.sizeInvalid(input.value));
        input.value = data?.config[key] ?? "";
        return;
      }
      save((c) => (c[key] = value));
    };
  }

  function numberInput(apply: (c: PhpConfig, n: number) => void, max: number, reset: () => string) {
    return (event: Event) => {
      const input = event.currentTarget as HTMLInputElement;
      const n = Number(input.value);
      if (!Number.isInteger(n) || n < 0 || n > max) {
        rig.notify(max === 65535 ? i18n.t.unit.portRange : t.numberInvalid);
        input.value = reset();
        return;
      }
      save((c) => apply(c, n));
    };
  }

  function textInput(apply: (c: PhpConfig, v: string) => void) {
    return (event: Event) => {
      const value = (event.currentTarget as HTMLInputElement).value.trim();
      save((c) => apply(c, value));
    };
  }

  async function installXdebug() {
    installing = true;
    try {
      const version = await api.installXdebug();
      rig.notify(t.xdebugInstalled(version), "success");
    } catch (error) {
      rig.notify(String(error));
    } finally {
      installing = false;
      await rig.run(load);
    }
  }

  async function changeVersion(version: string) {
    await rig.run(() => api.setVersion("php", version));
    await rig.load();
    if (apache?.status === "running") await rig.run(() => api.restart("apache"));
    await rig.run(load);
  }
</script>

<div class="config-page">
  <header>
    <div>
      <h1>{t.title}<HelpButton page="php" title={t.title} /></h1>
    </div>
    {#if data?.version}
      <div class="version">
        <button class="btn small" title={t.openIniHint} onclick={() => rig.run(api.openPhpIni)}>{t.openIni}</button>
        <span>{t.version}</span>
        <Select
          label="PHP {t.version}"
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
      <p>{t.noPhp}</p>
      <button class="btn primary" onclick={onInstall}>{t.installPhp}</button>
    </div>
  {:else if data && config}
    {#if data.pending}
      <div class="pending" role="status">
        <span>{t.pending}</span>
        <button class="btn primary" disabled={apacheBusy} onclick={() => rig.run(() => api.restart("apache"))}>
          {t.restartApache}
        </button>
      </div>
    {/if}

    <!-- Xdebug -->
    <section>
      <div class="label">
        <h2>{t.xdebug}</h2>
        <p>{t.xdebugHint}</p>
        {#if data.xdebug}
          <button class="btn small" title={t.resetValuesHint} disabled={xdebugIsDefault} onclick={resetXdebug}>
            {t.resetValues}
          </button>
        {/if}
      </div>

      <div class="body">
        {#if !data.xdebug}
          <div class="row">
            <div>
              <p class="plain">{t.xdebugMissing}</p>
              <p class="note">{t.xdebugSource}</p>
            </div>
            <button
              class="btn primary"
              disabled={installing || packages.offline}
              title={packages.offline ? i18n.t.packages.offlineBlocked : undefined}
              onclick={installXdebug}
            >
              {installing ? t.xdebugInstalling : t.xdebugInstall}
            </button>
          </div>
        {:else}
          <div class="row">
            <label class="switch">
              <input
                type="checkbox"
                checked={config.xdebug.enabled}
                onchange={(e) => save((c) => (c.xdebug.enabled = e.currentTarget.checked))}
              />
              <span class="track" aria-hidden="true"></span>
              <strong>Xdebug {data.xdebug.version ?? ""}</strong>
            </label>
            <div class="tools">
              <button class="btn" onclick={() => onShowLog("xdebug.log")}>{t.xdebugLog}</button>
              <button
                class="btn"
                disabled={installing || packages.offline}
                onclick={installXdebug}
                title={packages.offline ? i18n.t.packages.offlineBlocked : t.xdebugFile(data.xdebug.file)}
              >
                {installing ? t.xdebugInstalling : t.xdebugUpdate}
              </button>
            </div>
          </div>

          <fieldset disabled={!config.xdebug.enabled}>
            <div class="grid-row">
              <span class="caption">{t.modes}</span>
              <div class="modes">
                {#each XDEBUG_MODES as mode (mode)}
                  <label class="check" title={t.modeHints[mode]}>
                    <input
                      type="checkbox"
                      checked={config.xdebug.modes.includes(mode)}
                      onchange={(e) => toggleMode(mode, e.currentTarget.checked)}
                    />
                    <span>
                      <code>{mode}</code>
                      <small>{t.modeHints[mode]}</small>
                    </span>
                  </label>
                {/each}
              </div>
            </div>

            <div class="grid-row">
              <span class="caption"
                >{t.startWith}<InfoTip text={startTip} /></span
              >
              <div>
                <div class="segmented" role="radiogroup" aria-label={t.startWith}>
                  {#each [{ id: "trigger", name: t.startTrigger }, { id: "yes", name: t.startYes }] as const as option (option.id)}
                    <button
                      role="radio"
                      aria-checked={config.xdebug.startWithRequest === option.id}
                      class:active={config.xdebug.startWithRequest === option.id}
                      onclick={() => save((c) => (c.xdebug.startWithRequest = option.id))}>{option.name}</button
                    >
                  {/each}
                </div>
              </div>
            </div>

            <div class="inputs">
              <label>
                <span>{t.clientHost}</span>
                <input
                  type="text"
                  spellcheck="false"
                  value={config.xdebug.clientHost}
                  onchange={textInput((c, v) => (c.xdebug.clientHost = v))}
                />
              </label>
              <label>
                <span>{t.clientPort}</span>
                <input
                  type="number"
                  min="1"
                  max="65535"
                  value={config.xdebug.clientPort}
                  onchange={numberInput(
                    (c, n) => (c.xdebug.clientPort = n),
                    65535,
                    () => String(config.xdebug.clientPort),
                  )}
                />
              </label>
              <label>
                <span>{t.idekey}</span>
                <input
                  type="text"
                  spellcheck="false"
                  placeholder={t.idekeyPlaceholder}
                  value={config.xdebug.idekey}
                  onchange={textInput((c, v) => (c.xdebug.idekey = v))}
                />
              </label>
            </div>
          </fieldset>
        {/if}
      </div>
    </section>

    <!-- php.ini -->
    <section>
      <div class="label">
        <h2>{t.ini}</h2>
        <p>{t.iniHint}</p>
        <button class="btn small" title={t.resetValuesHint} disabled={iniIsDefault} onclick={resetIni}>
          {t.resetValues}
        </button>
      </div>

      <div class="body">
        <div class="inputs">
          <label title={t.sizeHint}>
            <span>{t.memoryLimit}</span>
            <input type="text" spellcheck="false" value={config.memoryLimit} onchange={sizeInput("memoryLimit")} />
          </label>
          <label title={t.sizeHint}>
            <span>{t.uploadMax}</span>
            <input
              type="text"
              spellcheck="false"
              value={config.uploadMaxFilesize}
              onchange={sizeInput("uploadMaxFilesize")}
            />
          </label>
          <label title={t.sizeHint}>
            <span>{t.postMax}</span>
            <input type="text" spellcheck="false" value={config.postMaxSize} onchange={sizeInput("postMaxSize")} />
          </label>
          <label>
            <span>{t.maxExecutionTime}{#if debugUnlimited}<InfoTip text={t.debugUnlimited} />{/if}</span>
            <input
              type="number"
              min="0"
              value={config.maxExecutionTime}
              onchange={numberInput(
                (c, n) => (c.maxExecutionTime = n),
                86400,
                () => String(config.maxExecutionTime),
              )}
            />
          </label>
          <label class="wide">
            <span>{t.timezone}</span>
            <input
              type="text"
              spellcheck="false"
              value={config.timezone}
              onchange={textInput((c, v) => (c.timezone = v))}
            />
          </label>
        </div>
        {#if postTooSmall}
          <p class="warn">{t.postSmaller}</p>
        {/if}

        <div class="switches">
          <label class="switch">
            <input
              type="checkbox"
              checked={config.displayErrors}
              onchange={(e) => save((c) => (c.displayErrors = e.currentTarget.checked))}
            />
            <span class="track" aria-hidden="true"></span>
            <span>{t.displayErrors}</span>
          </label>
          <label class="switch" title={t.opcacheHint}>
            <input
              type="checkbox"
              checked={config.opcache}
              onchange={(e) => save((c) => (c.opcache = e.currentTarget.checked))}
            />
            <span class="track" aria-hidden="true"></span>
            <span>{t.opcache}</span>
          </label>
        </div>
      </div>
    </section>

    <!-- Extensions -->
    <section>
      <div class="label">
        <h2>{t.extensions}</h2>
        <p>{t.extensionsHint(enabledCount, data.extensions.length)}</p>
        <button class="btn small" title={t.resetHint} disabled={config.extensions === null} onclick={() => save((c) => (c.extensions = null))}>
          {t.reset}
        </button>
      </div>

      <div class="body">
        <input class="filter" type="search" placeholder={t.filter} aria-label={t.filter} bind:value={filter} />

        {#each [{ title: t.common, list: common }, { title: t.other, list: other }] as group (group.title)}
          {#if group.list.length}
            <h3>{group.title}</h3>
            <div class="extensions">
              {#each group.list as ext (ext.name)}
                <label class="check" class:on={ext.enabled}>
                  <input
                    type="checkbox"
                    checked={ext.enabled}
                    onchange={(e) => toggleExtension(ext.name, e.currentTarget.checked)}
                  />
                  <span>
                    <code>{ext.name}</code>
                    {#if t.extHints[ext.name]}<small>{t.extHints[ext.name]}</small>{/if}
                    {#if t.extNeeds[ext.name]}<small class="needs">{t.extNeeds[ext.name]}</small>{/if}
                  </span>
                  {#if ext.default}<em>{t.isDefault}</em>{/if}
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
  .check small.needs {
    color: var(--amber);
  }
</style>
