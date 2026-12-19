<script lang="ts">
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { api, type PortKind, type ServiceInfo } from "$lib/api";
  import { i18n } from "$lib/i18n.svelte";
  import RackFrame from "./RackFrame.svelte";
  import Select from "./Select.svelte";
  import { formatUptime, rig } from "$lib/store.svelte";

  let {
    service,
    onShowLog,
    onInstall,
  }: { service: ServiceInfo; onShowLog: (file: string) => void; onInstall: () => void } = $props();

  const busy = $derived(service.status === "starting" || service.status === "stopping");
  const active = $derived(service.status === "running" || busy);
  const t = $derived(i18n.t.unit);
  const statusText = $derived(t.status[service.status]);
  const uptime = $derived(
    service.status === "running" && service.startedAt
      ? formatUptime(rig.now - service.startedAt * 1000)
      : null,
  );
  const logFile = $derived(
    service.id === "apache"
      ? "apache_error.log"
      : service.id === "mailpit"
        ? "mailpit_console.log"
        : `${service.id}.log`,
  );
  const url = $derived(`http://localhost${service.port === 80 ? "" : `:${service.port}`}`);
  const mailUrl = $derived(`http://localhost:${service.uiPort}`);

  /** Another service already runs on our port (MariaDB and MySQL both default to 3306) */
  const portTakenBy = $derived(
    active
      ? undefined
      : rig.services.find(
          (s) =>
            s.id !== service.id &&
            s.status !== "stopped" &&
            s.status !== "error" &&
            [s.port, s.uiPort, s.httpsPort].includes(service.port),
        ),
  );

  /** Ports shown as fields, the main port first */
  const ports = $derived(
    [
      { kind: "main" as PortKind, port: service.port, label: service.id === "mailpit" ? t.portSmtp : t.port },
      service.uiPort !== null ? { kind: "ui" as PortKind, port: service.uiPort, label: t.portUi } : null,
      service.httpsPort !== null ? { kind: "https" as PortKind, port: service.httpsPort, label: t.portHttps } : null,
    ].filter((p) => p !== null),
  );

  /** Inline error per port field, instead of a notice in the corner */
  let portErrors = $state<Partial<Record<PortKind, string>>>({});

  function toggle() {
    rig.run(() => (active ? api.stop(service.id) : api.start(service.id)));
  }

  /** Save the new version and restart a running service right away */
  async function changeVersion(target: ServiceInfo["id"] | "php", version: string) {
    await rig.run(() => api.setVersion(target, version));
    await rig.load();
    if (service.status === "running") rig.run(() => api.restart(service.id));
  }

  async function changePort(kind: PortKind, event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const port = Number(input.value);
    if (!Number.isInteger(port) || port < 1 || port > 65535) {
      portErrors[kind] = t.portRange;
      return;
    }
    try {
      await api.setPort(service.id, port, kind);
      delete portErrors[kind];
    } catch (error) {
      portErrors[kind] = String(error);
    }
    await rig.load();
  }

  /** Port conflict: take the suggested port and try again */
  async function useSuggestion() {
    const c = service.conflict;
    if (!c?.suggestion) return;
    const ok = await rig.run(() => api.setPort(service.id, c.suggestion!, c.kind));
    await rig.load();
    if (ok) rig.run(() => api.start(service.id));
  }

</script>

<RackFrame
  name={service.name}
  status={service.status}
  missing={!service.installed}
  message={service.message}
  unit={service.id}
>
  {#snippet state()}
    {#if service.installed}
      {statusText}{#if uptime}<span class="uptime">{t.since(uptime)}</span>{/if}
    {:else}
      {t.notInstalled}
    {/if}
  {/snippet}

  {#snippet fields()}
    <div class="field">
      <span aria-hidden="true">{t.version}</span>
      <Select
        label="{service.name} {t.version}"
        value={service.version}
        options={service.versions}
        disabled={busy}
        onchange={(v) => changeVersion(service.id, v)}
      />
    </div>
    {#if service.php}
      <div class="field">
        <span aria-hidden="true">PHP</span>
        {#if service.php.versions.length}
          <Select
            label="PHP {t.version}"
            value={service.php.version}
            options={service.php.versions}
            disabled={busy}
            onchange={(v) => changeVersion("php", v)}
          />
        {:else}
          <button class="link" onclick={onInstall}>{t.installLink}</button>
        {/if}
      </div>
    {:else}
      <!-- Keeps the second column free, so the ports line up across all units -->
      <div class="field" aria-hidden="true"></div>
    {/if}
    {#each ports as p (p.kind)}
      <label class="field port" class:invalid={portErrors[p.kind]}>
        <span>{p.label}</span>
        <input
          type="number"
          min="1"
          max="65535"
          value={p.port}
          disabled={active}
          title={active ? t.stopToChange : (portErrors[p.kind] ?? undefined)}
          aria-invalid={portErrors[p.kind] ? "true" : undefined}
          onchange={(e) => changePort(p.kind, e)}
        />
      </label>
    {/each}
    {#each Object.values(portErrors) as error}
      <p class="field-error" role="alert">{error}</p>
    {/each}
    {#if portTakenBy && service.installed && service.status !== "error"}
      <p class="port-note" role="status">{t.portTakenBy(service.port, portTakenBy.name)}</p>
    {/if}
  {/snippet}

  {#snippet actions()}
    {#if service.installed}
      {#if service.id === "apache" && service.status === "running"}
        <button class="btn" onclick={() => openUrl(url)}>{t.openBrowser}</button>
      {/if}
      {#if service.id === "mailpit" && service.status === "running"}
        <button class="btn" title={t.openMailHint} onclick={() => openUrl(mailUrl)}>{t.openMail}</button>
      {/if}
      <button class="btn" onclick={() => onShowLog(logFile)}>{t.log}</button>
      {#if service.status === "running"}
        <button class="btn" onclick={() => rig.run(() => api.restart(service.id))}>{t.restart}</button>
      {/if}
      <button class="btn power" class:primary={!active} disabled={busy} onclick={toggle}>
        {active ? t.stop : t.start}
      </button>
    {:else}
      <button class="btn primary" onclick={onInstall}>{t.install}</button>
    {/if}
  {/snippet}

  {#snippet extra()}
    {#if service.conflict?.suggestion && service.status === "error"}
      <button class="btn" onclick={useSuggestion}>{t.useSuggestion(service.conflict.suggestion)}</button>
    {/if}
  {/snippet}
</RackFrame>

<style>
  /* Not an error yet: the start would fail, so say why before it is tried */
  .port-note {
    flex-basis: 100%;
    margin: -0.2rem 0 0;
    font-size: var(--t-small);
    color: var(--amber);
  }
</style>
