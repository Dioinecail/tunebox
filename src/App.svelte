<script lang="ts">
  import StartupVolume from "./lib/components/StartupVolume.svelte";
</script>

<header>
  <svg width="32" height="32" viewBox="0 0 32 32" aria-hidden="true">
    <rect width="32" height="32" rx="8" fill="var(--accent)" />
    <path d="M6 12v8m5-11v14m5-17v20m5-16v12m5-9v6" stroke="#13231e" stroke-width="3" stroke-linecap="round" />
  </svg>
  Tunebox
</header>
<main>
  <StartupVolume />
</main>

<style>
  :global(body) {
    margin: 0;
    color-scheme: dark;
    --accent: #c3fa77;
    color: #f5f6f3;
    background: #111413;
    font: 16px "Segoe UI", sans-serif;
  }
  :global(#app) {
    display: grid;
    grid-template-rows: auto 1fr;
    min-height: 100vh;
  }
  header {
    display: flex;
    align-items: center;
    gap: 11px;
    padding: 20px 30px;
    border-bottom: 1px solid #292c2b;
    font-size: 21px;
    font-weight: 650;
    letter-spacing: -0.8px;
  }
  main {
    display: grid;
    place-items: center;
    padding: 28px;
  }
</style>
