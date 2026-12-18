<script module lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { readable } from "svelte/store";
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

  // Drop work for rows that scroll away before reaching the worker.
  const waiting = new Set<() => Promise<void>>();
  let running = 0;
  function pump() {
    for (const job of waiting) {
      if (running >= 3) return;
      waiting.delete(job);
      running++;
      void job().then(() => { running--; pump(); });
    }
  }
</script>

<script lang="ts">
  let { id, size = 36, large = false }: { id?: number; size?: number; large?: boolean } = $props();
  let element: HTMLSpanElement;
  let visible = $state(false);
  let src = $state("");
  $effect(() => {
    const node = element;
    targets.set(node, value => visible = value);
    observer.observe(node);
    return () => { observer.unobserve(node); targets.delete(node); };
  });
  $effect(() => {
    void id;
    src = "";
  });
  $effect(() => {
    void $revision;
    const track = id;
    const priority = large;
    if (!track || !visible) return;
    let active = true;
    const load = async () => {
      try {
        const path = await commands.getCover(track,priority);
        if (active) src = path ? convertFileSrc(path) : "";
      } catch { /* Keep the placeholder when the cache is unavailable. */ }
    };
    const timer = setTimeout(() => {
      if (priority) void load();
      else { waiting.add(load); pump(); }
    }, priority ? 0 : 65);
    return () => { active = false; clearTimeout(timer); waiting.delete(load); };
  });
</script>

<span bind:this={element} aria-hidden="true" style:width="{size}px">
  <Icon name="music" />
  {#if src}<img {src} alt="" decoding="async" onerror={() => src = ""} />{/if}
</span>

<style>
  span { position: relative; flex: none; aspect-ratio: 1; display: grid; place-items: center; border-radius: 15%; overflow: hidden; color: #98a49f; background: #2a332e; }
  span :global(svg) { width: 48%; height: 48%; }
  img { position: absolute; inset: 0; width: 100%; height: 100%; }
</style>
