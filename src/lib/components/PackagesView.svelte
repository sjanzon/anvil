<script lang="ts">
  import { onMount } from "svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { slide } from "svelte/transition";
  import { motion } from "$lib/motion.svelte";
  import { api, PRODUCTS, type Product, type Progress, type Release } from "$lib/api";
  import { i18n } from "$lib/i18n.svelte";
  import { formatBytes, packages } from "$lib/packages.svelte";
  import { rig } from "$lib/store.svelte";
  import { branchOf, catalogKey } from "$lib/versions";
  import RuntimeNotice from "./RuntimeNotice.svelte";
  import HelpButton from "./HelpButton.svelte";

  /** One row per version: from the online catalog, installed locally, or both */
  interface Row {
    version: string;
    release: Release | null;
    installed: boolean;
  }

  const t = $derived(i18n.t.packages);

  let expanded = $state<Partial<Record<Product, boolean>>>({});

  /** Search term per package; the search field only appears in the expanded list */
  let queries = $state<Partial<Record<Product, string>>>({});
  // Show/hide older versions, remembered across restarts
  let showOlder = $state(localStorage.getItem("anvil.showOlder") === "1");
  $effect(() => localStorage.setItem("anvil.showOlder", showOlder ? "1" : "0"));

  // Two-step removal instead of a confirmation dialog: first click asks
  let confirmRemove = $state<string | null>(null);
  let confirmTimer: ReturnType<typeof setTimeout> | undefined;

  onMount(() => {
    // Normally already loaded on startup; the backend serves the saved list
    if (!packages.catalog) packages.loadCatalog();
  });

  /** Active search term of a package, only when the list is expanded */
  function needleOf(product: Product): string {
    return expanded[product] ? (queries[product] ?? "").trim().toLowerCase() : "";
  }

  /** Does the row match the search? Multiple words must all occur, e.g. "8.3 vs16". */
  function matches(row: Row, needle: string): boolean {
    const text = `${row.version} ${row.release?.label ?? ""}`.toLowerCase();
    return needle.split(/\s+/).every((word) => text.includes(word));
  }

  /** All rows of a package; when searching also archive versions, unfiltered */
  function rows(product: Product): Row[] {
    const needle = needleOf(product);
    const installed = packages.versionsOf(product);
    const map = new Map<string, Row>();
    for (const release of packages.releasesOf(product)) {
      // Archive versions only on request or when searching; updates and installed versions always
      const wanted =
        release.current || showOlder || needle || installed.includes(release.version) ||
        packages.isUpdate(product, release.version);
      if (!wanted) continue;
      map.set(release.version, { version: release.version, release, installed: installed.includes(release.version) });
    }
    for (const version of installed) {
      if (!map.has(version)) map.set(version, { version, release: null, installed: true });
    }
    return [...map.values()].sort((a, b) => catalogKey(b.version, a.version));
  }

  /** Newest version from the catalog (or the newest local one if offline) */
  function latest(list: Row[]): Row | undefined {
    return list.find((r) => r.release?.current) ?? list[0];
  }

  /** How many branches are shown collapsed. PHP projects rarely run on the very newest branch. */
  const BRANCHES: Partial<Record<Product, number>> = { php: 3, postgresql: 3, node: 3 };

  /** Newest version of each of the newest branches, e.g. 8.5.1, 8.4.16, 8.3.29 */
  function branchHeads(product: Product, list: Row[]): Set<Row> {
    const heads = new Map<string, Row>();
    // list is sorted newest first, so the first row of a branch is its newest version
    for (const row of list) {
      if (!row.release?.current) continue;
      const branch = branchOf(row.version, product);
      if (!heads.has(branch)) heads.set(branch, row);
    }
    return new Set([...heads.values()].slice(0, BRANCHES[product] ?? 1));
  }

  /** Newest long-term release, e.g. MySQL 8.4 next to the newest Innovation release */
  function latestLts(list: Row[]): Row | undefined {
    return list.find((r) => r.release?.current && r.release.label === "LTS");
  }

  /** Collapsed: the newest version(s), the newest LTS, everything installed and everything in progress */
  function collapsed(product: Product, list: Row[]): Row[] {
    const top = latest(list);
    const lts = latestLts(list);
    const heads = branchHeads(product, list);
    return list.filter((r) => {
      const p = packages.progressFor(product, r.version);
      return (
        r === top || r === lts || heads.has(r) || r.installed || packages.isUpdate(product, r.version) || active(p) ||
        p?.phase === "failed"
      );
    });
  }

  function toggle(product: Product) {
    expanded[product] = !expanded[product];
    if (!expanded[product]) delete queries[product];
  }

  /** Is this version running right now? Removing then stops the service first. */
  function running(product: Product, version: string): boolean {
    return rig.services.some(
      (s) =>
        (s.status === "running" || s.status === "starting") &&
        (product === "php" ? s.php?.version === version : s.id === product && s.version === version),
    );
  }

  function askRemove(product: Product, version: string) {
    const key = `${product}-${version}`;
    if (confirmRemove === key) {
      confirmRemove = null;
      packages.remove(product, version);
      return;
    }
    confirmRemove = key;
    clearTimeout(confirmTimer);
    confirmTimer = setTimeout(() => (confirmRemove = null), 4000);
  }

  function phaseText(p: Progress): string {
    const pct = p.total ? Math.floor((p.done / p.total) * 100) : null;
    switch (p.phase) {
      case "downloading":
        return pct !== null ? t.downloading(pct) : t.downloadingBytes(formatBytes(p.done));
      case "verifying":
        return t.verifying;
      case "extracting":
        return pct !== null ? t.extracting(pct) : t.extractingUnknown;
      case "done":
        return t.installed;
      case "failed":
        return t.failed;
    }
  }

  function share(p: Progress): number {
    if (p.phase === "verifying" || p.phase === "done") return 1;
    return p.total ? Math.min(1, p.done / p.total) : 0;
  }

  function formatDate(seconds: number): string {
    return new Date(seconds * 1000).toLocaleString(i18n.lang, { dateStyle: "medium", timeStyle: "short" });
  }

  function active(p: Progress | undefined): boolean {
    return !!p && (p.phase === "downloading" || p.phase === "verifying" || p.phase === "extracting");
  }
