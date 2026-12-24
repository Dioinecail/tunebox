<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";
  import { halo } from "../motion";
  let { title, note, wide = false, children }: { title: string; note?: string; wide?: boolean; children: Snippet } = $props();
  let track: HTMLDivElement;
  let start = $state(true);
  let end = $state(false);
  function measure() {
    start = track.scrollLeft < 4;
    end = track.scrollLeft + track.clientWidth > track.scrollWidth - 4;
  }
  function page(direction: number) { track.scrollBy({ left: direction * track.clientWidth * .82, behavior: "smooth" }); }
  $effect(() => {
    const observer = new ResizeObserver(measure);
    observer.observe(track);
    return () => observer.disconnect();
  });
</script>

<section>
  <header>
    <h2>{title}</h2>
    {#if note}<small>{note}</small>{/if}
    <button disabled={start} aria-label="Scroll {title} back" onclick={() => page(-1)}><Icon name="left" /></button>
    <button disabled={end} aria-label="Scroll {title} forward" onclick={() => page(1)}><Icon name="right" /></button>
  </header>
  <div class="track" class:wide bind:this={track} onscroll={measure} use:halo>{@render children()}</div>
</section>

<style>
  section { min-width: 0; }
  header { display: flex; align-items: baseline; gap: 12px; margin-bottom: 14px; }
  small { flex: 1; min-width: 0; color: var(--muted); font-size: 14px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  header button { align-self: center; padding: 6px; border-radius: 50%; }
  header button:first-of-type { margin-left: auto; }
  h2 { white-space: nowrap; }
  .track { display: grid; grid-auto-flow: column; grid-auto-columns: clamp(136px, 21cqi, 176px); gap: 18px; overflow-x: auto; scrollbar-width: none; scroll-snap-type: x proximity; padding: 6px 4px 18px; margin: -6px -4px -8px; }
  .wide { grid-auto-columns: clamp(210px, 32cqi, 280px); }
  .track > :global(*) { scroll-snap-align: start; scroll-margin-left: 4px; }
</style>
