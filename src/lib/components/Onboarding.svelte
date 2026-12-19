<script lang="ts">
  // Welcome tour: a card in the middle of the window, while a spotlight in the dimmed
  // backdrop points at the navigation entries the current step talks about.
  import { i18n } from "$lib/i18n.svelte";
  import { motion } from "$lib/motion.svelte";
  import { onboarding, TOUR_STEPS } from "$lib/onboarding.svelte";
  import Logo from "./Logo.svelte";
  import { fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";

  const t = $derived(i18n.t.onboarding);
  const current = $derived(TOUR_STEPS[onboarding.step]);
  const last = $derived(onboarding.step === TOUR_STEPS.length - 1);

  let dialog = $state<HTMLDialogElement>();
  let primary = $state<HTMLButtonElement>();
  /** Union of the highlighted navigation entries, null = no spotlight */
  let spot = $state<{ x: number; y: number; w: number; h: number } | null>(null);

  $effect(() => {
    if (!dialog) return;
    if (onboarding.open && !dialog.open) dialog.showModal();
    else if (!onboarding.open && dialog.open) dialog.close();
  });

  // Measure again on every step and when the window changes size
  $effect(() => {
    if (!onboarding.open) return;
    void current;
    measure();
    primary?.focus();
  });

  function measure() {
    const els = current.targets
      .map((id) => document.querySelector<HTMLElement>(`[data-tour="${id}"]`))
      .filter((el): el is HTMLElement => !!el);
    if (!els.length) {
      spot = null;
      return;
    }
    els[0].scrollIntoView({ block: "nearest" });
    const rects = els.map((el) => el.getBoundingClientRect());
    const pad = 4;
    const x = Math.min(...rects.map((r) => r.left)) - pad;
    const y = Math.min(...rects.map((r) => r.top)) - pad;
    spot = {
      x,
      y,
      w: Math.max(...rects.map((r) => r.right)) + pad - x,
      h: Math.max(...rects.map((r) => r.bottom)) + pad - y,
    };
  }

  function onkeydown(e: KeyboardEvent) {
    if (!onboarding.open) return;
    if (e.key === "ArrowRight") {
      e.preventDefault();
      onboarding.next();
    } else if (e.key === "ArrowLeft") {
      e.preventDefault();
      onboarding.back();
    }
  }

  /** Esc closes and counts as seen, like "Skip" */
  function oncancel(e: Event) {
    e.preventDefault();
    onboarding.finish();
  }

  /** Splits text at `backticks` into plain and code parts */
  function parts(value: string): { code: boolean; text: string }[] {
    return value.split("`").map((p, i) => ({ code: i % 2 === 1, text: p }));
  }
</script>

<svelte:window {onkeydown} onresize={() => onboarding.open && measure()} />

{#snippet rich(value: string)}
  {#each parts(value) as part, i (i)}{#if part.code}<code>{part.text}</code>{:else}{part.text}{/if}{/each}
{/snippet}

<!-- live = the visible step; the invisible copies only reserve space (no ids, no animation) -->
{#snippet content(id: string, live: boolean)}
  {@const step = t.steps[id as keyof typeof t.steps]}
  <div class="icon" data-step={id} aria-hidden="true">
    {#if id === "welcome" || id === "done"}
      <Logo size={46} {live} />
    {:else}
      <svg viewBox="0 0 20 20">
        {#if id === "packages"}
          <path d="M10 2.8 16.5 6v8L10 17.2 3.5 14V6L10 2.8Zm0 0V10m0 0 6.5-4M10 10 3.5 6M10 10v7.2" />
        {:else if id === "services"}
          <rect x="3" y="3.5" width="14" height="4" rx="1.2" /><rect x="3" y="8" width="14" height="4" rx="1.2" /><rect x="3" y="12.5" width="14" height="4" rx="1.2" />
        {:else if id === "projects"}
          <path d="M2.8 5.5c0-.8.6-1.5 1.4-1.5h3.6l1.7 2h6.3c.8 0 1.4.7 1.4 1.5v7c0 .8-.6 1.5-1.4 1.5H4.2c-.8 0-1.4-.7-1.4-1.5v-9Z" />
        {:else if id === "folders"}
          <rect x="2.8" y="3.8" width="14.4" height="12.4" rx="1.6" /><path d="m6 8 2.5 2L6 12m4.5 0H14" />
        {:else if id === "help"}
          <circle cx="10" cy="10" r="7.2" /><path d="M7.9 7.8a2.2 2.2 0 1 1 3 2c-.6.3-.9.8-.9 1.4v.4M10 14.2h.01" />
        {:else if id === "config"}
          <path d="M7 5.5 2.8 10 7 14.5M13 5.5l4.2 4.5-4.2 4.5M11.3 4 8.7 16" />
        {:else}
          <path d="M4 5h12M4 9h9M4 13h12M4 17h6" />
        {/if}
      </svg>
    {/if}
  </div>
  <h2 id={live ? "tour-title" : undefined}>{step.title}</h2>
  <p id={live ? "tour-text" : undefined}>{@render rich(step.text)}</p>
  {#if "tools" in step}
    <dl class="tools">
      {#each step.tools as [name, what] (name)}
        <dt>{name}</dt>
        <dd>{what}</dd>
      {/each}
    </dl>
  {/if}
  {#if step.tips.length}
    <ul>
      {#each step.tips as tip (tip)}
        <li>{@render rich(tip)}</li>
      {/each}
    </ul>
  {/if}
{/snippet}

<dialog bind:this={dialog} {oncancel} aria-labelledby="tour-title" aria-describedby="tour-text">
  {#if spot}
    <div
      class="spot"
      aria-hidden="true"
      style:left="{spot.x}px"
      style:top="{spot.y}px"
      style:width="{spot.w}px"
      style:height="{spot.h}px"
    ></div>
  {:else}
    <div class="dim" aria-hidden="true"></div>
  {/if}

  <div class="stage">
    <article class="card">
      <header>
        <span class="label">{t.label}</span>
        <button class="close" type="button" aria-label={t.close} onclick={() => onboarding.finish()}>×</button>
      </header>

      <!-- All steps stacked invisibly in one grid cell: the card always takes the height of
           the longest step, so footer and buttons stay put while clicking through -->
      <div class="slides">
        {#each TOUR_STEPS as s (s.id)}
          <div class="body sizer" aria-hidden="true" inert>{@render content(s.id, false)}</div>
        {/each}
        {#key onboarding.step}
          <div class="body" in:fly={{ x: 14, duration: motion.ms(260), easing: cubicOut }}>
            {@render content(current.id, true)}
          </div>
        {/key}
      </div>

      <footer>
        <!-- One segment per step, like the heat strip on the services page -->
        <div class="progress" role="img" aria-label={t.step(onboarding.step + 1, TOUR_STEPS.length)}>
          {#each TOUR_STEPS as s, i (s.id)}
            <i class:hot={i <= onboarding.step}></i>
          {/each}
        </div>
        <div class="actions">
          {#if !last}
            <button class="link" type="button" onclick={() => onboarding.finish()}>{t.skip}</button>
          {/if}
          {#if onboarding.step > 0}
            <button class="btn" type="button" onclick={() => onboarding.back()}>{t.back}</button>
          {/if}
          <button class="btn primary" type="button" bind:this={primary} onclick={() => onboarding.next()}>
            {last ? t.finish : t.next}
          </button>
        </div>
      </footer>
    </article>
  </div>
</dialog>

<style>
  dialog {
    position: fixed;
    inset: 0;
    width: 100vw;
    max-width: none;
    height: 100vh;
    max-height: none;
    margin: 0;
    padding: 0;
    border: 0;
    background: none;
    color: var(--text);
    overflow: hidden;
  }
  dialog::backdrop {
    background: none;
  }

  .dim {
    position: absolute;
    inset: 0;
    background: var(--overlay);
  }
  /* A hole in the dimmed backdrop, glowing at the edge; glides from step to step */
  .spot {
    position: absolute;
    border-radius: var(--r-ctl);
    box-shadow:
      0 0 0 1.5px var(--heat-3),
      0 0 18px 2px var(--ember-shadow),
      0 0 0 100vmax var(--overlay);
    transition:
      left 0.45s var(--ease-out),
      top 0.45s var(--ease-out),
      width 0.45s var(--ease-out),
      height 0.45s var(--ease-out);
    animation: pulse 2.4s ease-in-out infinite;
    pointer-events: none;
  }
  @keyframes pulse {
    50% {
      box-shadow:
        0 0 0 1.5px var(--heat-4),
        0 0 26px 5px var(--ember-shadow),
        0 0 0 100vmax var(--overlay);
    }
  }

  /* Centered over the content area, right of the navigation */
  .stage {
    position: absolute;
    inset: 0 0 0 14rem;
    display: grid;
    place-items: center;
    padding: 1.5rem;
    pointer-events: none;
  }
  .card {
    position: relative;
    width: min(30rem, 100%);
    max-height: calc(100vh - 3rem);
    /* Only vertical: the step content slides in from the side and must not cause a scrollbar */
    overflow: hidden auto;
    border: 1px solid var(--line-hi);
    border-radius: 16px;
    background: var(--panel);
    box-shadow:
      inset 0 1px 0 var(--edge-hi),
      0 24px 60px -12px var(--shadow);
    pointer-events: auto;
    animation: rise 0.4s var(--ease-out);
  }
  /* Glowing edge across the top, like metal fresh from the fire */
  .card::before {
    content: "";
    position: absolute;
    inset: 0 0 auto;
    height: 3px;
    background: var(--glow);
    box-shadow: 0 0 14px var(--ember-shadow);
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(12px) scale(0.98);
    }
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.9rem 0.9rem 0 1.5rem;
  }
  .label {
    font-size: var(--t-small);
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--faint);
  }
  .close {
    border: 0;
    background: none;
    color: var(--muted);
    font-size: 1.35rem;
    line-height: 1;
  }
  .close:hover {
    color: var(--text);
  }

  .slides {
    display: grid;
  }
  .slides > .body {
    grid-area: 1 / 1;
    padding: 0.6rem 1.5rem 0.5rem;
  }
  .sizer {
    visibility: hidden;
    pointer-events: none;
  }
  .icon {
    display: grid;
    place-items: center;
    width: 3.5rem;
    height: 3.5rem;
    margin-bottom: 1rem;
    border: 1px solid var(--line);
    border-radius: 14px;
    background:
      radial-gradient(circle at 50% 110%, color-mix(in srgb, var(--heat-3) 22%, transparent), transparent 70%),
      var(--face);
    box-shadow: inset 0 1px 0 var(--edge-hi);
  }
  .icon[data-step="welcome"],
  .icon[data-step="done"] {
    width: 4.5rem;
    border: 0;
    background: none;
    box-shadow: none;
    place-items: end start;
  }
  .icon svg {
    width: 1.6rem;
    height: 1.6rem;
    fill: none;
    stroke: var(--heat-3);
    stroke-width: 1.5;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  h2 {
    margin: 0;
    font-family: var(--display);
    font-size: 1.5rem;
    font-weight: 700;
    line-height: 1.15;
  }
  p {
    margin: 0.55rem 0 0;
    font-size: var(--t-name);
    line-height: 1.5;
    color: var(--muted);
  }
  ul {
    display: grid;
    gap: 0.4rem;
    margin: 1rem 0 0;
    padding: 0;
    list-style: none;
  }
  li {
    position: relative;
    padding-left: 1.1rem;
    font-size: var(--t-base);
    line-height: 1.45;
  }
  li::before {
    content: "";
    position: absolute;
    left: 0.1rem;
    top: 0.5em;
    width: 6px;
    height: 6px;
    border-radius: 2px;
    background: var(--glow);
    box-shadow: 0 0 6px var(--ember-shadow);
  }
  /* Welcome: what Anvil brings along, name and a few words each */
  .tools {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: 0.2rem 1rem;
    margin: 0.8rem 0 0;
    font-size: var(--t-base);
    line-height: 1.4;
  }
  .tools dt {
    font-weight: 600;
    color: var(--text);
  }
  .tools dd {
    margin: 0;
    color: var(--muted);
  }
  code {
    padding: 0.05rem 0.3rem;
    border: 1px solid var(--line);
    border-radius: 5px;
    background: var(--rail);
    font-family: var(--mono);
    font-size: 0.85em;
    color: var(--text);
  }

  footer {
    display: grid;
    gap: 1rem;
    padding: 1rem 1.5rem 1.25rem;
  }
  .progress {
    display: flex;
    gap: 4px;
  }
  .progress i {
    flex: 1;
    height: 4px;
    border-radius: 2px;
    background: var(--led-off);
    transition:
      background 0.4s,
      box-shadow 0.4s;
  }
  .progress i.hot {
    background: linear-gradient(90deg, var(--heat-2), var(--heat-4));
    box-shadow: 0 0 8px var(--ember-shadow);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: 0.5rem;
  }
  /* Same width for "Next" and the final button, so "Back" does not shift on the last step */
  .actions .primary {
    min-width: 7.5rem;
    justify-content: center;
  }
  .link {
    margin-right: auto;
    padding: 0;
    border: 0;
    background: none;
    color: var(--muted);
    font-size: var(--t-base);
  }
  .link:hover {
    color: var(--text);
  }
</style>