</script>

<header class="head">
  <div>
    <h1>{t.title}<HelpButton page="packages" title={t.title} /></h1>
  </div>
  <div class="head-actions">
    <label class="older" title={t.showOlderHint}>
      <input type="checkbox" bind:checked={showOlder} />
      {t.showOlder}
    </label>
    <button class="btn" onclick={() => rig.run(() => api.openFolder("install"))}>{t.openInstall}</button>
    {#if packages.catalog?.fetchedAt}
      <span class="as-of" title={t.asOfHint}>{t.asOf(formatDate(packages.catalog.fetchedAt))}</span>
    {/if}
    <button
      class="btn"
      disabled={packages.catalogLoading || packages.offline}
      title={packages.offline ? t.offlineBlocked : undefined}
      onclick={() => packages.loadCatalog(true)}
    >
      {packages.catalogLoading ? t.loading : t.refresh}
    </button>
  </div>
</header>

<div class="scroll">
  <RuntimeNotice />

  {#if packages.offline}
    <aside class="sources offline">
      <strong>{t.offline}</strong>
      <p>{t.offlineHint}</p>
    </aside>
  {:else if packages.catalog?.errors.length}
    <aside class="sources">
      <strong>{packages.catalog.offline ? t.noConnection : t.sourcesFailed}</strong>
      {#each packages.catalog.errors as error}<p>{error}</p>{/each}
    </aside>
  {/if}

  {#if packages.fileJobs.length}
    <section class="jobs" aria-label={t.fileJobs}>
      {#each packages.fileJobs as job (job.id)}
        <div class="job">
          <span class="name" title={job.id}>{job.id}</span>
          {#if job.phase === "failed"}
            <span class="err" title={job.message ?? ""}>{job.message}</span>
          {:else}
            <span class="what">
              {#if job.product}{PRODUCTS.find((p) => p.id === job.product)?.name} {job.version}{/if}
            </span>
            <span class="bar"><i style:transform="scaleX({share(job)})"></i></span>
            <span class="status">{phaseText(job)}</span>
          {/if}
          {#if !active(job)}
            <button class="btn" onclick={() => packages.dismiss(job.id)}>{t.dismiss}</button>
          {/if}
        </div>
      {/each}
    </section>
  {/if}

  <div class="tiles">
    {#each PRODUCTS as product (product.id)}
      {@const list = rows(product.id)}
      {@const short = collapsed(product.id, list)}
      {@const open = !!expanded[product.id]}
      {@const needle = needleOf(product.id)}
      {@const shown = open ? (needle ? list.filter((r) => matches(r, needle)) : list) : short}
      {@const installed = packages.versionsOf(product.id)}
      {@const more = list.length - short.length}

      <section class="tile" class:open>
        <header>
          <div class="title">
            <h2>
              {product.name}
              <button
                class="home"
                title={t.homepage(product.name)}
                aria-label={t.homepage(product.name)}
                onclick={() => openUrl(product.homepage)}
              >
                <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M5 2.5H3a1 1 0 0 0-1 1V9a1 1 0 0 0 1 1h5.5a1 1 0 0 0 1-1V7M7 2h3v3M10 2 5.5 6.5" /></svg>
              </button>
              <button type="button" class="info" data-tip-keep aria-label={t.hints[product.id]} title={t.hints[product.id]}>
                <svg viewBox="0 0 12 12" aria-hidden="true"><circle cx="6" cy="6" r="4.75" /><path d="M6 5.4v2.9M6 3.7v.05" /></svg>
              </button>
            </h2>
          </div>
          {#if installed.length}
            <span class="installed">{t.installedList(installed.join(", "))}</span>
          {/if}
          {#if open || more > 0}
            <button class="more" aria-expanded={open} onclick={() => toggle(product.id)}>
              {open ? t.showLess : t.moreVersions(more)}
              <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M3 4.5 6 7.5 9 4.5" /></svg>
            </button>
          {/if}
        </header>

        {#if open}
          <div class="search" transition:slide={{ duration: motion.ms(160) }}>
            <input
              type="search"
              placeholder={t.search}
              aria-label={`${t.searchLabel}: ${product.name}`}
              bind:value={queries[product.id]}
            />
          </div>
        {/if}

        {#if list.length === 0}
          <p class="empty">
            {packages.catalogLoading ? t.querying : t.noVersion}
          </p>
        {:else if shown.length === 0}
          <p class="empty">{t.noMatch((queries[product.id] ?? "").trim())}</p>
        {:else}
          <ul>
            {#each shown as row (row.version)}
              {@const progress = packages.progressFor(product.id, row.version)}
              {@const removeKey = `${product.id}-${row.version}`}
              <li transition:slide={{ duration: motion.ms(160) }} class:row-old={row.release && !row.release.current}>
                <span class="version">{row.version}</span>
                <span class="tags">
                  {#if row === latest(list) && row.release?.current}<span class="tag new">{t.tagLatest}</span>{/if}
                  {#if row.release && !row.release.current}
                    <span class="tag old" title={row.release.sha256 || row.release.sha256Url ? t.outdatedHint : `${t.outdatedHint} ${t.noChecksum}`}
                      >{t.tagOutdated}</span
                    >
                  {/if}
                  {#if packages.isUpdate(product.id, row.version)}<span class="tag new">{t.tagUpdate}</span>{/if}
                  {#if row.release?.label}<span class="tag">{row.release.label}</span>{/if}
                  {#if !row.release}<span class="tag">{t.tagLocal}</span>{/if}
                </span>
                <span class="size">{formatBytes(row.release?.size)}</span>

                <span class="action">
                  {#if active(progress)}
                    <span class="bar"><i style:transform="scaleX({share(progress!)})"></i></span>
                    <span class="status">{phaseText(progress!)}</span>
                  {:else if progress?.phase === "failed" && !row.installed}
                    <span class="failed">{t.failed}</span>
                    {#if row.release}
                      <button
                        class="btn"
                        disabled={packages.offline}
                        title={packages.offline ? t.offlineBlocked : undefined}
                        onclick={() => packages.install(row.release!)}>{t.retry}</button
                      >
                    {/if}
                  {:else if row.installed}
                    <span class="here">{t.installed}</span>
                    <button
                      class="btn"
                      class:danger={confirmRemove === removeKey}
                      onclick={() => askRemove(product.id, row.version)}
                    >
                      {confirmRemove === removeKey
                        ? running(product.id, row.version)
                          ? t.confirmRemoveRunning
                          : t.confirmRemove
                        : t.remove}
                    </button>
                  {:else if row.release}
                    <button
                      class="btn primary"
                      disabled={packages.offline}
                      title={packages.offline ? t.offlineBlocked : undefined}
                      onclick={() => packages.install(row.release!)}>{t.install}</button
                    >
                  {/if}
                </span>

                {#if progress?.phase === "failed" && !row.installed && progress.message}
                  <p class="failure" role="alert">{progress.message}</p>
                {/if}
              </li>
            {/each}
          </ul>
        {/if}

      </section>
    {/each}
  </div>
</div>

<style>
  .head {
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
    align-items: center;
    gap: 0.4rem;
  }
  .search {
    padding: 0.35rem 0.75rem 0.4rem 1rem;
  }
  .search input {
    width: 100%;
    max-width: 16rem;
    height: 2rem;
    padding: 0 0.6rem;
    background: var(--rail);
    border: 1px solid var(--line);
    border-radius: 8px;
    font-size: var(--t-base);
  }
  .older {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
    margin: 0 0.4rem 0 0.2rem;
    font-size: var(--t-base);
    color: var(--muted);
    white-space: nowrap;
    cursor: pointer;
  }
  .as-of {
    margin: 0 0.2rem;
    font-size: var(--t-base);
    color: var(--muted);
    white-space: nowrap;
  }
  .older input {
    accent-color: var(--heat-3);
    margin: 0;
  }

  .scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: grid;
    align-content: start;
    gap: 0.9rem;
    padding-right: 0.25rem;
  }

  .sources {
    padding: 0.7rem 1rem;
    border: 1px solid color-mix(in srgb, var(--err) 35%, transparent);
    border-radius: 11px;
    font-size: var(--t-base);
  }
  .sources.offline {
    border-color: var(--line);
    box-shadow: inset 3px 0 0 var(--temper-blue);
  }
  .sources p {
    margin: 0.2rem 0 0;
    color: var(--muted);
  }

  /* Running installations from drag & drop / install folder */
  .jobs {
    display: grid;
    gap: 0.3rem;
  }
  .job {
    display: flex;
    align-items: center;
    gap: 0.9rem;
    padding: 0.5rem 0.75rem 0.5rem 1rem;
    background: var(--face);
    border: 1px solid var(--line);
    border-radius: 11px;
    font-size: var(--t-base);
  }
  .job .name {
    flex: 1;
    min-width: 0;
    font-family: var(--mono);
    font-size: 0.75rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .job .what {
    color: var(--muted);
  }
  .job .err {
    flex: 2;
  }

  /* Tiles stacked vertically, each only as tall as needed when collapsed */
  .tiles {
    display: grid;
    gap: 0.6rem;
  }
  .tile {
    display: flex;
    flex-direction: column;
    background: var(--face);
    border: 1px solid var(--line);
    border-radius: var(--r-unit);
    box-shadow: inset 0 1px 0 var(--edge-hi);
    overflow: hidden;
    transition: border-color 0.3s;
  }
  .tile.open {
    border-color: var(--line-hi);
  }
  .tile header {
    display: flex;
    align-items: center;
    gap: 1rem;
    padding: 0.75rem 0.75rem 0.3rem 1.1rem;
  }
  .title {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: baseline;
    gap: 0.75rem;
  }
  h2 {
    margin: 0;
    font-family: var(--display);
    font-size: 1.125rem;
    font-weight: 600;
  }
  /* Small external link to the project's website, right after the name */
  .home {
    display: inline-grid;
    place-items: center;
    width: 1.375rem;
    height: 1.375rem;
    margin-left: 0.2rem;
    padding: 0;
    vertical-align: -0.15rem;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--faint);
    transition: color 0.15s, background 0.15s;
  }
  .home:hover,
  .home:focus-visible {
    color: var(--amber);
    background: var(--face-hi);
  }
  /* Info mark: the package's hint text only shows as a tooltip */
  .info {
    display: inline-grid;
    place-items: center;
    width: 1.375rem;
    height: 1.375rem;
    padding: 0;
    vertical-align: -0.15rem;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--faint);
    cursor: help;
    transition: color 0.15s, background 0.15s;
  }
  .info:hover,
  .info:focus-visible {
    color: var(--text);
    background: var(--face-hi);
  }
  .info svg,
  .home svg {
    width: 0.8125rem;
    height: 0.8125rem;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .empty {
    margin: 0;
    padding: 0.6rem 1rem 0.9rem;
    font-size: var(--t-base);
    color: var(--faint);
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0 0 0.35rem;
  }
  li {
    display: grid;
    grid-template-columns: 5.25rem 1fr auto auto;
    align-items: center;
    gap: 0.75rem;
    min-height: 2.75rem;
    padding: 0.3rem 0.75rem 0.3rem 1.1rem;
    font-size: var(--t-base);
    transition: background 0.15s;
  }
  li:hover {
    background: var(--hover-tint);
  }
  .tile.open li + li {
    border-top: 1px solid var(--line);
  }
  .version {
    font-family: var(--display);
    font-size: 0.9375rem;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .tags {
    display: flex;
    gap: 0.35rem;
    min-width: 0;
    overflow: hidden;
  }
  .tag {
    flex: none;
    padding: 0.1rem 0.5rem;
    border-radius: 999px;
    background: var(--rail);
    font-size: var(--t-small);
    color: var(--muted);
    white-space: nowrap;
  }
  .tag.new {
    color: var(--amber);
    background: color-mix(in srgb, var(--heat-3) 13%, transparent);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--heat-3) 30%, transparent);
  }
  .tag.old {
    color: var(--faint);
    background: none;
    border: 1px dashed var(--line);
  }
  .row-old .version {
    color: var(--muted);
    font-weight: 500;
  }
  .size {
    color: var(--faint);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .action {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 0.6rem;
    min-width: 7.5rem;
  }
  .here {
    color: var(--run);
    font-weight: 500;
  }

  .installed {
    flex: none;
    max-width: 14rem;
    font-size: var(--t-small);
    color: var(--run);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .more {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
    flex: none;
    height: 1.75rem;
    padding: 0 0.5rem;
    border: 0;
    border-radius: 7px;
    background: none;
    color: var(--muted);
    font-size: var(--t-small);
    font-weight: 500;
  }
  .more:hover {
    color: var(--text);
    background: var(--face-hi);
  }
  .more svg {
    width: 0.75rem;
    height: 0.75rem;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
    stroke-linecap: round;
    stroke-linejoin: round;
    transition: transform 0.16s;
  }
  .more[aria-expanded="true"] svg {
    transform: rotate(180deg);
  }

  /* Progress: molten metal filling a mould, with a shimmer running over it */
  .bar {
    width: 6.5rem;
    height: 6px;
    border-radius: 3px;
    background: var(--rail);
    box-shadow: inset 0 1px 2px var(--edge-lo);
    overflow: hidden;
  }
  .bar i {
    display: block;
    height: 100%;
    background:
      linear-gradient(90deg, transparent 30%, rgb(255 255 255 / 0.55) 50%, transparent 70%) 0 0 / 200% 100%,
      var(--glow);
    box-shadow: 0 0 8px var(--ember-shadow);
    transform-origin: left;
    transition: transform 0.2s linear;
    animation: shimmer 1.4s linear infinite;
  }
  @keyframes shimmer {
    from {
      background-position: 150% 0, 0 0;
    }
    to {
      background-position: -50% 0, 0 0;
    }
  }
  .status {
    min-width: 5.5rem;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .err {
    color: var(--err);
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .failed {
    color: var(--err);
    font-weight: 500;
  }
  /* Full error message below the version row, spanning all columns */
  .failure {
    grid-column: 1 / -1;
    margin: 0 0 0.35rem;
    padding: 0.45rem 0.65rem;
    border-left: 2px solid var(--err);
    border-radius: 0 4px 4px 0;
    background: color-mix(in srgb, var(--err) 8%, transparent);
    color: var(--text);
    font-size: var(--t-small);
    line-height: 1.5;
    overflow-wrap: anywhere;
    user-select: text;
  }
  .btn.danger {
    border-color: var(--err);
    background: color-mix(in srgb, var(--err) 12%, transparent);
    color: var(--err);
    font-weight: 600;
  }
  .btn.danger:hover {
    background: color-mix(in srgb, var(--err) 20%, transparent);
  }
</style>
