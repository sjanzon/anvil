<script lang="ts">
  import { onMount } from "svelte";
  import { api, type Language, type Preferences, type Theme, type TlsStatus } from "$lib/api";
  import { i18n } from "$lib/i18n.svelte";
  import { packages } from "$lib/packages.svelte";
  import { rig } from "$lib/store.svelte";
  import { theme } from "$lib/theme.svelte";
  import { motion } from "$lib/motion.svelte";
  import { onboarding } from "$lib/onboarding.svelte";
  import HelpButton from "./HelpButton.svelte";
  import InfoTip from "./InfoTip.svelte";

  const t = $derived(i18n.t.settings);

  const themes = $derived<{ id: Theme; name: string; hint: string }[]>([
    { id: "system", name: t.system, hint: t.themeSystemHint },
    { id: "light", name: t.themeLight, hint: t.themeLightHint },
    { id: "dark", name: t.themeDark, hint: t.themeDarkHint },
  ]);

  // Language names always in their own language, so they can be found without knowing the other
  const languages = $derived<{ id: Language; name: string }[]>([
    { id: "system", name: t.system },
    { id: "de", name: "Deutsch" },
    { id: "en", name: "English" },
  ]);

  const p = $derived(i18n.t.prefs);

  let prefs = $state<Preferences | null>(null);
  let atLogin = $state(false);
  let tls = $state<TlsStatus | null>(null);
  let trusting = $state(false);

  onMount(() => {
    rig.run(async () => {
      prefs = await api.getPreferences();
      atLogin = await api.launchAtLogin();
      tls = await api.tlsStatus();
    });
  });

  async function setPref<K extends "closeToTray" | "autostartServices" | "https">(key: K, value: boolean) {
    if (!prefs) return;
    const setter = {
      closeToTray: api.setCloseToTray,
      autostartServices: api.setAutostartServices,
      https: api.setHttps,
    }[key];
    const ok = await rig.run(() => setter(value));
    if (ok) prefs[key] = value;
    if (key === "https") await rig.load();
  }

  async function setLogin(value: boolean) {
    await rig.run(() => api.setLaunchAtLogin(value));
    atLogin = await api.launchAtLogin();
  }

  async function trust(on: boolean) {
    trusting = true;
    const ok = await rig.run(() => (on ? api.trustCa() : api.untrustCa()));
    trusting = false;
    tls = await api.tlsStatus();
    if (ok && on && tls.trusted) rig.notify(p.trustedNow, "success");
  }
</script>

<header>
  <div>
    <h1>{t.title}<HelpButton page="settings" title={t.title} /></h1>
  </div>
</header>

