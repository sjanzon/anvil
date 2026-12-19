<script lang="ts">
  import { onMount } from "svelte";
  import { api, type UnitId } from "$lib/api";
  import { rig } from "$lib/store.svelte";
  import Logo from "$lib/components/Logo.svelte";
  import RackUnit from "$lib/components/RackUnit.svelte";
  import PmaUnit from "$lib/components/PmaUnit.svelte";
  import AdminerUnit from "$lib/components/AdminerUnit.svelte";
  import LogView from "$lib/components/LogView.svelte";
  import PackagesView from "$lib/components/PackagesView.svelte";
  import RuntimeNotice from "$lib/components/RuntimeNotice.svelte";
  import UpdateNotice from "$lib/components/UpdateNotice.svelte";
  import SettingsView from "$lib/components/SettingsView.svelte";
  import PhpView from "$lib/components/PhpView.svelte";
  import ApacheView from "$lib/components/ApacheView.svelte";
  import DatabaseView from "$lib/components/DatabaseView.svelte";
  import ProjectsView from "$lib/components/ProjectsView.svelte";
  import HelpButton from "$lib/components/HelpButton.svelte";
  import Embers from "$lib/components/Embers.svelte";
  import Onboarding from "$lib/components/Onboarding.svelte";
  import { onboarding } from "$lib/onboarding.svelte";
  import { files } from "$lib/files.svelte";
  import { packages } from "$lib/packages.svelte";
  import { theme } from "$lib/theme.svelte";
  import { motion } from "$lib/motion.svelte";
  import { i18n } from "$lib/i18n.svelte";
  import { fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";

  type View = "services" | "projects" | "logs" | "apache" | "php" | "database" | "packages" | "settings";
  /** Order = Ctrl+1 … Ctrl+8 */
  const VIEWS: View[] = ["services", "projects", "logs", "apache", "php", "database", "packages", "settings"];
  let view = $state<View>("services");
  let logFile = $state<string | null>(null);

  const installed = $derived(rig.services.filter((s) => s.installed));

  const key = (v: View) => String(VIEWS.indexOf(v) + 1);
  const running = $derived(rig.services.filter((s) => s.status === "running"));
  const anyActive = $derived(rig.services.some((s) => s.status !== "stopped" && s.status !== "error"));

  const t = $derived(i18n.t);

  // Services page: only what is installed, servers apart from the tools that run inside Apache.
  // Mailpit comes after the databases (the backend already sorts it last).
  const visible = (id: UnitId) => rig.showHidden || !rig.isHidden(id);
  const servers = $derived(installed.filter((s) => visible(s.id)));
  const tools = $derived(
    (
      [
        ["phpmyadmin", rig.phpmyadmin !== null],
        ["adminer", rig.adminer !== null],
      ] as [UnitId, boolean][]
    )
      .filter(([id, ok]) => ok && visible(id))
      .map(([id]) => id),
  );
  /** Installed units that are currently hidden */
  const hiddenCount = $derived(
    [
      ...installed.map((s) => s.id),
      ...(rig.phpmyadmin !== null ? (["phpmyadmin"] as const) : []),
      ...(rig.adminer !== null ? (["adminer"] as const) : []),
    ].filter((id) => rig.isHidden(id)).length,
  );
  const missing = $derived([
    ...rig.services.filter((s) => !s.installed).map((s) => s.name),
    ...(rig.services.length && rig.phpmyadmin === null ? ["phpMyAdmin"] : []),
    ...(rig.services.length && rig.adminer === null ? ["Adminer"] : []),
  ]);
  /** Share of installed services that are running: drives the ambient forge glow */
  const forge = $derived(installed.length ? running.length / installed.length : 0);

  const summary = $derived.by(() => {
    if (installed.length === 0) return t.services.none;
    if (running.length === 0) return t.services.allStopped;
    if (running.length === installed.length) return t.services.allRunning;
    return t.services.someRunning(running.length, installed.length);
  });

  onMount(() => {
    rig.run(() => rig.init());
    rig.run(() => packages.init());
    rig.run(() => theme.init());
    rig.run(() => motion.init());
    rig.run(() => i18n.init());
    rig.run(() => onboarding.init());
  });

  function showLog(file: string) {
    logFile = file;
    view = "logs";
  }

  function toggleAll() {
    if (!installed.length) return;
    rig.run(anyActive ? api.stopAll : api.startAll);
  }

  /** Ctrl+1…8 switches views, Ctrl+Shift+S starts or stops everything */
  function onkeydown(e: KeyboardEvent) {
    if (onboarding.open) return;
    if (!e.ctrlKey || e.altKey || e.metaKey) return;
    const index = Number(e.key) - 1;
    if (!e.shiftKey && index >= 0 && index < VIEWS.length) {
      e.preventDefault();
      view = VIEWS[index];
    } else if (e.shiftKey && e.key.toLowerCase() === "s") {
      e.preventDefault();
      toggleAll();
    }
  }

  /** File browser open: the main menu makes room for it (Ctrl+1…8 still switch pages) */
  const focus = $derived(view === "projects" && files.project !== null);

  // Quitting with unsaved files: the editor asks on the projects page
  $effect(() => {
    if (files.prompt?.kind === "quit") view = "projects";
  });

  // Tray menu in the current language, tooltip with the current state
  $effect(() => {
    const labels = {
      ...t.tray,
      startAll: t.services.startAll,
      stopAll: t.services.stopAll,
    };
    const tooltip = `Anvil – ${summary}`;
    api.setTray(labels, tooltip).catch(() => {});
  });
</script>

<svelte:window {onkeydown} />

<div class="app" class:focus={focus} style:--forge={forge}>
  <nav inert={focus} aria-hidden={focus ? "true" : undefined}>
    <div class="scroll">
    <div class="brand">
      <Logo size={44} live={running.length > 0} />
      <span>Anvil</span>
      <small class="version">{__APP_VERSION__}</small>
    </div>

    <div class="group">
      <p>{t.nav.groups.run}</p>
      <ul>
        <li>
          <button data-tour="services" class:active={view === "services"} title={t.nav.shortcut(key("services"))} onclick={() => (view = "services")}>
            <svg viewBox="0 0 20 20" aria-hidden="true"
              ><rect x="3" y="3.5" width="14" height="4" rx="1.2" /><rect x="3" y="8" width="14" height="4" rx="1.2" /><rect
                x="3"
                y="12.5"
                width="14"
                height="4"
                rx="1.2"
              /></svg
            >
            {t.nav.services}
          </button>
        </li>
        <li>
          <button data-tour="projects" class:active={view === "projects"} title={t.nav.shortcut(key("projects"))} onclick={() => (view = "projects")}>
            <svg viewBox="0 0 20 20" aria-hidden="true"
              ><path
                d="M2.8 5.5c0-.8.6-1.5 1.4-1.5h3.6l1.7 2h6.3c.8 0 1.4.7 1.4 1.5v7c0 .8-.6 1.5-1.4 1.5H4.2c-.8 0-1.4-.7-1.4-1.5v-9Z"
                stroke-width="1.5"
                stroke-linejoin="round"
                style="fill: none"
              /></svg
            >
            {t.nav.projects}
          </button>
        </li>
        <li>
          <button data-tour="logs" class:active={view === "logs"} title={t.nav.shortcut(key("logs"))} onclick={() => (view = "logs")}>
            <svg viewBox="0 0 20 20" aria-hidden="true"
              ><path d="M4 5h12M4 9h9M4 13h12M4 17h6" stroke-width="1.6" stroke-linecap="round" fill="none" /></svg
            >
            {t.nav.logs}
          </button>
        </li>
      </ul>
    </div>

    <div class="group">
      <p>{t.nav.groups.config}</p>
      <ul>
        <li>
          <button data-tour="apache" class:active={view === "apache"} title={t.nav.shortcut(key("apache"))} onclick={() => (view = "apache")}>
            <svg viewBox="0 0 20 20" aria-hidden="true"
              ><path
                d="M3 6.5h14M3 13.5h14M10 3a10.5 10.5 0 0 1 0 14M10 3a10.5 10.5 0 0 0 0 14"
                stroke-width="1.5"
                stroke-linecap="round"
                fill="none"
              /><circle cx="10" cy="10" r="7" stroke-width="1.5" fill="none" /></svg
            >
            {t.nav.apache}
          </button>
        </li>
        <li>
          <button data-tour="php" class:active={view === "php"} title={t.nav.shortcut(key("php"))} onclick={() => (view = "php")}>
            <svg viewBox="0 0 20 20" aria-hidden="true"
              ><path
                d="M7 5.5 2.8 10 7 14.5M13 5.5l4.2 4.5-4.2 4.5M11.3 4 8.7 16"
                stroke-width="1.6"
                stroke-linecap="round"
                stroke-linejoin="round"
                fill="none"
              /></svg
            >
            {t.nav.php}
          </button>
        </li>
        <li>
          <button data-tour="database" class:active={view === "database"} title={t.nav.shortcut(key("database"))} onclick={() => (view = "database")}>
            <svg viewBox="0 0 20 20" aria-hidden="true"
              ><path
                d="M3.8 5c0-1.2 2.8-2.2 6.2-2.2s6.2 1 6.2 2.2-2.8 2.2-6.2 2.2S3.8 6.2 3.8 5ZM3.8 5v10c0 1.2 2.8 2.2 6.2 2.2s6.2-1 6.2-2.2V5M3.8 10c0 1.2 2.8 2.2 6.2 2.2s6.2-1 6.2-2.2"
                stroke-width="1.5"
                fill="none"
              /></svg
            >
            {t.nav.database}
          </button>
        </li>
      </ul>
    </div>

    <div class="group">
      <p>{t.nav.groups.manage}</p>
      <ul>
        <li>
          <button data-tour="packages" class:active={view === "packages"} title={t.nav.shortcut(key("packages"))} onclick={() => (view = "packages")}>
            <svg viewBox="0 0 20 20" aria-hidden="true"
              ><path
                d="M10 2.8 16.5 6v8L10 17.2 3.5 14V6L10 2.8Zm0 0V10m0 0 6.5-4M10 10 3.5 6M10 10v7.2"
                stroke-width="1.5"
                stroke-linejoin="round"
                fill="none"
              /></svg
            >
            {t.nav.packages}
            {#if packages.updates.length}
              <span class="badge" title={t.updates.title(packages.updates.length)}>{packages.updates.length}</span>
            {/if}
          </button>
        </li>
        <li>
          <button data-tour="settings" class:active={view === "settings"} title={t.nav.shortcut(key("settings"))} onclick={() => (view = "settings")}>
            <svg viewBox="0 0 20 20" aria-hidden="true"
              ><path
                d="M4 6h7m4 0h1M4 14h1m4 0h7M13 4v4M7 12v4"
                stroke-width="1.6"
                stroke-linecap="round"
                fill="none"
              /></svg
            >
            {t.nav.settings}
          </button>
        </li>
      </ul>
    </div>

    <div class="foot" data-tour="folders">
    <div class="folders">
      <p>{t.folders.title}</p>
      <button onclick={() => rig.run(() => api.openFolder("www"))}><svg viewBox="0 0 20 20" aria-hidden="true"><rect x="2.8" y="3.8" width="14.4" height="12.4" rx="1.6" /><path d="M2.8 7.5h14.4" /><path d="M5.2 5.7h.01M7.2 5.7h.01" stroke-width="1.8" /></svg>www</button>
      <button onclick={() => rig.run(() => api.openFolder("bin"))}><svg viewBox="0 0 20 20" aria-hidden="true"><rect x="5.5" y="5.5" width="9" height="9" rx="1.4" /><path d="M8 2.8v2.7M12 2.8v2.7M8 14.5v2.7M12 14.5v2.7M2.8 8h2.7M2.8 12h2.7M14.5 8h2.7M14.5 12h2.7" /></svg>bin</button>
      <button onclick={() => rig.run(() => api.openFolder("templates"))}><svg viewBox="0 0 20 20" aria-hidden="true"><path d="M6.5 3.5h6l3 3v8.5c0 .8-.6 1.5-1.4 1.5H6.5c-.8 0-1.4-.7-1.4-1.5V5c0-.8.6-1.5 1.4-1.5Z" /><path d="M12.5 3.5v3h3M8 10h4.5M8 13h3" /></svg>{t.folders.templates}</button>
      <button title={rig.root} onclick={() => rig.run(() => api.openFolder("root"))}><svg viewBox="0 0 20 20" aria-hidden="true"><rect x="7.5" y="2.8" width="5" height="4" rx="1" /><rect x="2.8" y="13.2" width="5" height="4" rx="1" /><rect x="12.2" y="13.2" width="5" height="4" rx="1" /><path d="M10 6.8V10M5.3 13.2V10h9.4v3.2" /></svg>{t.folders.root}</button>
    </div>
      <button class="terminal" title={t.folders.terminalHint} onclick={() => rig.run(() => api.openTerminal())}>
        <svg viewBox="0 0 20 20" aria-hidden="true"
          ><rect x="2.8" y="3.8" width="14.4" height="12.4" rx="1.6" stroke-width="1.5" fill="none" /><path
            d="m6 8 2.5 2L6 12m4.5 0H14"
            stroke-width="1.5"
            stroke-linecap="round"
            stroke-linejoin="round"
            fill="none"
          /></svg
        >
        {t.folders.terminal}
      </button>
    </div>
    </div>
  </nav>

  <!-- Behind main, so the sparks stay put while the view scrolls -->
  <div class="backdrop">
    <Embers />
  </div>

  <main>
    {#key view}
    <div class="view" class:see-through={view === "services" || view === "projects"} in:fly={{ y: 10, duration: motion.ms(280), easing: cubicOut }}>
    {#if view === "services"}
      <header>
        <div>
          <h1>{t.services.title}<HelpButton page="services" title={t.services.title} /></h1>
          <p>{summary}</p>
          {#if installed.length}
            <!-- One segment per installed service; it glows while that service runs -->
            <div class="heat" aria-hidden="true">
              {#each installed as s (s.id)}
                <i data-status={s.status} title={s.name}></i>
              {/each}
            </div>
          {/if}
        </div>
        {#if installed.length}
          {#if anyActive}
            <button class="btn" title="{t.nav.shortcut('Shift+S')}" onclick={() => rig.run(api.stopAll)}>{t.services.stopAll}</button>
          {:else}
            <button class="btn primary" title="{t.nav.shortcut('Shift+S')}" onclick={() => rig.run(api.startAll)}>{t.services.startAll}</button>
          {/if}
        {/if}
      </header>

      <RuntimeNotice compact onOpen={() => (view = "packages")} />
      <UpdateNotice onOpen={() => (view = "packages")} />

      {#if hiddenCount}
        <label class="switch">
          <input type="checkbox" bind:checked={rig.showHidden} />
          <span class="track" aria-hidden="true"></span>
          <span>{t.services.showHidden(hiddenCount)}</span>
        </label>
      {/if}

      {#if servers.length}
        <section class="rack-group">
          <h2>{t.services.servers}</h2>
          <div class="rack">
            {#each servers as service (service.id)}
              <RackUnit {service} onShowLog={showLog} onInstall={() => (view = "packages")} />
            {/each}
          </div>
        </section>
      {/if}

      {#if tools.length}
        <section class="rack-group">
          <h2>{t.services.tools}</h2>
          <div class="rack">
            {#each tools as id (id)}
              {#if id === "phpmyadmin"}
                <PmaUnit onInstall={() => (view = "packages")} />
              {:else}
                <AdminerUnit onInstall={() => (view = "packages")} />
              {/if}
            {/each}
          </div>
        </section>
      {/if}

      {#if hiddenCount && !servers.length && !tools.length}
        <p class="empty">{t.services.allHidden}</p>
      {/if}

      {#if missing.length}
        <p class="more">
          {t.services.notInstalled(missing.join(", "))}
          <button class="link" onclick={() => (view = "packages")}>{t.services.openPackages}</button>
        </p>
      {/if}
    {:else if view === "projects"}
      <ProjectsView onInstall={() => (view = "packages")} />
    {:else if view === "apache"}
      <ApacheView onInstall={() => (view = "packages")} />
    {:else if view === "php"}
      <PhpView onShowLog={showLog} onInstall={() => (view = "packages")} />
    {:else if view === "database"}
      <DatabaseView onInstall={() => (view = "packages")} />
    {:else if view === "packages"}
      <PackagesView />
    {:else if view === "settings"}
      <SettingsView />
    {:else}
      <header>
        <div>
          <h1>{t.logs.title}<HelpButton page="logs" title={t.logs.title} /></h1>
        </div>
      </header>
      <div class="full">
        <LogView bind:file={logFile} />
      </div>
    {/if}
    </div>
    {/key}
  </main>

  {#if packages.dragging}
    <div class="drop" aria-hidden="true" transition:fly={{ y: 0, duration: motion.ms(150) }}>
      <div>
        <strong>{t.drop.title}</strong>
        <p>{t.drop.hint}</p>
      </div>
    </div>
  {/if}

  <Onboarding />

  {#if rig.toast}
    <div
      class="toast"
      data-kind={rig.toast.kind}
      role={rig.toast.kind === "error" ? "alert" : "status"}
      transition:fly={{ y: 16, duration: motion.ms(260), easing: cubicOut }}
    >
      <span>{rig.toast.message}</span>
      <button onclick={() => rig.dismissToast()} aria-label={t.closeNotice}>×</button>
    </div>
  {/if}
</div>

<style>
  .app {
    --forge: 0;
    display: grid;
    grid-template-columns: 14rem 1fr;
    grid-template-rows: minmax(0, 1fr);
    height: 100vh;
    background: var(--chassis);
    transition: grid-template-columns 0.3s var(--ease-out);
  }
  .app.focus {
    grid-template-columns: 0 1fr;
  }
  .app.focus nav {
    visibility: hidden;
    border-right-width: 0;
    transition: visibility 0s 0.3s;
  }

  nav {
    position: relative;
    display: flex;
    flex-direction: column;
    background: var(--panel);
    border-right: 1px solid var(--line);
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }
  /* Scrolls on its own when the window is too short; the embers stay pinned to the bottom of nav */
  nav > .scroll {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 1.4rem;
    padding: 1.15rem 0.75rem 1rem;
    overflow-y: auto;
    overflow-x: hidden;
  }
  /* Embers in the bottom of the sidebar, as bright as the share of running services */
  nav::after {
    content: "";
    position: absolute;
    inset: auto -30% -40% -30%;
    height: 60%;
    background: radial-gradient(closest-side, rgb(255 110 30 / 0.22), transparent);
    opacity: var(--forge);
    transition: opacity 1.5s ease-out;
    pointer-events: none;
  }
  nav > * {
    position: relative;
    z-index: 1;
  }

  .brand {
    display: flex;
    /* Foot of the anvil on the baseline of the name */
    align-items: baseline;
    gap: 0.65rem;
    padding: 0 0.4rem 0.2rem;
    font-family: var(--display);
    font-size: 2.25rem;
    font-weight: 700;
    letter-spacing: 0.01em;
    line-height: 1;
  }
  .brand .version {
    margin-left: -0.3rem;
    font-family: var(--mono, monospace);
    font-size: var(--t-small);
    font-weight: 400;
    letter-spacing: 0;
    color: var(--faint);
  }

  .group {
    display: grid;
    gap: 0.3rem;
  }
  .group p,
  .folders p {
    margin: 0;
    padding: 0 0.6rem;
    font-size: var(--t-small);
    color: var(--faint);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 0.15rem;
  }
  ul button {
    position: relative;
    display: flex;
    align-items: center;
    gap: 0.7rem;
    width: 100%;
    height: 2.2rem;
    padding: 0 0.6rem;
    border: 0;
    border-radius: var(--r-ctl);
    background: none;
    color: var(--muted);
    font-size: var(--t-base);
    font-weight: 520;
    text-align: left;
    transition:
      color 0.15s,
      background 0.2s;
  }
  ul button:hover {
    color: var(--text);
    background: var(--hover-tint);
  }
  /* Active page: a glowing bar slides in from the left edge */
  ul button::before {
    content: "";
    position: absolute;
    left: -0.75rem;
    top: 0.45rem;
    bottom: 0.45rem;
    width: 3px;
    border-radius: 0 3px 3px 0;
    background: var(--glow);
    box-shadow: 0 0 12px 1px var(--ember-shadow);
    transform: scaleY(0);
    transition: transform 0.3s var(--ease-out);
  }
  ul button.active {
    background: var(--face);
    color: var(--text);
    box-shadow: inset 0 1px 0 var(--edge-hi);
  }
  ul button.active::before {
    transform: scaleY(1);
  }
  ul svg {
    width: 1.05rem;
    height: 1.05rem;
    fill: currentColor;
    stroke: currentColor;
    transition: color 0.2s;
  }
  ul button.active svg {
    color: var(--heat-3);
  }
  .badge {
    margin-left: auto;
    min-width: 1.2rem;
    height: 1.2rem;
    padding: 0 0.35rem;
    border-radius: 999px;
    background: var(--glow);
    color: var(--amber-ink);
    font-family: var(--display);
    font-size: 0.75rem;
    font-weight: 700;
    line-height: 1.2rem;
    text-align: center;
    font-variant-numeric: tabular-nums;
    box-shadow: 0 0 10px var(--ember-shadow);
  }

  .foot {
    margin-top: auto;
    display: grid;
    gap: 0.5rem;
  }
  .folders {
    display: grid;
    gap: 0.1rem;
    padding-bottom: 0.5rem;
    border-bottom: 1px solid var(--line);
  }
  .folders p {
    margin-bottom: 0.3rem;
  }
  .folders button,
  .terminal {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    height: 1.8rem;
    padding: 0 0.6rem;
    border: 0;
    border-radius: 7px;
    background: none;
    color: var(--muted);
    font-size: var(--t-base);
    text-align: left;
    transition:
      color 0.15s,
      background 0.15s;
  }
  .folders button:hover,
  .terminal:hover {
    background: var(--face);
    color: var(--text);
  }
  .folders svg,
  .terminal svg {
    flex: none;
    width: 1rem;
    height: 1rem;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .backdrop,
  main {
    grid-column: 2;
    grid-row: 1;
  }
  .backdrop {
    position: relative;
    overflow: hidden;
    background:
      radial-gradient(70rem 26rem at 0% -8rem, rgb(255 120 40 / calc(var(--forge) * 0.07)), transparent 70%),
      var(--chassis);
  }

  main {
    position: relative;
    z-index: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    overflow-y: auto;
    padding: 1.75rem 2rem 1.75rem;
  }
  .view {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 1.25rem;
  }

  /* Services and projects: the bars are slightly see-through so the sparks shine through */
  .view.see-through {
    --face-see-through: color-mix(in srgb, var(--face) 78%, transparent);
  }

  .view > header {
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
    letter-spacing: 0;
    line-height: 1.1;
  }
  header p {
    margin: 0.25rem 0 0;
    font-size: var(--t-base);
    color: var(--muted);
  }

  /* Heat strip under the title: one segment per installed service */
  .heat {
    display: flex;
    gap: 4px;
    margin-top: 0.7rem;
  }
  .heat i {
    --heat: 0;
    transition: --heat 2.4s ease-out;
    width: 2.25rem;
    height: 5px;
    border-radius: 3px;
    background:
      linear-gradient(90deg, var(--heat-2), var(--heat-4)) 0 0 / calc(var(--heat) * 100%) 100% no-repeat,
      var(--led-off);
    box-shadow: 0 0 calc(var(--heat) * 10px) var(--ember-shadow);
  }
  .heat i[data-status="running"] {
    --heat: 1;
    transition-duration: 0.9s;
  }
  .heat i[data-status="starting"],
  .heat i[data-status="stopping"] {
    --heat: 0.5;
    transition-duration: 0.9s;
    animation: flicker 0.9s ease-in-out infinite;
  }
  .heat i[data-status="error"] {
    background: var(--err);
  }
  @keyframes flicker {
    50% {
      opacity: 0.45;
    }
  }

  .rack {
    display: grid;
    gap: 0.55rem;
  }

  /* Servers and tools as separate groups, each with a small label and a hairline */
  .rack-group {
    display: grid;
    gap: 0.6rem;
  }
  .rack-group + .rack-group {
    margin-top: 0.6rem;
  }
  .rack-group h2 {
    display: flex;
    align-items: baseline;
    gap: 0.6rem;
    margin: 0;
    font-family: var(--display);
    font-size: 0.95rem;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--muted);
  }
  .rack-group h2::after {
    content: "";
    flex: 1;
    align-self: center;
    height: 1px;
    background: var(--line);
  }

  .empty,
  .more {
    margin: 0;
    font-size: var(--t-base);
    color: var(--faint);
  }
  /* Last line of the page: the padding of the scrolling main does not hold at the very end */
  .more {
    margin-top: 0.4rem;
    padding-bottom: 1.5rem;
  }
  .more .link {
    margin-left: 0.4rem;
    padding: 0;
    border: 0;
    background: none;
    color: var(--amber);
    font-size: inherit;
  }
  .more .link:hover {
    text-decoration: underline;
  }

  /* Toggle for hidden units */
  .switch {
    align-self: flex-start;
    display: inline-flex;
    align-items: center;
    gap: 0.6rem;
    font-size: var(--t-base);
    color: var(--muted);
    cursor: pointer;
  }
  .switch input {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }
  .track {
    position: relative;
    width: 2.3rem;
    height: 1.3rem;
    border-radius: 999px;
    background: var(--rail);
    border: 1px solid var(--line);
    box-shadow: inset 0 1px 2px var(--edge-lo);
    transition:
      background 0.3s,
      border-color 0.3s;
  }
  .track::after {
    content: "";
    position: absolute;
    top: 50%;
    left: 2px;
    width: 0.95rem;
    height: 0.95rem;
    margin-top: -0.475rem;
    border-radius: 50%;
    background: var(--muted);
    transition:
      transform 0.35s var(--ease-out),
      background 0.3s;
  }
  .switch input:checked + .track {
    background: color-mix(in srgb, var(--heat-3) 22%, var(--rail));
    border-color: color-mix(in srgb, var(--heat-3) 60%, var(--line));
  }
  .switch input:checked + .track::after {
    transform: translateX(1rem);
    background: var(--glow);
  }
  .switch input:focus-visible + .track {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }

  .full {
    flex: 1;
    min-height: 0;
  }

  .drop {
    position: fixed;
    inset: 0.75rem;
    display: grid;
    place-items: center;
    background: var(--overlay);
    backdrop-filter: blur(6px);
    border: 2px dashed var(--heat-3);
    border-radius: 18px;
    text-align: center;
    pointer-events: none;
    box-shadow: inset 0 0 80px -10px var(--ember-shadow);
  }
  .drop strong {
    font-family: var(--display);
    font-size: 2rem;
    font-weight: 700;
  }
  .drop p {
    margin: 0.4rem 0 0;
    color: var(--muted);
    font-size: var(--t-base);
  }

  .toast {
    position: fixed;
    right: 1.25rem;
    bottom: 1.25rem;
    display: flex;
    align-items: flex-start;
    gap: 0.75rem;
    max-width: 28rem;
    padding: 0.8rem 0.75rem 0.8rem 1.1rem;
    overflow: hidden;
    background: color-mix(in srgb, var(--face-hi) 92%, transparent);
    backdrop-filter: blur(10px);
    border: 1px solid var(--line-hi);
    border-radius: 12px;
    font-size: var(--t-base);
    box-shadow: 0 14px 40px -8px var(--shadow);
    user-select: text;
  }
  .toast::before {
    content: "";
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    width: 3px;
    background: var(--err);
  }
  .toast[data-kind="success"]::before {
    background: var(--glow);
  }
  .toast[data-kind="info"]::before {
    background: var(--temper-blue);
  }
  .toast button {
    border: 0;
    background: none;
    color: var(--muted);
    font-size: 1.1rem;
    line-height: 1;
  }
  .toast button:hover {
    color: var(--text);
  }
</style>
