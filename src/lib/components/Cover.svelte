<script module lang="ts">
  import { listen } from "@tauri-apps/api/event";
  import { readable } from "svelte/store";
  import { requestCover } from "../covers";
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { commands } from "../bindings";
  import Icon from "./Icon.svelte";

  const revision = readable(0, set => {
    let version = 0;
    const subscription = listen("library://changed", () => set(++version));
    return () => { void subscription.then(stop => stop()); };
  });
  const targets = new WeakMap<Element,(visible: boolean) => void>();
  const observer = new IntersectionObserver(entries => {
    for (const entry of entries) targets.get(entry.target)?.(entry.isIntersecting);
  });
</script>

<script lang="ts">
  let { id, size = 36, large = false, tile = false, round = false, fill = false, full = false, fallback = "music" }: {
    id?: number; size?: number; large?: boolean; tile?: boolean; round?: boolean;
    /** Crop to the parent's shape instead of staying square. */
    fill?: boolean;
    /** Replace the thumbnail with the original picture once it has loaded. */
    full?: boolean;
    fallback?: "music" | "Artist" | "Album" | "Genre" | "playlists";
  } = $props();
  let element: HTMLSpanElement;
  let visible = $state(false);
  let src = $state("");
  let original = $state("");
  $effect(() => {
    const node = element;
    targets.set(node, value => visible = value);
    observer.observe(node);
    return () => { observer.unobserve(node); targets.delete(node); };
  });
  $effect(() => {
    void id;
    src = original = "";
  });
  $effect(() => {
    void $revision;
    const track = id;
    const priority = large;
    const highResolution = large || tile || fill;
    if (!track || !visible) return;
    let withdraw = () => {};
    // Skip rows that are only flying past.
    const timer = setTimeout(() => withdraw = requestCover(track, highResolution, priority, url => src = url), priority ? 0 : 65);
    return () => { clearTimeout(timer); withdraw(); };
  });
  $effect(() => {
    void $revision;
    const track = id;
    if (!full || !track || !src) return;
    let live = true;
    commands.getFullCover(track).then(path => { if (live && path) original = convertFileSrc(path); }, () => { /* The thumbnail stays. */ });
    return () => { live = false; };
  });
</script>

<span bind:this={element} class:tile class:round class:fill aria-hidden="true" style:width={tile || fill ? "100%" : `${size}px`}>
  <Icon name={fallback} />
  {#if src}<img src={original || src} alt="" decoding="async" onerror={() => { if (original) original = ""; else src = ""; }} />{/if}
</span>

<style>
  span { position: relative; flex: none; aspect-ratio: 1; display: grid; place-items: center; border-radius: 18%; overflow: hidden; color: var(--muted); background: var(--raised); }
  span :global(svg) { width: 48%; height: 48%; }
  .tile, .fill { border-radius: inherit; background: linear-gradient(145deg, color-mix(in oklab, var(--primary) 30%, var(--bg)), var(--raised)); }
  .tile :global(svg), .fill :global(svg) { width: 34%; height: 34%; color: var(--link); opacity: .7; }
  .fill { height: 100%; aspect-ratio: auto; }
  .round { border-radius: 50%; }
  img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; animation: appear .3s; }
  @keyframes appear { from { opacity: 0; } }
</style>
