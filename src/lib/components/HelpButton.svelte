<script lang="ts">
  // "?" next to a page title. Opens a side panel with the detailed help of the page (also via F1).
  import { HELP, type HelpPageId } from "$lib/help";
  import { i18n } from "$lib/i18n.svelte";

  let { page, title }: { page: HelpPageId; title: string } = $props();

  const help = $derived(HELP[i18n.lang][page]);
  let dialog = $state<HTMLDialogElement>();

  function open() {
    if (!dialog?.open) dialog?.showModal();
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.key === "F1") {
      e.preventDefault();
      open();
    }
  }

  /** Click on the backdrop (outside the panel) closes */
  function onclick(e: MouseEvent) {
    if (e.target === dialog) dialog?.close();
  }

  /** Splits text at `backticks` into plain and code parts */
  function parts(text: string): { code: boolean; text: string }[] {
    return text.split("`").map((t, i) => ({ code: i % 2 === 1, text: t }));
  }
</script>

<svelte:window {onkeydown} />

{#snippet rich(text: string)}
  {#each parts(text) as part, i (i)}{#if part.code}<code>{part.text}</code>{:else}{part.text}{/if}{/each}
{/snippet}

<button class="help" type="button" title="{i18n.t.help.open} (F1)" aria-label={i18n.t.help.open} onclick={open}>?</button>

<dialog bind:this={dialog} {onclick} aria-labelledby="help-title">
  <div class="panel">
    <header>
      <h2 id="help-title">{i18n.t.help.title(title)}</h2>
      <button class="close" type="button" aria-label={i18n.t.help.close} onclick={() => dialog?.close()}>×</button>
    </header>
    <div class="content">
      <p class="intro">{@render rich(help.intro)}</p>
      {#each help.sections as section (section.heading)}
        <section>
          <h3>{section.heading}</h3>
          {#if section.text}<p>{@render rich(section.text)}</p>{/if}
          {#if section.items}
            <dl>
              {#each section.items as [term, text] (term)}
                <dt>{@render rich(term)}</dt>
                <dd>{@render rich(text)}</dd>
              {/each}
            </dl>
          {/if}
        </section>
      {/each}
    </div>
  </div>
</dialog>

<style>
  .help {
    display: inline-grid;
    place-items: center;
    width: 1.35rem;
    height: 1.35rem;
    margin-left: 0.5rem;
    padding: 0;
    border: 1px solid var(--line-hi);
    border-radius: 50%;
    background: none;
    color: var(--muted);
    font-family: var(--ui);
    transition:
      color 0.15s,
      border-color 0.15s,
      box-shadow 0.2s;
    font-size: var(--t-small);
    font-weight: 600;
    letter-spacing: 0;
    line-height: 1;
    vertical-align: 0.2em;
  }
  .help:hover {
    border-color: var(--heat-3);
    color: var(--heat-3);
    box-shadow: 0 0 10px -2px var(--ember-shadow);
  }

  dialog {
    position: fixed;
    inset: 0 0 0 auto;
    width: min(34rem, 92vw);
    max-width: none;
    height: 100vh;
    max-height: none;
    margin: 0;
    padding: 0;
    border: 0;
    border-left: 1px solid var(--line);
    background: var(--panel);
    color: var(--text);
    box-shadow: -16px 0 48px var(--shadow);
  }
  dialog[open] {
    animation: slide-in 0.32s var(--ease-out);
  }
  dialog::backdrop {
    background: var(--overlay);
    backdrop-filter: blur(3px);
  }
  @keyframes slide-in {
    from {
      transform: translateX(2rem);
      opacity: 0;
    }
  }

  .panel {
    display: flex;
    flex-direction: column;
    height: 100%;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    padding: 1.1rem 1.25rem 0.9rem 1.5rem;
    border-bottom: 1px solid var(--line);
  }
  h2 {
    margin: 0;
    font-family: var(--display);
    font-size: 1.25rem;
    font-weight: 700;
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

  .content {
    flex: 1;
    overflow-y: auto;
    padding: 1rem 1.5rem 2rem;
    font-size: var(--t-base);
    line-height: 1.5;
    user-select: text;
  }
  .intro {
    margin: 0 0 0.5rem;
    color: var(--text);
  }
  section {
    padding-top: 1rem;
  }
  h3 {
    margin: 0 0 0.4rem;
    font-family: var(--display);
    font-size: 0.9375rem;
    font-weight: 600;
    color: var(--amber);
  }
  section p {
    margin: 0 0 0.6rem;
    color: var(--muted);
  }
  dl {
    display: grid;
    gap: 0.55rem;
    margin: 0;
  }
  dt {
    font-weight: 600;
  }
  dd {
    margin: 0.05rem 0 0;
    color: var(--muted);
  }
</style>
