<script lang="ts">
  // Replacement for <select>: the native list can't be styled in WebView2
  // and matches neither the rack look nor the light/dark scheme.
  // Keyboard handling like a WAI-ARIA combobox: arrow keys, Home/End, Enter, Esc.
  import { tick } from "svelte";

  let {
    value,
    options,
    label,
    disabled = false,
    onchange,
  }: {
    value: string | null;
    options: string[];
    label: string;
    disabled?: boolean;
    onchange: (value: string) => void;
  } = $props();

  const id = $props.id();
  const ROW = 28; // Row height in px, used to decide whether to open upwards

  let open = $state(false);
  let active = $state(0);
  let up = $state(false);
  // Position of the list in viewport coordinates. The list lives in the top
  // layer (popover), so cards with overflow: hidden can't clip or cover it.
  let place = $state({ left: 0, width: 0, top: null as number | null, bottom: null as number | null, max: 0 });
  let root: HTMLDivElement | undefined = $state();
  let trigger: HTMLButtonElement | undefined = $state();
  let list: HTMLUListElement | undefined = $state();

  async function show() {
    if (disabled || options.length === 0) return;
    active = Math.max(0, options.indexOf(value ?? ""));
    const rect = root!.getBoundingClientRect();
    const below = window.innerHeight - rect.bottom;
    const needed = Math.min(options.length, 8) * ROW + 12;
    up = below < needed && rect.top > below;
    const room = (up ? rect.top : below) - 12;
    place = {
      left: rect.left,
      width: rect.width,
      top: up ? null : rect.bottom + 4,
      bottom: up ? window.innerHeight - rect.top + 4 : null,
      max: Math.max(ROW + 10, Math.min(8 * ROW + 10, room)),
    };
    open = true;
    await tick();
    list?.showPopover();
    reveal();
  }

  function hide(focus = true) {
    open = false;
    if (focus) trigger?.focus();
  }

  function pick(option: string) {
    hide();
    if (option !== value) onchange(option);
  }

  function reveal() {
    list?.children[active]?.scrollIntoView({ block: "nearest" });
  }

  function onkeydown(e: KeyboardEvent) {
    if (!open) {
      if (["ArrowDown", "ArrowUp", "Enter", " "].includes(e.key)) {
        e.preventDefault();
        show();
      }
      return;
    }
    switch (e.key) {
      case "ArrowDown":
        active = Math.min(options.length - 1, active + 1);
        break;
      case "ArrowUp":
        active = Math.max(0, active - 1);
        break;
      case "Home":
        active = 0;
        break;
      case "End":
        active = options.length - 1;
        break;
      case "Enter":
      case " ":
        pick(options[active]);
        break;
      case "Escape":
        hide();
        break;
      case "Tab":
        open = false;
        return;
      default:
        return;
    }
    e.preventDefault();
    reveal();
  }

  function onWindowPointer(e: PointerEvent) {
    if (open && !root?.contains(e.target as Node)) hide(false);
  }

  // The list is fixed to the viewport: close it when the page scrolls or resizes
  function onWindowScroll(e: Event) {
    if (open && e.target !== list) open = false;
  }
</script>

<svelte:window
  onpointerdown={onWindowPointer}
  onblur={() => (open = false)}
  onresize={() => (open = false)}
  onscrollcapture={onWindowScroll}
/>

