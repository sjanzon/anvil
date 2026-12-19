<script lang="ts">
  // Housing of a service unit: heat core, monogram, name, fields and actions.
  // Used by the services (RackUnit) and by phpMyAdmin (PmaUnit).
  // Stopped units are cold steel; running ones glow from the left edge like heated metal.
  import type { Snippet } from "svelte";
  import type { UnitId } from "$lib/api";
  import { i18n } from "$lib/i18n.svelte";
  import { rig } from "$lib/store.svelte";

  let {
    name,
    status,
    missing = false,
    state,
    title,
    fields,
    actions,
    extra,
    message = null,
    unit,
  }: {
    name: string;
    /** Controls the heat: running = glowing, starting/stopping = kindling, error = red */
    status: "stopped" | "starting" | "running" | "stopping" | "error";
    missing?: boolean;
    state: Snippet;
    /** Replaces the plain name, e.g. with the MariaDB/MySQL switch */
    title?: Snippet;
    fields?: Snippet;
    actions: Snippet;
    /** Shown next to the error message, e.g. a button that fixes it */
    extra?: Snippet;
    message?: string | null;
    /** Enables the hide button for this unit on the services page */
    unit?: UnitId;
  } = $props();

  const ts = $derived(i18n.t.services);
  const concealed = $derived(unit !== undefined && rig.isHidden(unit));

  /** Temper color and monogram per service, so each one is recognizable at a glance */
  const MARKS: Record<string, [mark: string, tint: string]> = {
    apache: ["Ap", "var(--temper-straw)"],
    mariadb: ["Ma", "var(--temper-blue)"],
    mysql: ["My", "var(--temper-blue)"],
    phpmyadmin: ["pma", "var(--temper-peacock)"],
    mailpit: ["Mp", "var(--temper-bronze)"],
  };
  const mark = $derived(MARKS[name.toLowerCase()] ?? [name.slice(0, 2), "var(--temper-violet)"]);
</script>

