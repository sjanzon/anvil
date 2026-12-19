<script lang="ts">
  // phpMyAdmin is not a separate process; it runs inside Apache and talks to the database.
  // The unit has no start button of its own: it only shows whether both are running and then opens phpMyAdmin.
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { api, type ServiceInfo } from "$lib/api";
  import { i18n } from "$lib/i18n.svelte";
  import { rig } from "$lib/store.svelte";
  import RackFrame from "./RackFrame.svelte";
  import Select from "./Select.svelte";

  let { onInstall }: { onInstall: () => void } = $props();

  const t = $derived(i18n.t.pma);
  const tu = $derived(i18n.t.unit);

  const apache = $derived(rig.services.find((s) => s.id === "apache"));
  /** MariaDB or MySQL, whichever is running (or starting); otherwise the first installed one */
  const mysqlish = $derived(rig.services.filter((s) => (s.id === "mariadb" || s.id === "mysql") && s.installed));
  const db = $derived(
    mysqlish.find((s) => s.status === "running") ??
      mysqlish.find((s) => s.status === "starting" || s.status === "stopping") ??
      mysqlish[0],
  );
  const deps = $derived([apache, db].filter((s): s is ServiceInfo => s !== undefined));

  const installed = $derived(rig.phpmyadmin !== null);
  const missingDep = $derived(
    deps.find((s) => !s.installed) ?? (db ? undefined : { name: t.mysqlOrMariadb }),
  );
  const waiting = $derived(deps.filter((s) => s.status !== "running"));
  const starting = $derived(deps.some((s) => s.status === "starting"));
  const stopping = $derived(deps.some((s) => s.status === "stopping"));
  const busy = $derived(starting || stopping);
  /** Apache is running but doesn't know phpMyAdmin yet (freshly installed or version switched) */
  const needsRestart = $derived(apache?.status === "running" && !rig.phpmyadminLinked);
  const ready = $derived(waiting.length === 0 && !needsRestart);

  const status = $derived(
    !installed || missingDep
      ? "stopped"
      : ready
        ? "running"
        : stopping
          ? "stopping"
          : starting
            ? "starting"
            : "stopped",
  );
  const names = (list: ServiceInfo[]) => list.map((s) => s.name).join(t.and);

  const url = $derived.by(() => {
    const port = apache?.port ?? 80;
    return `http://localhost${port === 80 ? "" : `:${port}`}/phpmyadmin/`;
  });

  async function changeVersion(version: string) {
    await rig.run(() => api.setVersion("phpmyadmin", version));
    await rig.load();
    // The alias in httpd.conf points to the version folder
    if (apache?.status === "running") rig.run(() => api.restart("apache"));
  }
</script>

<RackFrame name="phpMyAdmin" {status} missing={!installed} unit="phpmyadmin">
  {#snippet state()}
    {#if !installed}
      {tu.notInstalled}
    {:else if missingDep}
      {t.needs(missingDep.name)}
    {:else if ready}
      {t.ready}
    {:else if needsRestart}
      {i18n.t.php.pending}
    {:else if stopping}
      {tu.status.stopping}
    {:else if starting}
      {tu.status.starting}
    {:else}
      {t.waitingFor(names(waiting), waiting.length)}
    {/if}
  {/snippet}

  {#snippet fields()}
    <div class="field">
      <span aria-hidden="true">{tu.version}</span>
      <Select
        label="phpMyAdmin {tu.version}"
        value={rig.phpmyadmin}
        options={rig.phpmyadminVersions}
        disabled={busy}
        onchange={changeVersion}
      />
    </div>
    {#if db}
      <div class="field">
        <span aria-hidden="true">{t.database}</span>
        <span class="value">{db.name}{db.version ? ` ${db.version}` : ""}</span>
      </div>
    {/if}
  {/snippet}

  {#snippet actions()}
    {#if !installed}
      <button class="btn primary" onclick={onInstall}>{tu.install}</button>
    {:else if missingDep}
      <button class="btn primary" onclick={onInstall}>{tu.install}</button>
    {:else if ready}
      <button class="btn power primary" onclick={() => openUrl(url)}>{t.open}</button>
    {:else if needsRestart}
      <button class="btn power primary" disabled={busy} onclick={() => rig.run(() => api.restart("apache"))}>
        {tu.restart}
      </button>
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