<!-- With a single option there's nothing to choose: show the value as text -->
{#if options.length <= 1}
  <span class="static">
    <span class="sr-only">{label}:</span>
    {value ?? "–"}
  </span>
{:else}
<div class="select" class:open bind:this={root}>
  <button
    bind:this={trigger}
    type="button"
    role="combobox"
    aria-label={label}
    aria-haspopup="listbox"
    aria-expanded={open}
    aria-controls="{id}-list"
    aria-activedescendant={open ? `${id}-${active}` : undefined}
    {disabled}
    onclick={() => (open ? hide() : show())}
    {onkeydown}
  >
    <span class="value">{value ?? "–"}</span>
    <svg class="chevron" viewBox="0 0 12 12" aria-hidden="true"><path d="M3 4.5 6 7.5 9 4.5" /></svg>
  </button>

  {#if open}
    <!-- Focus stays on the button; the keyboard is handled there -->
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <ul
      id="{id}-list"
      role="listbox"
      aria-label={label}
      class:up
      popover="manual"
      style:left="{place.left}px"
      style:min-width="{place.width}px"
      style:top={place.top === null ? null : `${place.top}px`}
      style:bottom={place.bottom === null ? null : `${place.bottom}px`}
      style:max-height="{place.max}px"
      bind:this={list}
      onpointerdown={(e) => e.preventDefault()}
    >
      {#each options as option, i (option)}
        <li
          id="{id}-{i}"
          role="option"
          aria-selected={option === value}
          class:active={i === active}
          class:selected={option === value}
          onpointerenter={() => (active = i)}
          onclick={() => pick(option)}
        >
          <svg class="check" viewBox="0 0 12 12" aria-hidden="true"><path d="M2.5 6.2 5 8.6 9.5 3.6" /></svg>
          {option}
        </li>
      {/each}
    </ul>
  {/if}
</div>
{/if}

<style>
  .static {
    display: flex;
    align-items: center;
    height: 1.95rem;
    font-family: var(--display);
    font-size: 0.875rem;
    font-variant-numeric: tabular-nums;
    color: var(--text);
    white-space: nowrap;
  }
  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  .select {
    position: relative;
  }

  button {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    width: 100%;
    min-width: 6.5rem;
    height: 1.95rem;
    padding: 0 0.45rem 0 0.6rem;
    background: var(--rail);
    border: 1px solid var(--line);
    border-radius: 8px;
    font-family: var(--display);
    font-size: 0.875rem;
    font-variant-numeric: tabular-nums;
    color: var(--text);
    text-align: left;
    transition:
      border-color 0.15s,
      box-shadow 0.2s;
  }
  button:hover:not(:disabled) {
    border-color: var(--line-hi);
  }
  .open button {
    border-color: var(--heat-3);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--heat-3) 22%, transparent);
  }
  button:disabled {
    color: var(--muted);
    cursor: default;
  }

  .value {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  svg {
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .chevron {
    width: 0.75rem;
    height: 0.75rem;
    color: var(--muted);
    transition: transform 0.25s var(--ease-out);
  }
  .open .chevron {
    transform: rotate(180deg);
  }
  button:disabled .chevron {
    opacity: 0.5;
  }

  ul {
    position: fixed;
    inset: auto;
    width: max-content;
    height: auto;
    margin: 0;
    color: inherit;
    padding: 4px;
    overflow-y: auto;
    list-style: none;
    background: var(--face-hi);
    border: 1px solid var(--line-hi);
    border-radius: 11px;
    box-shadow:
      inset 0 1px 0 var(--edge-hi),
      0 14px 36px -6px var(--shadow);
    transform-origin: top;
    animation: drop 0.18s var(--ease-out);
  }
  ul.up {
    transform-origin: bottom;
  }
  @keyframes drop {
    from {
      opacity: 0;
      transform: translateY(-4px) scale(0.97);
    }
  }

  li {
    display: flex;
    align-items: center;
    gap: 0.45rem;
    height: 28px;
    padding: 0 0.7rem 0 0.45rem;
    border-radius: 7px;
    font-family: var(--display);
    font-size: 0.875rem;
    font-variant-numeric: tabular-nums;
    color: var(--muted);
    white-space: nowrap;
    cursor: pointer;
  }
  li.active {
    background: color-mix(in srgb, var(--text) 8%, transparent);
    color: var(--text);
  }
  li.selected {
    color: var(--text);
    font-weight: 600;
  }
  .check {
    width: 0.75rem;
    height: 0.75rem;
    color: var(--heat-3);
    visibility: hidden;
  }
  li.selected .check {
    visibility: visible;
  }
</style>
