<script lang="ts">
  import { PRODUCTS } from "$lib/api";
  import { i18n } from "$lib/i18n.svelte";
  import { packages } from "$lib/packages.svelte";

  // Shown on the services page when the check found newer packages
  let { onOpen }: { onOpen: () => void } = $props();

  const t = $derived(i18n.t.updates);
  const list = $derived(packages.updates);

  function name(id: string): string {
    return PRODUCTS.find((p) => p.id === id)?.name ?? id;
  }
</script>

{#if list.length && !packages.updatesDismissed}
  <aside class="notice">
    <div class="text">
      <strong>{t.title(list.length)}</strong>
      <p>
        {#each list as u, i (`${u.product}-${u.from}`)}
          {#if i > 0}<span class="sep">·</span>{/if}
          <span class="item">{name(u.product)} {u.from} → <b>{u.release.version}</b></span>
        {/each}
      </p>
    </div>
    <button class="btn" onclick={() => (packages.updatesDismissed = true)}>{t.dismiss}</button>
    <button class="btn primary" onclick={onOpen}>{t.open}</button>
  </aside>
{/if}

<style>
  .notice {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    padding: 0.8rem 1rem;
    background:
      radial-gradient(60% 200% at 0% 50%, color-mix(in srgb, var(--heat-3) 14%, transparent), transparent 70%),
      var(--face-see-through, var(--face));
    border: 1px solid color-mix(in srgb, var(--heat-3) 35%, var(--line));
    border-radius: 13px;
  }
  .text {
    flex: 1;
    min-width: 0;
  }
  strong {
    font-size: var(--t-base);
    font-weight: 600;
  }
  p {
    margin: 0.2rem 0 0;
    font-size: var(--t-base);
    color: var(--muted);
    line-height: 1.5;
  }
  .item {
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  b {
    font-weight: 600;
    color: var(--text);
  }
  .sep {
    margin: 0 0.45rem;
    color: var(--faint);
  }
</style>
