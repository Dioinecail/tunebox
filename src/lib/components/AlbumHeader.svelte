<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { commands, type Group } from "../bindings";
  import { openMenu } from "../menu";
  import { album as named, playGroup, shuffleGroup, view } from "../play";
  import Artists from "./Artists.svelte";
  import Icon from "./Icon.svelte";

  let { album, revision }: { album: Group; revision: number } = $props();
  let title = $derived(album.name || "Unknown Album");
  let fetched = $state.raw<string[]>([]);
  let artists = $derived(fetched.length ? fetched : album.artists ?? []);
  let thumbnail = $state("");
  let ids = $state.raw<number[]>([]);
  let image = $state("");
  let dialog: HTMLDialogElement;
  let zoom = $state(1);
  let x = $state(0);
  let y = $state(0);
  let drag = $state<{ id: number; x: number; y: number }>();

  $effect(() => {
    void revision;
    let active = true;
    commands.getAlbumCover(album.name, false).then(path => {
      if (active) thumbnail = path ? convertFileSrc(path) : "";
    }).catch(() => { if (active) thumbnail = ""; });
    commands.getTrackIds(view(named(album.name))).then(all => { if (active) ids = all; }).catch(() => {});
    commands.getAlbumArtists(album.name).then(names => {
      if (active) fetched = names;
    }).catch(() => {});
    return () => { active = false; };
  });

  const menu = (event: MouseEvent) => openMenu(event, { kind: "group", group: named(album.name, artists), cover: ids[0], count: ids.length });

  function reset() {
    zoom = 1;
    x = y = 0;
    drag = undefined;
  }

  async function open() {
    reset();
    image = thumbnail;
    dialog.showModal();
    try {
      const path = await commands.getAlbumCover(album.name, true);
      if (dialog.open && path) image = convertFileSrc(path);
    } catch { /* The cached thumbnail remains available. */ }
  }

  function wheel(event: WheelEvent) {
    event.preventDefault();
    const delta = event.deltaY * (event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? innerHeight : 1);
    const next = Math.min(16, Math.max(0.25, zoom * Math.exp(-delta * 0.002)));
    // Keep the image point beneath the pointer stationary as the scale changes.
    const px = event.clientX - innerWidth / 2;
    const py = event.clientY - innerHeight / 2;
    x = px - (px - x) * next / zoom;
    y = py - (py - y) * next / zoom;
    zoom = next;
    if (drag) drag = { id: drag.id, x: event.clientX - x, y: event.clientY - y };
  }
</script>

<div class="album-header" role="group" aria-label={title} oncontextmenu={menu}>
  <button class="preview" aria-label="Enlarge album cover" disabled={!thumbnail}
    title={thumbnail ? "Enlarge album cover" : "No album cover"} onclick={open}>
    {#if thumbnail}
      <img src={thumbnail} alt="" onerror={() => thumbnail = ""} />
      <span><Icon name="search" /></span>
    {:else}
      <Icon name="Album" />
    {/if}
  </button>
  <div class="text">
    <h1 title={title}>{title}</h1>
    <div title={artists.join(", ")}><Artists names={artists} /></div>
    <nav aria-label="Album">
      <button class="play" onclick={() => playGroup(named(album.name))}><Icon name="play" />Play</button>
      <button title="Shuffle this album" aria-label="Shuffle this album" onclick={() => shuffleGroup(named(album.name))}><Icon name="shuffle" /></button>
      <button title="Edit tags, find a cover, add to a playlist…" aria-label="Album actions" onclick={menu}><Icon name="more" /></button>
    </nav>
  </div>
</div>

<dialog bind:this={dialog} aria-label="Album cover: {title}" onclose={() => { image = ""; reset(); }}>
  <div class="canvas" class:dragging={drag} role="group" aria-label="Scroll to zoom, drag to pan"
    onwheel={wheel}
    onpointerdown={event => {
      if (event.button !== 0 || drag) return;
      event.currentTarget.setPointerCapture(event.pointerId);
      drag = { id: event.pointerId, x: event.clientX - x, y: event.clientY - y };
    }}
    onpointermove={event => {
      if (drag?.id !== event.pointerId) return;
      x = event.clientX - drag.x;
      y = event.clientY - drag.y;
    }}
    onlostpointercapture={() => drag = undefined}>
    {#if image}
      <img src={image} alt={title} draggable="false" style:transform="translate({x}px, {y}px) scale({zoom})"
        onerror={() => image = image === thumbnail ? "" : thumbnail} />
    {/if}
  </div>
  <button class="exit" aria-label="Close album cover" title="Close (Esc)" onclick={() => dialog.close()}>
    <Icon name="close" />
  </button>
  <button class="fit" title="Reset zoom and position" onclick={reset}>{Math.round(zoom * 100)}% · Fit</button>
</dialog>

<style>
  .album-header { display: flex; align-items: center; gap: clamp(14px, 2vw, 28px); margin: 6px 0; }
  .preview { position: relative; flex: none; width: clamp(100px, 23vh, 240px); aspect-ratio: 1; padding: 0; overflow: hidden; border-radius: 16px; background: var(--raised); box-shadow: 0 18px 44px -14px #000c; }
  .preview:enabled { cursor: zoom-in; }
  .preview img { width: 100%; height: 100%; }
  .preview > :global(svg) { width: 46%; height: 46%; }
  .preview span { position: absolute; bottom: 8px; right: 8px; border-radius: 50%; padding: 8px; background: #000a; display: flex; opacity: 0; }
  .preview:hover span, .preview:focus-visible span { opacity: 1; }
  .text { min-width: 0; }
  h1, .text div { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .text div { color: var(--muted); margin-top: 6px; }
  nav { display: flex; align-items: center; gap: 4px; margin-top: 14px; }
  nav button { padding: 10px; border-radius: 50%; color: var(--text); }
  .play { padding: 10px 18px 10px 14px; margin-right: 6px; border-radius: 99px; background: var(--text); color: var(--bg); font-weight: 720; }
  .play:hover:enabled { background: var(--accent); color: var(--on-accent); }
  dialog { position: fixed; inset: 0; margin: 0; padding: 0; border: 0; border-radius: 0; width: 100vw; height: 100vh; max-width: none; max-height: none; overflow: hidden; background: var(--bg); transform: none; }
  .canvas { position: absolute; inset: 0; cursor: grab; touch-action: none; user-select: none; overflow: clip; }
  .dragging { cursor: grabbing; }
  .canvas img { width: 100%; height: 100%; display: block; object-fit: contain; pointer-events: none; }
  .exit, .fit { position: absolute; right: 16px; border-radius: 24px; background: #05070dda; color: white; border: 1px solid #ffffff30; }
  .exit { top: 16px; padding: 12px; }
  .fit { bottom: 16px; font-variant-numeric: tabular-nums; }
  @media(max-height: 640px), (max-width: 720px) {
    .preview { width: min(15vh, 21vw); }
    h1 { font-size: 22px; }
  }
</style>
