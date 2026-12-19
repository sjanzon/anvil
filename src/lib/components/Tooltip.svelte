<script lang="ts">
  // Replaces the browser's native tooltips app-wide with one in the app's design.
  // Every element with a `title` keeps it in the markup; while the pointer or focus is on it,
  // the title is lifted off (so the native tooltip stays hidden) and shown here instead.
  // Elements with `data-tip-keep` (info marks) show their tooltip on click instead of hiding it.
  import { onMount, tick } from "svelte";

  const DELAY = 450;
  /** Once a tooltip was visible, the next one follows right away, like native tooltips */
  const GRACE = 300;
  const GAP = 8;
  const MARGIN = 8;

  let text = $state("");
  let visible = $state(false);
  let below = $state(true);
  let x = $state(0);
  let y = $state(0);
  let bubble = $state<HTMLDivElement>();

  let anchor: HTMLElement | null = null;
  let showTimer: ReturnType<typeof setTimeout> | undefined;
  let lastHidden = 0;

  /** Give the title back so the markup (and Svelte) stays as it was */
  function release() {
    clearTimeout(showTimer);
    if (anchor) {
      const title = anchor.dataset.tip;
      if (title !== undefined && !anchor.hasAttribute("title")) anchor.setAttribute("title", title);
      delete anchor.dataset.tip;
      anchor.removeAttribute("aria-describedby");
    }
    anchor = null;
    if (visible) lastHidden = Date.now();
    visible = false;
  }

  function grab(el: HTMLElement, immediate: boolean) {
    if (el === anchor) {
      // Already waiting for the delay: a click or keyboard focus shows it right away
      if (immediate && !visible) {
        clearTimeout(showTimer);
        show(el, el.dataset.tip ?? "");
      }
      return;
    }
    release();
    const title = el.getAttribute("title");
    if (!title?.trim()) return;
    anchor = el;
    el.dataset.tip = title;
    el.removeAttribute("title");
    const wait = immediate || Date.now() - lastHidden < GRACE ? 0 : DELAY;
    showTimer = setTimeout(() => show(el, title), wait);
  }

  async function show(el: HTMLElement, title: string) {
    if (anchor !== el || !el.isConnected) return;
    text = title;
    visible = true;
    el.setAttribute("aria-describedby", "app-tooltip");
    await tick();
    place(el);
  }

  /** Centered below the element, above it if there is no room; always inside the window */
  function place(el: HTMLElement) {
    if (!bubble) return;
    const r = el.getBoundingClientRect();
    const w = bubble.offsetWidth;
    const h = bubble.offsetHeight;
    below = r.bottom + GAP + h <= window.innerHeight - MARGIN || r.top - GAP - h < MARGIN;
    x = Math.round(Math.min(Math.max(r.left + r.width / 2 - w / 2, MARGIN), window.innerWidth - w - MARGIN));
    y = Math.round(below ? r.bottom + GAP : r.top - GAP - h);
  }

  function target(e: Event): HTMLElement | null {
    const el = e.target instanceof Element ? e.target.closest<HTMLElement>("[title], [data-tip]") : null;
    return el;
  }

  onMount(() => {
    const over = (e: PointerEvent) => {
      if (e.pointerType === "touch") return;
      const el = target(e);
      if (el) grab(el, false);
      else if (anchor && !anchor.contains(e.target as Node)) release();
    };
    const out = (e: PointerEvent) => {
      if (anchor && !anchor.contains(e.relatedTarget as Node)) release();
    };
    const focusIn = (e: FocusEvent) => {
      // Only for keyboard focus; a click shouldn't pop up the tooltip
      const el = target(e);
      if (el && (e.target as Element).matches(":focus-visible")) grab(el, true);
    };
    const focusOut = (e: FocusEvent) => {
      // Also fires when Svelte removes the focused element while updating the DOM,
      // where changing state is not allowed: release afterwards
      const el = anchor;
      if (el && !el.contains(e.relatedTarget as Node)) queueMicrotask(() => anchor === el && release());
    };
    const down = (e: PointerEvent) => {
      const el = e.target instanceof Element ? e.target.closest<HTMLElement>("[data-tip-keep]") : null;
      if (el) grab(el, true);
      else release();
    };
    const key = (e: KeyboardEvent) => e.key === "Escape" && release();

    document.addEventListener("pointerover", over);
    document.addEventListener("pointerout", out);
    document.addEventListener("pointerdown", down, true);
    document.addEventListener("focusin", focusIn);
    document.addEventListener("focusout", focusOut);
    document.addEventListener("keydown", key);
    window.addEventListener("scroll", release, true);
    window.addEventListener("blur", release);
    window.addEventListener("resize", release);
    return () => {
      release();
      document.removeEventListener("pointerover", over);
      document.removeEventListener("pointerout", out);
      document.removeEventListener("pointerdown", down, true);
      document.removeEventListener("focusin", focusIn);
      document.removeEventListener("focusout", focusOut);
      document.removeEventListener("keydown", key);
      window.removeEventListener("scroll", release, true);
      window.removeEventListener("blur", release);
      window.removeEventListener("resize", release);
    };
  });
</script>

<div
  bind:this={bubble}
  id="app-tooltip"
  class="tip"
  class:visible
  class:above={!below}
  role="tooltip"
  style:transform="translate({x}px, {y}px)"
>
  {text}
</div>

<style>
  /* A small slip of steel with a glowing edge, like the cards it belongs to */
  .tip {
    position: fixed;
    top: 0;
    left: 0;
    z-index: 1000;
    max-width: 22rem;
    padding: 0.45rem 0.7rem 0.5rem;
    background: var(--face-hi);
    border: 1px solid var(--line-hi);
    border-radius: 8px;
    box-shadow:
      inset 0 1px 0 var(--edge-hi),
      0 10px 28px -6px var(--shadow);
    color: var(--text);
    font-family: var(--ui);
    font-size: var(--t-small);
    font-weight: 450;
    line-height: 1.45;
    white-space: pre-line;
    /* No single word left alone on the last line */
    text-wrap: pretty;
    overflow-wrap: break-word;
    pointer-events: none;
    opacity: 0;
    visibility: hidden;
  }
  .tip::before {
    content: "";
    position: absolute;
    left: 0.7rem;
    right: 0.7rem;
    top: -1px;
    height: 1px;
    background: var(--glow);
    opacity: 0.7;
  }
  .tip.above::before {
    top: auto;
    bottom: -1px;
  }
  .tip.visible {
    visibility: visible;
    animation: tip-in 0.16s var(--ease-out) both;
  }
  @keyframes tip-in {
    from {
      opacity: 0;
      translate: 0 -3px;
    }
    to {
      opacity: 1;
      translate: 0 0;
    }
  }
  .tip.above.visible {
    animation-name: tip-in-above;
  }
  @keyframes tip-in-above {
    from {
      opacity: 0;
      translate: 0 3px;
    }
    to {
      opacity: 1;
      translate: 0 0;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .tip.visible,
    .tip.above.visible {
      animation: none;
      opacity: 1;
    }
  }
</style>
