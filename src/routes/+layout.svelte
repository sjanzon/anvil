<script lang="ts">
  import "../app.css";
  import Tooltip from "$lib/components/Tooltip.svelte";
  let { children } = $props();
</script>

{@render children()}
<Tooltip />
