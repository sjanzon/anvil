<script lang="ts">
  // Adminer, like phpMyAdmin, runs inside Apache. It works with MariaDB/MySQL and PostgreSQL,
  // so there is one open button per running database; each logs in automatically.
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { api, type ServiceInfo } from "$lib/api";
  import { i18n } from "$lib/i18n.svelte";
  import { rig } from "$lib/store.svelte";
  import RackFrame from "./RackFrame.svelte";
  import Select from "./Select.svelte";

  let { onInstall }: { onInstall: () => void } = $props();

  const t = $derived(i18n.t.adminer);
  const tu = $derived(i18n.t.unit);

  const apache = $derived(rig.services.find((s) => s.id === "apache"));
  const databases = $derived(
    rig.services.filter((s) => (s.id === "mariadb" || s.id === "mysql" || s.id === "postgresql") && s.installed),
  );
  const running = $derived(databases.filter((s) => s.status === "running"));

  const installed = $derived(rig.adminer !== null);
  const deps = $derived([apache, ...databases].filter((s): s is ServiceInfo => s !== undefined));
  const starting = $derived(deps.some((s) => s.status === "starting"));
  const stopping = $derived(deps.some((s) => s.status === "stopping"));
  const busy = $derived(starting || stopping);
  /** Apache is running but doesn't mount /adminer yet (installed after it started) */
  const needsRestart = $derived(apache?.status === "running" && !rig.adminerLinked);
  const ready = $derived(apache?.status === "running" && !needsRestart && running.length > 0);

  const status = $derived(
    !installed || !apache?.installed || databases.length === 0
      ? "stopped"
      : ready
        ? "running"
        : stopping
          ? "stopping"
          : starting
            ? "starting"
            : "stopped",
  );

  const base = $derived.by(() => {
    const port = apache?.port ?? 80;
    return `http://localhost${port === 80 ? "" : `:${port}`}/adminer/`;
  });

  /** Versions only rewrite etc/adminer/index.php, so Apache keeps running */
  async function changeVersion(version: string) {
    await rig.run(() => api.setVersion("adminer", version));
    await rig.load();
  }
</script>

<RackFrame name="Adminer" {status} missing={!installed} unit="adminer">
  {#snippet state()}
    {#if !installed}
      {tu.notInstalled}
    {:else if !apache?.installed}
      {i18n.t.pma.needs("Apache")}
    {:else if databases.length === 0}
      {t.noDatabase}
    {:else if ready}
      {t.ready}
    {:else if needsRestart}
      {i18n.t.php.pending}
    {:else if stopping}
      {tu.status.stopping}
    {:else if starting}
      {tu.status.starting}
    {:else if apache.status !== "running"}
      {i18n.t.pma.waitingFor("Apache", 1)}
    {:else}
      {t.waitingForDb}
    {/if}
  {/snippet}

  {#snippet fields()}
    <div class="field">
      <span aria-hidden="true">{tu.version}</span>
      <Select
        label="Adminer {tu.version}"
        value={rig.adminer}
        options={rig.adminerVersions}
        disabled={busy}
        onchange={changeVersion}
      />
    </div>
    <div class="field">
      <span aria-hidden="true">{t.databases}</span>
      <span class="value">{databases.map((d) => d.name).join(", ") || "–"}</span>
    </div>
  {/snippet}

  {#snippet actions()}
    {#if !installed || !apache?.installed || databases.length === 0}
      <button class="btn primary" onclick={onInstall}>{tu.install}</button>
    {:else if needsRestart}
      <button class="btn power primary" disabled={busy} onclick={() => rig.run(() => api.restart("apache"))}>
        {tu.restart}
      </button>
    {:else if ready}
      {#each running as db, i (db.id)}
        <button
          class="btn"
          class:power={i === running.length - 1}
          class:primary={i === running.length - 1}
          title={t.openHint(db.name)}
          onclick={() => openUrl(`${base}?anvil=${db.id}`)}
        >
          {running.length > 1 ? db.name : t.open}
        </button>
      {/each}
    {/if}
  {/snippet}
</RackFrame>

<style>
  .value {
    display: flex;
    align-items: center;
    height: 1.9rem;
    font-size: var(--t-base);
    color: var(--muted);
  }
</style>