<section>
  <div class="label">
    <h2>{t.appearance}</h2>
    <p>{t.appearanceHint}</p>
  </div>

  <div>
  <div class="choices" role="radiogroup" aria-label={t.appearance}>
    {#each themes as option (option.id)}
      <button
        role="radio"
        aria-checked={theme.choice === option.id}
        class:active={theme.choice === option.id}
        onclick={() => rig.run(() => theme.set(option.id))}
      >
        <span class="preview" data-preview={option.id} aria-hidden="true">
          <i></i><i></i><i></i>
        </span>
        <strong>{option.name}</strong>
        <small>{option.hint}</small>
      </button>
    {/each}
  </div>

  <div class="options motion">
    <div class="option">
      <div>
        <strong>{t.animations}</strong>
        <small>{t.animationsHint}</small>
      </div>
      {@render toggle(t.animations, motion.enabled, (v) => rig.run(() => motion.set(v)))}
    </div>
  </div>
  </div>
</section>

<section>
  <div class="label">
    <h2>{t.language}</h2>
    <p>{t.languageHint}</p>
  </div>

  <div>
    <div class="segmented" role="radiogroup" aria-label={t.language}>
      {#each languages as option (option.id)}
        <button
          role="radio"
          aria-checked={i18n.choice === option.id}
          class:active={i18n.choice === option.id}
          lang={option.id === "system" ? undefined : option.id}
          onclick={() => rig.run(() => i18n.set(option.id))}>{option.name}</button
        >
      {/each}
    </div>
    {#if i18n.choice === "system"}
      <p class="note">{t.languageSystemHint}</p>
    {/if}
  </div>
</section>

{#snippet toggle(label: string, value: boolean, onchange: (v: boolean) => void)}
  <div class="segmented" role="radiogroup" aria-label={label}>
    {#each [true, false] as on (on)}
      <button role="radio" aria-checked={value === on} class:active={value === on} onclick={() => onchange(on)}
        >{on ? p.on : p.off}</button
      >
    {/each}
  </div>
{/snippet}

<section>
  <div class="label">
    <h2>{p.window}</h2>
    <p>{p.windowHint}</p>
  </div>
  {#if prefs}
    <div class="options">
      <div class="option">
        <div>
          <strong>{p.closeToTray}</strong>
          <small>{p.closeToTrayHint}</small>
        </div>
        {@render toggle(p.closeToTray, prefs.closeToTray, (v) => setPref("closeToTray", v))}
      </div>
      <div class="option">
        <div><strong>{p.autostartServices}</strong></div>
        {@render toggle(p.autostartServices, prefs.autostartServices, (v) => setPref("autostartServices", v))}
      </div>
      <div class="option">
        <div>
          <strong>{p.launchAtLogin}</strong>
          <small>{p.launchAtLoginHint}</small>
        </div>
        {@render toggle(p.launchAtLogin, atLogin, setLogin)}
      </div>
    </div>
  {/if}
</section>

<section>
  <div class="label">
    <h2>{p.https}<InfoTip text={p.httpsNote} /></h2>
    <p>{p.httpsHint}</p>
  </div>
  {#if prefs}
    <div>
      {@render toggle(p.https, prefs.https, (v) => setPref("https", v))}
      {#if prefs.https && tls}
        <div class="trust" class:ok={tls.trusted}>
          <span>{tls.trusted ? p.trusted : p.untrusted}<InfoTip text={tls.trusted ? p.firefox : p.trustHint} /></span>
          {#if tls.trusted}
            <button class="btn" disabled={trusting} onclick={() => trust(false)}>{p.untrust}</button>
          {:else}
            <button class="btn primary" disabled={trusting} onclick={() => trust(true)}>
              {trusting ? p.trusting : p.trust}
            </button>
          {/if}
        </div>
      {/if}
    </div>
  {/if}
</section>

<section>
  <div class="label">
    <h2>{t.network}<InfoTip text={t.networkNote} /></h2>
    <p>{t.networkHint}</p>
  </div>

  <div>
    <div class="row">
      <div class="segmented" role="radiogroup" aria-label={t.network}>
        {#each [false, true] as off (off)}
          <button
            role="radio"
            aria-checked={packages.offline === off}
            class:active={packages.offline === off}
            onclick={() => rig.run(() => packages.setOffline(off))}>{off ? t.offline : t.online}</button
          >
        {/each}
      </div>
      {#if packages.offline}
        <span class="result">{t.offlineActive}</span>
      {:else}
        <button class="btn" disabled={packages.catalogLoading} onclick={() => packages.loadCatalog(true)}>
          {packages.catalogLoading ? t.checking : t.checkNow}
        </button>
      {/if}
      {#if packages.catalog && !packages.catalogLoading && !packages.offline}
        <span class="result" class:found={packages.updates.length > 0}>
          {packages.updates.length ? t.updatesFound(packages.updates.length) : t.noUpdates}
        </span>
      {/if}
    </div>
  </div>
</section>

<section>
  <div class="label">
    <h2>{t.tour}</h2>
    <p>{t.tourHint}</p>
  </div>
  <div>
    <button class="btn" onclick={() => onboarding.start()}>{t.tourStart}</button>
  </div>
</section>

<style>
  .options.motion {
    margin-top: 1.1rem;
  }
  .options {
    display: grid;
    gap: 0.9rem;
  }
  .option {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1.5rem;
    max-width: 40rem;
  }
  .option strong {
    display: block;
    font-size: var(--t-base);
    font-weight: 500;
  }
  .option small {
    display: block;
    margin-top: 0.1rem;
    font-size: var(--t-small);
    color: var(--muted);
  }
  .trust {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    max-width: 40rem;
    margin-top: 0.9rem;
    padding: 0.55rem 0.6rem 0.55rem 1rem;
    border: 1px solid color-mix(in srgb, var(--heat-3) 30%, var(--line));
    border-radius: 11px;
    background:
      linear-gradient(90deg, color-mix(in srgb, var(--heat-3) 10%, transparent), transparent 60%),
      var(--face);
    box-shadow: inset 3px 0 0 var(--heat-3);
    font-size: var(--t-base);
  }
  .trust.ok {
    border-color: var(--line);
    background: var(--face);
    box-shadow: inset 3px 0 0 var(--temper-blue);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.75rem;
  }
  .result {
    font-size: var(--t-small);
    color: var(--run);
  }
  .result.found {
    color: var(--amber);
  }
  h1 {
    margin: 0;
    font-family: var(--display);
    font-size: var(--t-title);
    font-weight: 700;
    line-height: 1.1;
  }

  section {
    display: grid;
    grid-template-columns: 12rem 1fr;
    gap: 1.5rem;
    padding: 1.25rem 0;
    border-top: 1px solid var(--line);
  }
  h2 {
    margin: 0;
    font-family: var(--display);
    font-size: 1.0625rem;
    font-weight: 600;
  }
  .label p {
    margin: 0.2rem 0 0;
    font-size: var(--t-base);
    color: var(--muted);
  }

  .choices {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;
  }
  .choices button {
    display: grid;
    gap: 0.15rem;
    width: 10.5rem;
    padding: 0.6rem 0.6rem 0.7rem;
    border: 1px solid var(--line);
    border-radius: 13px;
    background: var(--face);
    text-align: left;
    box-shadow: inset 0 1px 0 var(--edge-hi);
    transition:
      border-color 0.2s,
      box-shadow 0.3s,
      transform 0.2s var(--ease-out);
  }
  .choices button:hover {
    border-color: var(--line-hi);
    transform: translateY(-1px);
  }
  .choices button.active {
    border-color: var(--heat-3);
    box-shadow:
      0 0 0 1px var(--heat-3),
      0 6px 22px -8px var(--ember-shadow);
  }
  strong {
    margin-top: 0.45rem;
    font-size: var(--t-base);
    font-weight: 600;
  }
  small {
    font-size: var(--t-small);
    color: var(--muted);
  }

  .segmented {
    display: inline-flex;
    padding: 3px;
    gap: 2px;
    border: 1px solid var(--line);
    border-radius: 11px;
    background: var(--rail);
  }
  .segmented button {
    height: 1.9rem;
    padding: 0 0.9rem;
    border: 0;
    border-radius: 8px;
    background: none;
    color: var(--muted);
    font-size: var(--t-base);
    font-weight: 500;
  }
  .segmented button:hover:not(:disabled) {
    color: var(--text);
  }
  .segmented button:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
  .segmented button.active {
    background: var(--face-hi);
    color: var(--text);
    box-shadow:
      inset 0 1px 0 var(--edge-hi),
      0 1px 2px var(--edge-lo);
  }
  .note {
    margin: 0.5rem 0 0;
    font-size: var(--t-small);
    color: var(--faint);
  }

  /* Miniature service list in the colors of the respective scheme */
  .preview {
    --bg: #0d131c;
    --unit: #172030;
    display: grid;
    gap: 4px;
    padding: 8px;
    height: 4.5rem;
    border-radius: 8px;
    background: var(--bg);
    border: 1px solid rgb(127 127 127 / 0.2);
  }
  .preview[data-preview="light"] {
    --bg: #e9ecf1;
    --unit: #fbfcfd;
  }
  .preview[data-preview="system"] {
    background: linear-gradient(135deg, #e9ecf1 50%, #0d131c 50%);
    --unit: rgb(127 135 155 / 0.45);
  }
  .preview i {
    position: relative;
    overflow: hidden;
    border-radius: 4px;
    background: var(--unit);
  }
  /* Two glowing units, one cold */
  .preview i::before {
    content: "";
    position: absolute;
    inset: 0 auto 0 0;
    width: 3px;
    background: linear-gradient(#e2481c, #ffc04d);
  }
  .preview i:nth-child(1)::after,
  .preview i:nth-child(2)::after {
    content: "";
    position: absolute;
    inset: 0;
    background: radial-gradient(70% 160% at 0% 50%, rgb(255 140 40 / 0.3), transparent);
  }
  .preview i:nth-child(3)::before {
    background: #4a556b;
  }
</style>
