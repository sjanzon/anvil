<script lang="ts">
  /**
   * Sparks drifting up from the bottom of the content area, the same as on the
   * generated www/index.php. Sits behind the views; the forge glow at the bottom
   * gets brighter with the share of running services (--forge on .app).
   */
  // [left %, duration s, delay s, size px]
  const SPARKS: [number, number, number, number][] = [
    [5, 11, 0, 3], [12, 8, 2.5, 2], [19, 13, 5, 3], [26, 9, 1, 2], [33, 12, 6.5, 3],
    [41, 10, 3.2, 2], [48, 14, 8, 3], [55, 9, 4.4, 2], [62, 12, 1.8, 3], [69, 10, 7, 2],
    [76, 13, 2.2, 3], [83, 9, 5.6, 2], [90, 11, 3.8, 3], [96, 10, 0.6, 2],
  ];
</script>

<div class="embers" aria-hidden="true">
  {#each SPARKS as [x, d, delay, size]}
    <i
      style:--x="{x}%"
      style:--d="{d}s"
      style:--delay="{delay}s"
      style:--s="{size}px"
      style:--drift="{x % 2 ? '-' : ''}{1 + (x % 3)}rem"
    ></i>
  {/each}
</div>

<style>
  .embers {
    position: absolute;
    inset: 0;
    overflow: hidden;
    pointer-events: none;
  }
  /* Glow of the fire below the window edge */
  .embers::after {
    content: "";
    position: absolute;
    left: -10%;
    right: -10%;
    bottom: -30vh;
    height: 55vh;
    background: radial-gradient(closest-side, rgb(255 135 28 / 0.14), transparent);
    opacity: calc(0.55 + var(--forge, 0) * 0.45);
    transition: opacity 1.5s ease-out;
  }
  :global([data-theme="light"]) .embers::after {
    background: radial-gradient(closest-side, rgb(245 135 28 / 0.14), transparent);
  }
  i {
    position: absolute;
    bottom: -1rem;
    left: var(--x);
    width: var(--s, 3px);
    height: var(--s, 3px);
    border-radius: 50%;
    background: var(--heat-4);
    box-shadow: 0 0 6px 1px var(--heat-3);
    opacity: 0;
    animation: rise var(--d, 9s) linear var(--delay, 0s) infinite;
  }
  @keyframes rise {
    0% {
      opacity: 0;
      transform: translate(0, 0);
    }
    10% {
      opacity: 0.9;
    }
    100% {
      opacity: 0;
      transform: translate(var(--drift, 2rem), -85vh);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    i {
      display: none;
    }
  }
  :global([data-motion="off"]) i {
    display: none;
  }
</style>
