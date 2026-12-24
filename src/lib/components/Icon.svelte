<script lang="ts">
  const paths = {
    home: "M3 11 12 3l9 8v9a1 1 0 0 1-1 1h-5v-7H9v7H4a1 1 0 0 1-1-1Z",
    library: "M4 4v16M9 4v16M14 4.5l5 15.2M4 4h5M4 20h5",
    wave: "M3 12c2-7 4-7 6 0s4 7 6 0 4-7 6 0",
    open: "M14 4h6v6m0-6-9 9M19 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1h5",
    left: "M15 6l-6 6 6 6",
    back: "M20 12H4m7-7-7 7 7 7",
    square: "M4 4h16v16H4ZM8 16l3-3 2 2 3-4 4 5",
    mix: "M9 5.5a6.5 6.5 0 1 0 0 13a6.5 6.5 0 1 0 0-13M15 5.5a6.5 6.5 0 1 0 0 13a6.5 6.5 0 1 0 0-13",
    grid: "M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z",
    list: "M3 5h2m4 0h12M3 12h2m4 0h12M3 19h2m4 0h12",
    tags: "M3 3h8l9 9-8 8-9-9ZM7.5 7.5h.2M15 3l7 7",
    playlists: "M3 5h18M3 11h10M3 17h7m9-7v8a3 3 0 1 1-3-3h3m0-5 3 1",
    grip: "M8 5h.5M15 5h.5M8 12h.5M15 12h.5M8 19h.5M15 19h.5",
    Artist: "M16 8a4 4 0 1 1-8 0 4 4 0 1 1 8 0M4 21v-1a8 6 0 0 1 16 0v1",
    Album: "M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M15 12a3 3 0 1 1-6 0 3 3 0 1 1 6 0",
    Genre: "M3 4h9l9 9-8 8-10-10ZM8 8h.1",
    right: "M9 6l6 6-6 6",
    eq: "M4 8v8M9 4v16M14 10v4M19 6v12",
    next: "M5 5v14l11-7ZM19 5v14",
    prev: "M19 5v14L8 12ZM5 5v14",
    shuffle: "M3 6h2c6 0 7 12 13 12h3m-3-3 3 3-3 3M3 18h2q3 0 5-3M14 9q2-3 4-3h3m-3-3 3 3-3 3",
    repeat: "M17 2l3 3-3 3M20 5H7a4 4 0 0 0-4 4v3m4 10-3-3 3-3m-3 3h13a4 4 0 0 0 4-4v-3",
    queue: "M3 5h18M3 11h11M3 17h8m5-3v7l6-3.5Z",
    up: "M6 15l6-6 6 6",
    down: "M6 9l6 6 6-6",
    more: "M4 12h1m6 0h1m6 0h1",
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
    lyrics: "M4 4h16v12h-9l-4 4v-4H4ZM8 8.5h8M8 12h5",
    edit: "M4 20l1-4L16 5l3 3L8 19ZM14 7l3 3",
    image: "M3 5h18v14H3ZM3 16l5-5 4 4 3-3 6 6M15.5 9h.1",
    wand: "M4 20 14 10M12 8l4 4 4-4-4-4ZM6 3v4M4 5h4M19 15v4M17 17h4",
    trash: "M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5",
    export: "M12 15V4m-4 4 4-4 4 4M5 14v5h14v-5",
    import: "M12 4v11m-4-4 4 4 4-4M5 14v5h14v-5",
    check: "M5 13l4 4L19 7",
    web: "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M3 12h18M12 3c5 5 5 13 0 18M12 3c-5 5-5 13 0 18",
    person: "M16 8a4 4 0 1 1-8 0 4 4 0 1 1 8 0M4 21c0-5 4-7 8-7s8 2 8 7",
    wider: "M3 5v14M21 5v14M7 12h10M10 9l-3 3 3 3M14 9l3 3-3 3",
    narrower: "M3 5v14M21 5v14M6 12h4m-2-3 3 3-3 3M18 12h-4m2-3-3 3 3 3",
    compact: "M6 2.5h12v19H6ZM9 5.5h6v6H9ZM9 15h6M9 18h4",
    mini: "M21 10V5H3v14h7M13 13h9v7h-9Z",
    expand: "M14 4h6v6M20 4l-7 7M10 20H4v-6M4 20l7-7",
    pin: "M9 3h6l-1 6 4 4v2H6v-2l4-4ZM12 15v6",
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