<article class="unit" data-status={status} class:missing class:concealed style:--tint={mark[1]}>
  <span class="core" aria-hidden="true"></span>

  <div class="face">
    <span class="mark" aria-hidden="true">{mark[0]}</span>

    <div class="head">
      <div class="ident">
        <h3>
          {#if title}{@render title()}{:else}{name}{/if}
          {#if concealed}<span class="tag">{ts.hiddenTag}</span>{/if}
        </h3>
        <p class="state">{@render state()}</p>
      </div>

      <div class="actions">
        {@render actions()}
        {#if unit}
          <button
            class="btn ghost"
            title={concealed ? ts.unhide : ts.hideHint}
            aria-label="{name}: {concealed ? ts.unhide : ts.hide}"
            onclick={() => rig.setHidden(unit, !concealed)}
          >
            <svg viewBox="0 0 20 20" aria-hidden="true">
              <path d="M2.5 10s2.8-5 7.5-5 7.5 5 7.5 5-2.8 5-7.5 5-7.5-5-7.5-5Z" />
              <circle cx="10" cy="10" r="2.3" />
              {#if !concealed}<path d="M3.5 3.5l13 13" />{/if}
            </svg>
          </button>
        {/if}
      </div>
    </div>

    {#if fields && !missing}
      <div class="fields">{@render fields()}</div>
    {/if}
  </div>

  {#if message}
    <div class="message">
      <p role="alert">{message}</p>
      {#if extra}{@render extra()}{/if}
    </div>
  {/if}
</article>

<style>
  .unit {
    container: unit / inline-size;
    /* Cooling down takes its time; heating up (below) is quicker */
    --heat: 0;
    transition: --heat 2.4s ease-out;
    position: relative;
    isolation: isolate;
    display: grid;
    background: var(--face-see-through, var(--face));
    border: 1px solid var(--line);
    border-radius: var(--r-unit);
    overflow: hidden;
    box-shadow:
      inset 0 1px 0 var(--edge-hi),
      0 1px 2px var(--edge-lo);
  }
  .unit[data-status="running"] {
    --heat: 1;
    transition-duration: 0.9s;
    border-color: color-mix(in srgb, var(--heat-3) calc(var(--heat) * 28%), var(--line));
  }
  .unit[data-status="starting"] {
    --heat: 0.45;
    transition-duration: 0.9s;
  }
  .unit[data-status="stopping"] {
    --heat: 0.3;
  }
  .unit[data-status="error"] {
    border-color: color-mix(in srgb, var(--err) 45%, var(--line));
  }

  /* Glow radiating from the hot edge; its strength follows --heat */
  .unit::before {
    content: "";
    position: absolute;
    inset: 0;
    z-index: -1;
    background:
      radial-gradient(45% 150% at 0% 50%, rgb(255 130 40 / 0.2), transparent 70%),
      radial-gradient(14% 80% at 0% 50%, rgb(255 90 30 / 0.22), transparent 80%);
    opacity: var(--heat);
    pointer-events: none;
  }
  :global([data-theme="light"]) .unit::before {
    background:
      radial-gradient(90% 160% at 0% 50%, rgb(245 135 28 / 0.14), transparent 60%),
      radial-gradient(40% 90% at 0% 50%, rgb(239 100 36 / 0.1), transparent 70%);
  }
  .unit[data-status="running"]::before {
    animation: breathe 5s ease-in-out infinite;
  }
  @keyframes breathe {
    50% {
      opacity: calc(var(--heat) * 0.7);
    }
  }

  /* Heat core: the edge of the bar that gets hot first */
  .core {
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    width: 4px;
    background: var(--led-off);
  }
  .core::after {
    content: "";
    position: absolute;
    inset: 0;
    background: linear-gradient(180deg, var(--heat-2), var(--heat-4) 50%, var(--heat-2));
    box-shadow: 0 0 14px 2px var(--ember-shadow);
    opacity: var(--heat);
  }
  .unit[data-status="starting"] .core::after,
  .unit[data-status="stopping"] .core::after {
    opacity: 1;
    background: linear-gradient(180deg, transparent, var(--heat-3) 40%, var(--heat-5) 50%, var(--heat-3) 60%, transparent)
      0 0 / 100% 220%;
    animation: kindle 1.1s linear infinite;
  }
  .unit[data-status="stopping"] .core::after {
    animation-direction: reverse;
  }
  @keyframes kindle {
    from {
      background-position: 0 120%;
    }
    to {
      background-position: 0 -120%;
    }
  }
  .unit[data-status="error"] .core {
    background: var(--err);
    box-shadow: 0 0 12px color-mix(in srgb, var(--err) 60%, transparent);
  }

  /* Two rows: name and actions on top, settings below.
     Everything right of the monogram shares one column, so buttons that
     wrap below the name stay aligned with it. */
  .face {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    grid-template-areas:
      "mark head"
      ".    fields";
    align-items: center;
    gap: 0.75rem 1rem;
    min-height: 4.75rem;
    padding: 0.85rem 1rem 0.85rem 1.25rem;
    min-width: 0;
  }

  /* Monogram in the service's temper color; heats up together with the unit */
  .mark {
    grid-area: mark;
    display: grid;
    place-items: center;
    width: 2.6rem;
    height: 2.6rem;
    border-radius: 11px;
    background: color-mix(in srgb, var(--tint) 13%, var(--rail));
    border: 1px solid color-mix(in srgb, var(--tint) 30%, transparent);
    color: var(--tint);
    font-family: var(--display);
    font-size: 1rem;
    font-weight: 700;
    letter-spacing: -0.01em;
    transition:
      color 0.6s,
      background 0.6s,
      border-color 0.6s,
      box-shadow 0.6s;
  }
  .unit[data-status="running"] .mark {
    background: var(--glow);
    border-color: transparent;
    color: var(--amber-ink);
    box-shadow: 0 0 18px -2px var(--ember-shadow);
  }
  .missing .mark {
    background: none;
    border-style: dashed;
    border-color: var(--line-hi);
    color: var(--faint);
  }

  /* Name and buttons share one row; the buttons only move below the name
     when they really don't fit next to it any more */
  .head {
    grid-area: head;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.75rem 1rem;
    min-width: 0;
  }
  .ident {
    flex: 1 1 9rem;
    min-width: 0;
  }
  h3 {
    margin: 0;
    font-family: var(--display);
    font-size: 1.125rem;
    font-weight: 600;
    letter-spacing: 0.005em;
    line-height: 1.2;
  }
  .state {
    margin: 0.15rem 0 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--t-base);
    color: var(--muted);
  }
  .unit[data-status="running"] .state {
    color: var(--run);
  }
  .state :global(.uptime) {
    margin-left: 0.4rem;
    color: var(--faint);
  }
  .unit[data-status="error"] .state {
    color: var(--err);
  }

  .fields {
    grid-area: fields;
    justify-self: start;
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem 0.9rem;
  }
  .fields :global(.field) {
    display: grid;
    align-content: start;
    gap: 0.25rem;
    font-size: var(--t-small);
    color: var(--faint);
  }
  /* Fixed columns (version, PHP/database, then ports),
     so the same kind of field sits at the same spot in every unit */
  .fields :global(.field:not(.port)) {
    min-width: 7.5rem;
  }
  .fields :global(.field input) {
    height: 1.95rem;
    min-width: 6.5rem;
    padding: 0 0.55rem;
    background: var(--rail);
    border: 1px solid var(--line);
    border-radius: 8px;
    font-family: var(--display);
    font-size: 0.875rem;
    color: var(--text);
    transition: border-color 0.15s;
  }
  .fields :global(.field input:hover:not(:disabled)) {
    border-color: var(--line-hi);
  }
  .fields :global(.field input:focus-visible) {
    outline: none;
    border-color: var(--heat-3);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--heat-3) 22%, transparent);
  }
  .fields :global(.field.port input) {
    min-width: 0;
    width: 4.75rem;
    font-variant-numeric: tabular-nums;
  }
  .fields :global(.field :disabled) {
    color: var(--muted);
  }
  .fields :global(.link) {
    height: 1.95rem;
    padding: 0;
    border: 0;
    background: none;
    color: var(--amber);
    font-size: var(--t-base);
    text-align: left;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem;
  }
  .actions :global(.power) {
    min-width: 5.5rem;
    justify-content: center;
  }

  .actions :global(.ghost) {
    width: 2rem;
    padding: 0;
    justify-content: center;
    border-color: transparent;
    background: none;
    color: var(--faint);
  }
  .actions :global(.ghost:hover:not(:disabled)) {
    color: var(--text);
  }
  .actions :global(.ghost svg) {
    width: 1.05rem;
    height: 1.05rem;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  /* Hidden, but shown via the toggle: faded, so it is clear it normally stays out of sight */
  .concealed {
    opacity: 0.55;
    border-style: dashed;
  }
  .concealed:hover,
  .concealed:focus-within {
    opacity: 0.85;
  }
  .tag {
    margin-left: 0.45rem;
    padding: 0.05rem 0.4rem;
    border: 1px solid var(--line-hi);
    border-radius: 999px;
    font-family: var(--ui);
    font-size: var(--t-small);
    font-weight: 500;
    color: var(--faint);
    vertical-align: 0.1em;
  }

  .missing .ident {
    opacity: 0.8;
  }

  .message {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem 1rem;
    padding: 0.6rem 1rem 0.75rem calc(1.25rem + 2.6rem + 1rem);
    border-top: 1px solid color-mix(in srgb, var(--err) 25%, var(--line));
    background: color-mix(in srgb, var(--err) 6%, transparent);
  }
  .message p {
    flex: 1 1 18rem;
    margin: 0;
    font-size: var(--t-base);
    color: var(--err);
    user-select: text;
  }

  .fields :global(.field.invalid input) {
    border-color: var(--err);
  }
  .fields :global(.field-error) {
    flex-basis: 100%;
    margin: -0.2rem 0 0;
    font-size: var(--t-small);
    color: var(--err);
  }
</style>
