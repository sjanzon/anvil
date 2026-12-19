<script lang="ts">
  import { i18n } from "$lib/i18n.svelte";
  import { packages } from "$lib/packages.svelte";

  // Compact with a link on the services page, detailed on the packages page
  let { compact = false, onOpen }: { compact?: boolean; onOpen?: () => void } = $props();

  const rt = $derived(packages.runtime);
  const t = $derived(i18n.t.runtime);
</script>

{#if rt && (!rt.ok || rt.installing || (rt.message && !compact))}
  <aside class="notice" class:busy={rt.installing} class:ok={rt.ok && !rt.installing}>
    <div class="text">
      {#if rt.installing}
        <strong>{t.installing}</strong>
        <p>{t.confirmUac}</p>
      {:else if rt.ok}
        <strong>{rt.message}</strong>
      {:else}
        <strong>
          {rt.installed ? t.tooOld : t.missing}
        </strong>
        <p>
          {#if rt.installed}{t.installedNeeds(rt.installed, rt.required ?? "")}
          {:else}{t.needs(rt.required ?? "")}{/if}
          {#if !compact && rt.requiredBy.length}{t.requiredBy(rt.requiredBy.join(", "))}{/if}
          {t.withoutIt}
        </p>
        {#if rt.message}<p class="error">{rt.message}</p>{/if}
      {/if}
    </div>

    {#if !rt.ok && !rt.installing}
      {#if compact && onOpen}
        <button class="btn" onclick={onOpen}>{t.details}</button>
      {/if}
      <button
        class="btn primary"
        disabled={packages.offline}
        title={packages.offline ? i18n.t.packages.offlineBlocked : undefined}
        onclick={() => packages.installRuntime()}>{t.install}</button
      >
    {/if}
  </aside>
{/if}

<style>
  .notice {
    display: flex;
    align-items: center;
    gap: 1rem;
    padding: 0.8rem 1rem;
    background:
      radial-gradient(60% 200% at 0% 50%, color-mix(in srgb, var(--heat-3) 14%, transparent), transparent 70%),
      var(--face-see-through, var(--face));
    border: 1px solid color-mix(in srgb, var(--heat-3) 35%, var(--line));
    border-radius: 13px;
  }
  .notice.ok {
    background: var(--face-see-through, var(--face));
    border-color: var(--line);
    box-shadow: inset 3px 0 0 var(--temper-blue);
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
  .error {
    color: var(--err);
  }
  .busy strong::before {
    content: "";
    display: inline-block;
    width: 8px;
    height: 8px;
    margin-right: 0.5rem;
    border-radius: 50%;
    background: var(--heat-3);
    box-shadow: 0 0 8px var(--ember-shadow);
    animation: blink 0.9s ease-in-out infinite;
  }
  @keyframes blink {
    50% {
      opacity: 0.25;
    }
  }
</style>
