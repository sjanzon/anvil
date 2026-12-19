<script lang="ts">
  // "?" mark next to a label for longer explanations that would clutter the page.
  // The text sits in `title`, so the app-wide Tooltip shows it on hover and keyboard focus;
  // `data-tip-keep` makes a click show it too. A span instead of a button, so it never
  // becomes the labelled control when it sits inside a <label>.
  let { text }: { text: string } = $props();
</script>

<span
  class="infotip"
  role="button"
  tabindex="0"
  data-tip-keep
  title={text}
  aria-label={text}>?</span
>

<style>
  .infotip {
    display: inline-grid;
    place-items: center;
    width: 1.05rem;
    height: 1.05rem;
    margin-left: 0.35rem;
    border: 1px solid var(--line-hi);
    border-radius: 50%;
    color: var(--faint);
    font-family: var(--ui);
    font-size: 0.6875rem;
    font-weight: 600;
    letter-spacing: 0;
    line-height: 1;
    vertical-align: 0.1em;
    cursor: help;
    user-select: none;
    transition:
      color 0.15s,
      border-color 0.15s,
      box-shadow 0.2s;
  }
  .infotip:hover,
  .infotip:focus-visible {
    border-color: var(--heat-3);
    color: var(--heat-3);
    box-shadow: 0 0 8px -2px var(--ember-shadow);
    outline: none;
  }
</style>
