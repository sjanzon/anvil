<script lang="ts">
  // One CodeMirror view; switching tabs swaps in that tab's state,
  // so every file keeps its own undo history, cursor and scroll position.
  import { onMount } from "svelte";
  import type { EditorView } from "@codemirror/view";
  import { files } from "$lib/files.svelte";

  let host: HTMLDivElement;
  let view = $state<EditorView | null>(null);
  /** Scroll position per tab; the state does not keep it */
  const scroll = new Map<string, number>();

  onMount(() => {
    let destroyed = false;
    import("@codemirror/view").then(({ EditorView }) => {
      if (destroyed) return;
      view = new EditorView({ parent: host });
    });
    files.onReplace = (path) => {
      if (path === files.shown) show(path, true);
    };
    return () => {
      destroyed = true;
      if (files.shown) scroll.set(files.shown, view?.scrollDOM.scrollTop ?? 0);
      files.shown = null;
      files.onReplace = null;
      view?.destroy();
    };
  });

  function show(path: string | null, keepScroll = false) {
    if (!view) return;
    const previous = files.shown;
    if (previous && !keepScroll) scroll.set(previous, view.scrollDOM.scrollTop);
    const state = path ? files.state(path) : undefined;
    files.shown = state ? path : null;
    if (!state) return;
    const top = keepScroll ? view.scrollDOM.scrollTop : (scroll.get(path!) ?? 0);
    view.setState(state);
    const head = state.selection.main.head;
    const line = state.doc.lineAt(head);
    files.cursor = { line: line.number, col: head - line.from + 1 };
    requestAnimationFrame(() => {
      if (!view) return;
      view.scrollDOM.scrollTop = top;
      view.focus();
    });
  }

  $effect(() => {
    const path = files.active;
    if (view && path !== files.shown) show(path);
  });
</script>

<div class="editor" bind:this={host} class:hidden={!files.active}></div>

<style>
  .editor {
    flex: 1;
    min-height: 0;
    min-width: 0;
  }
  .editor.hidden {
    display: none;
  }
  .editor :global(.cm-editor) {
    height: 100%;
  }
</style>
