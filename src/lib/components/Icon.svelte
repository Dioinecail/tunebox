<script lang="ts">
  const paths = {
    play: "M6 4v16l14-8Z",
    pause: "M6 4v16h4V4ZM14 4v16h4V4Z",
    stop: "M5 5h14v14H5Z",
    volume: "M3 9h4l5-4v14l-5-4H3ZM16 8q4 4 0 8m3-11q7 7 0 14",
    muted: "M3 9h4l5-4v14l-5-4H3ZM16 9l6 6m0-6-6 6",
    info: "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M12 11v5m0-9v.5",
    folder: "M3 6a2 2 0 0 1 2-2h5l2 3h7a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z",
    add: "M12 5v14M5 12h14",
    music: "M9 17V5l11-2v12M9 9l11-2M9 17a3 3 0 1 1-3-3h3M20 15a3 3 0 1 1-3-3h3",
    refresh: "M20 11a8 8 0 0 0-14-5L3 9m0-5v5h5m-4 4a8 8 0 0 0 14 5l3-3m0 5v-5h-5",
    settings: "M3 6h4m4 0h10M3 18h10m4 0h4M7 6a2 2 0 1 0 4 0 2 2 0 1 0-4 0M13 18a2 2 0 1 0 4 0 2 2 0 1 0-4 0",
    close: "M6 6l12 12M6 18 18 6",
    search: "M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0m-2 5 6 6",
    clock: "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M12 7v5l3 2",
  };
  let { name }: { name: keyof typeof paths } = $props();
</script>

<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  <path d={paths[name]} fill={["play", "pause", "stop"].includes(name) ? "currentColor" : "none"} />
</svg>

<style>
  svg { flex: none; }
</style>
