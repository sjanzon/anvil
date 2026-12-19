<script lang="ts">
  // Databases tab: server values of MariaDB/MySQL (my.ini) and PostgreSQL (-c options).
  // Stored in anvil.json, applied when the database starts. Sections only for what is installed.
  // Below that the data folders in data/, one per version series, which can be deleted here.
  import {
    api,
    LOG_STATEMENTS,
    SQL_MODES,
    type DatabaseConfig,
    type DataDir,
    type DatabaseOverview,
    type LogStatement,
    type ServiceId,
  } from "$lib/api";
  import { i18n } from "$lib/i18n.svelte";
  import { formatBytes } from "$lib/packages.svelte";
  import { rig } from "$lib/store.svelte";
  import Select from "./Select.svelte";
  import HelpButton from "./HelpButton.svelte";
  import InfoTip from "./InfoTip.svelte";
  import "$lib/config-page.css";

  let { onInstall }: { onInstall: () => void } = $props();

  const t = $derived(i18n.t.database);
  /** Explanation of every SQL mode for the info mark */
  const sqlModeTip = $derived(SQL_MODES.map((m) => `${t.sqlModes[m]}: ${t.sqlModeHints[m]}`).join("\n\n"));

  let data = $state<DatabaseOverview | null>(null);
  const config = $derived(data?.config);

  const dbs = $derived(
    rig.services.filter((s) => s.installed && (s.id === "mariadb" || s.id === "mysql" || s.id === "postgresql")),
  );
  const mysqlLike = $derived(dbs.filter((s) => s.id !== "postgresql"));
  const postgres = $derived(dbs.find((s) => s.id === "postgresql"));
  const anyRunning = $derived(dbs.some((s) => s.status === "running"));

  const busy = (id: ServiceId) => {
    const s = rig.services.find((x) => x.id === id);
    return s?.status === "starting" || s?.status === "stopping";
  };
  const label = (id: ServiceId) => rig.services.find((s) => s.id === id)?.name ?? id;

  let dataDirs = $state<DataDir[] | null>(null);
  // Two-step deletion instead of a dialog, like removing packages
  let confirmDelete = $state<string | null>(null);
  let deleting = $state<string | null>(null);
  let confirmTimer: ReturnType<typeof setTimeout> | undefined;
  const ENGINES: Partial<Record<DataDir["engine"], string>> = {
    mariadb: "MariaDB",
    mysql: "MySQL",
    postgresql: "PostgreSQL",
  };

  async function load() {
    data = await api.databaseOverview();
    // A first start creates the folder, so re-read it together with the overview
    dataDirs = await api.listDataDirs();
  }

  /** Is the database running on this folder right now? */
  function inUse(dir: DataDir): boolean {
    const s = rig.services.find((x) => x.id === dir.engine);
    return !!s && s.status !== "stopped" && s.status !== "error" && !!s.version && dir.versions.includes(s.version);
  }

  async function deleteDir(dir: DataDir) {
    if (confirmDelete !== dir.name) {
      confirmDelete = dir.name;
      clearTimeout(confirmTimer);
      confirmTimer = setTimeout(() => (confirmDelete = null), 4000);
      return;
    }
    confirmDelete = null;
    deleting = dir.name;
    const ok = await rig.run(() => api.deleteDataDir(dir.name));
    deleting = null;
    if (ok) rig.notify(t.dataDeleted(dir.name), "success");
    dataDirs = await api.listDataDirs();
  }

  // On open and after a database starts, stops or restarts, re-check what is outdated
  $effect(() => {
    for (const s of dbs) {
      void s.status;
      void s.startedAt;
    }
    rig.run(load);
  });

  /** Modify a copy of the config, save and reload. On error the saved state applies again. */
  async function save(change: (c: DatabaseConfig) => void) {
    if (!data) return;
    const next = $state.snapshot(data.config) as DatabaseConfig;
    change(next);
    await rig.run(() => api.setDatabaseConfig(next));
    await rig.run(load);
  }

  /** Number field: whole numbers (or with `decimal` fractions) between min and max */
  function numberInput(
    apply: (c: DatabaseConfig, n: number) => void,
    min: number,
    max: number,
    reset: () => number,
    decimal = false,
  ) {
    return (event: Event) => {
      const input = event.currentTarget as HTMLInputElement;
      const n = Number(input.value.replace(",", "."));
      if (input.value.trim() === "" || !Number.isFinite(n) || (!decimal && !Number.isInteger(n)) || n < min || n > max) {
        rig.notify(t.numberInvalid(min, max));
        input.value = String(reset());
        return;
      }
      save((c) => apply(c, n));
    };
  }
