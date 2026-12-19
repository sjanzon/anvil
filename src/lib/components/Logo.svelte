<script lang="ts">
  // Same motif as the app icon (src-tauri/icons/anvil.svg), without background.
  // `live` makes the workpiece glow and sparks fly as soon as at least one service is running.
  let { size = 28, live = false }: { size?: number; live?: boolean } = $props();
  const id = $props.id();
</script>

<!-- The view box ends exactly at the anvil's foot, so the logo can sit on a text baseline -->
<svg class="logo" class:live width={size} height={(size * 270) / 392} viewBox="60 116 392 270" aria-hidden="true">
  <defs>
    <linearGradient id="{id}-hot" x1="0" x2="1">
      <stop offset="0" stop-color="#e2481c" />
      <stop offset="0.5" stop-color="#ff8a24" />
      <stop offset="1" stop-color="#ffd36e" />
    </linearGradient>
    <linearGradient id="{id}-steel" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#6a7894" />
      <stop offset="1" stop-color="#3a4560" />
    </linearGradient>
  </defs>
  <g transform="translate(0 14)">
    <path
      fill="url(#{id}-steel)"
      d="M 70 186 C 108 176, 132 174, 154 174 L 426 174 Q 436 174 436 184 L 436 228 Q 436 238 426 238 L 364 238 C 340 246, 332 266, 332 292 L 332 300 C 332 318, 362 326, 394 330 Q 404 332 404 342 L 404 362 Q 404 372 394 372 L 166 372 Q 156 372 156 362 L 156 342 Q 156 332 166 330 C 198 326, 228 318, 228 300 L 228 292 C 228 266, 220 250, 196 242 C 150 228, 112 204, 70 192 Z"
    />
    <rect class="work" x="252" y="146" width="104" height="28" rx="10" fill={live ? `url(#${id}-hot)` : "#2a3549"} />
    {#if live}
      <g class="sparks" stroke="#ffc04d" stroke-width="10" stroke-linecap="round">
        <line x1="270" y1="122" x2="256" y2="96" />
        <line x1="306" y1="116" x2="306" y2="84" />
        <line x1="342" y1="122" x2="358" y2="96" />
      </g>
    {/if}
  </g>
</svg>

<style>
  .logo {
    flex: none;
    overflow: visible;
  }
  .live .work {
    filter: drop-shadow(0 0 14px rgb(255 140 40 / 0.9));
    animation: glow 3.2s ease-in-out infinite;
  }
  @keyframes glow {
    50% {
      filter: drop-shadow(0 0 26px rgb(255 160 50 / 1));
    }
  }

  /* Each spark flies up, fades, and comes back – staggered so it reads as a stream */
  .sparks line {
    transform-box: fill-box;
    transform-origin: 50% 100%;
    animation: spark 1.6s var(--ease-out) infinite;
  }
  .sparks line:nth-child(2) {
    animation-delay: 0.45s;
  }
  .sparks line:nth-child(3) {
    animation-delay: 0.9s;
  }
  @keyframes spark {
    0% {
      opacity: 0;
      transform: translateY(18px) scaleY(0.4);
    }
    25% {
      opacity: 1;
    }
    100% {
      opacity: 0;
      transform: translateY(-26px) scaleY(1);
    }
  }
</style>