</script>

<div class="config-page">
  <header>
    <div>
      <h1>{t.title}<HelpButton page="database" title={t.title} /></h1>
    </div>
  </header>

  {#if dbs.length === 0}
    <div class="empty">
      <p>{t.none}</p>
      <button class="btn primary" onclick={onInstall}>{t.install}</button>
    </div>
  {:else if data && config}
    {#each data.pending as id (id)}
      <div class="pending" role="status">
        <span>{t.pending(label(id))}</span>
        <button class="btn primary" disabled={busy(id)} onclick={() => rig.run(() => api.restart(id))}>
          {t.restart(label(id))}
        </button>
      </div>
    {/each}

    <!-- At the top like the restart notices, as it applies to all server values below -->
    {#if !data.pending.length && !anyRunning}
      <p class="note footer">{t.pendingStopped}</p>
    {/if}

    {#if mysqlLike.length}
      {#if data.missingPlaceholder}
        <p class="warn notice">{t.customTemplate}</p>
      {/if}

      <!-- MariaDB / MySQL -->
      <section>
        <div class="label">
          <h2>{mysqlLike.map((s) => s.name).join(" / ")}</h2>
          <p>{mysqlLike.length > 1 ? t.mysqlHintBoth : t.mysqlHint}</p>
          <div class="open">
            {#each mysqlLike as s (s.id)}
              <button class="btn small" title={t.openIniHint(s.name)} onclick={() => rig.run(() => api.openDatabaseConf(s.id))}>
                {mysqlLike.length > 1 ? t.openIniOf(s.name) : t.openIni}
              </button>
            {/each}
          </div>
        </div>

        <div class="body">
          <div class="inputs">
            <label title={t.bufferPoolHint}>
              <span>{t.bufferPool}</span>
              <input
                type="number"
                min="8"
                max="65536"
                value={config.mysql.bufferPoolMb}
                onchange={numberInput((c, n) => (c.mysql.bufferPoolMb = n), 8, 65536, () => config.mysql.bufferPoolMb)}
              />
            </label>
            <label title={t.packetHint}>
              <span>{t.packet}</span>
              <input
                type="number"
                min="1"
                max="1024"
                value={config.mysql.maxAllowedPacketMb}
                onchange={numberInput(
                  (c, n) => (c.mysql.maxAllowedPacketMb = n),
                  1,
                  1024,
                  () => config.mysql.maxAllowedPacketMb,
                )}
              />
            </label>
            <label title={t.connectionsHint}>
              <span>{t.connections}</span>
              <input
                type="number"
                min="1"
                max="10000"
                value={config.mysql.maxConnections}
                onchange={numberInput(
                  (c, n) => (c.mysql.maxConnections = n),
                  1,
                  10000,
                  () => config.mysql.maxConnections,
                )}
              />
            </label>
          </div>

          <div class="grid-row wide-caption">
            <span class="caption">{t.sqlMode}<InfoTip text={sqlModeTip} /></span>
            <div class="stack">
              <div class="segmented" role="radiogroup" aria-label={t.sqlMode}>
                {#each SQL_MODES as mode (mode)}
                  <button
                    role="radio"
                    aria-checked={config.mysql.sqlMode === mode}
                    class:active={config.mysql.sqlMode === mode}
                    onclick={() => save((c) => (c.mysql.sqlMode = mode))}>{t.sqlModes[mode]}</button
                  >
                {/each}
              </div>
            </div>
          </div>

          <div class="switches stacked">
            <div class="with-value">
              <label class="switch" title={t.slowLogHint(config.mysql.longQueryTime)}>
                <input
                  type="checkbox"
                  checked={config.mysql.slowQueryLog}
                  onchange={(e) => save((c) => (c.mysql.slowQueryLog = e.currentTarget.checked))}
                />
                <span class="track" aria-hidden="true"></span>
                <span>{t.slowLog}</span>
              </label>
              <!-- Always visible, so the threshold can be set before turning the log on -->
              <label class="inline" class:off={!config.mysql.slowQueryLog} title={t.longQueryHint}>
                <span>{t.longQuery}</span>
                <input
                  type="number"
                  min="0"
                  max="3600"
                  step="0.1"
                  value={config.mysql.longQueryTime}
                  onchange={numberInput(
                    (c, n) => (c.mysql.longQueryTime = n),
                    0,
                    3600,
                    () => config.mysql.longQueryTime,
                    true,
                  )}
                />
              </label>
            </div>
            <label class="switch" title={t.generalLogHint}>
              <input
                type="checkbox"
                checked={config.mysql.generalLog}
                onchange={(e) => save((c) => (c.mysql.generalLog = e.currentTarget.checked))}
              />
              <span class="track" aria-hidden="true"></span>
              <span>{t.generalLog}</span>
            </label>
          </div>
          {#if config.mysql.generalLog}
            <p class="warn">{t.generalLogWarn}</p>
          {/if}
        </div>
      </section>
    {/if}

    {#if postgres}
      <!-- PostgreSQL -->
      <section>
        <div class="label">
          <h2>PostgreSQL</h2>
          <p>{t.pgHint}</p>
          <button class="btn small" title={t.openPgHint} onclick={() => rig.run(() => api.openDatabaseConf("postgresql"))}>
            {t.openPg}
          </button>
        </div>

        <div class="body">
          <div class="inputs">
            <label title={t.sharedBuffersHint}>
              <span>{t.sharedBuffers}</span>
              <input
                type="number"
                min="16"
                max="65536"
                value={config.postgresql.sharedBuffersMb}
                onchange={numberInput(
                  (c, n) => (c.postgresql.sharedBuffersMb = n),
                  16,
                  65536,
                  () => config.postgresql.sharedBuffersMb,
                )}
              />
            </label>
            <label title={t.workMemHint}>
              <span>{t.workMem}</span>
              <input
                type="number"
                min="1"
                max="4096"
                value={config.postgresql.workMemMb}
                onchange={numberInput(
                  (c, n) => (c.postgresql.workMemMb = n),
                  1,
                  4096,
                  () => config.postgresql.workMemMb,
                )}
              />
            </label>
            <label title={t.connectionsHint}>
              <span>{t.connections}</span>
              <input
                type="number"
                min="1"
                max="10000"
                value={config.postgresql.maxConnections}
                onchange={numberInput(
                  (c, n) => (c.postgresql.maxConnections = n),
                  1,
                  10000,
                  () => config.postgresql.maxConnections,
                )}
              />
            </label>
          </div>

          <div class="grid-row wide-caption">
            <span class="caption">{t.logStatement}<InfoTip text={t.pgLogNote} /></span>
            <div class="stack">
              <Select
                label={t.logStatement}
                value={config.postgresql.logStatement}
                options={[...LOG_STATEMENTS]}
                onchange={(v) => save((c) => (c.postgresql.logStatement = v as LogStatement))}
              />
              <p class="note">{t.logStatementHints[config.postgresql.logStatement]}</p>
            </div>
          </div>

          <div class="switches stacked">
            <div class="with-value">
              <label class="switch" title={t.pgSlowHint(config.postgresql.slowQueryThresholdMs)}>
                <input
                  type="checkbox"
                  checked={config.postgresql.slowQueryLog}
                  onchange={(e) => save((c) => (c.postgresql.slowQueryLog = e.currentTarget.checked))}
                />
                <span class="track" aria-hidden="true"></span>
                <span>{t.slowLog}</span>
              </label>
              <label class="inline" class:off={!config.postgresql.slowQueryLog} title={t.pgSlowMsHint}>
                <span>{t.pgSlowMs}</span>
                <input
                  type="number"
                  min="0"
                  max="3600000"
                  value={config.postgresql.slowQueryThresholdMs}
                  onchange={numberInput(
                    (c, n) => (c.postgresql.slowQueryThresholdMs = n),
                    0,
                    3600000,
                    () => config.postgresql.slowQueryThresholdMs,
                  )}
                />
              </label>
            </div>
          </div>
        </div>
      </section>
    {/if}
  {/if}

  <!-- Also without an installed database, so leftover folders can still be removed -->
  {#if dataDirs && (dataDirs.length || dbs.length)}
    <section>
      <div class="label">
        <h2>{t.data}<InfoTip text={t.dataNote} /></h2>
        <p>{t.dataHint}</p>
      </div>
      <div class="body">
        {#if dataDirs.length === 0}
          <p class="plain muted">{t.dataEmpty}</p>
        {:else}
          <ul class="datadirs">
            {#each dataDirs as dir (dir.name)}
              {@const running = inUse(dir)}
              <li>
                <div>
                  <strong>{ENGINES[dir.engine] ?? dir.engine} {dir.series}</strong>
                  <small>
                    <code>data/{dir.name}</code> · {formatBytes(dir.size) || "0 MB"} ·
                    {dir.versions.length ? t.dataUsedBy(dir.versions.join(", ")) : t.dataOrphan}
                    {#if running}· <span class="live">{t.dataInUse}</span>{/if}
                  </small>
                </div>
                <button
                  class="btn"
                  class:danger={confirmDelete === dir.name}
                  disabled={deleting === dir.name}
                  onclick={() => deleteDir(dir)}
                >
                  {confirmDelete === dir.name ? (running ? t.dataConfirmRunning : t.dataConfirm) : t.dataDelete}
                </button>
              </li>
            {/each}
          </ul>
        {/if}
      </div>
    </section>
  {/if}

</div>

<style>
  .muted {
    color: var(--muted);
  }
  .datadirs {
    display: grid;
    gap: 0.4rem;
    max-width: 40rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .datadirs li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    padding: 0.55rem 0.6rem 0.55rem 1rem;
    border: 1px solid var(--line);
    border-radius: 11px;
    background: var(--face);
  }
  .datadirs strong {
    display: block;
    font-size: var(--t-base);
    font-weight: 600;
  }
  .datadirs small {
    font-size: var(--t-small);
    color: var(--muted);
  }
  .datadirs .live {
    color: var(--run);
  }
  .btn.danger {
    border-color: var(--err);
    color: var(--err);
  }
  .stack {
    display: grid;
    justify-items: start;
  }
  .grid-row.wide-caption {
    grid-template-columns: 6rem 1fr;
  }
  .open {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem;
    margin-top: 0.75rem;
  }
  .open .btn {
    margin-top: 0;
  }
  .switches.stacked {
    flex-direction: column;
    align-items: flex-start;
    gap: 0.8rem;
  }
  .with-value {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 0.5rem 1rem;
  }
  /* Same size as the switch label next to it, so both texts share one baseline */
  .inline {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: var(--t-base);
    color: var(--faint);
  }
  .inline input {
    width: 7rem;
  }
  /* Log is off: the threshold stays editable, but reads as inactive */
  .inline.off {
    opacity: 0.55;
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
</style>
