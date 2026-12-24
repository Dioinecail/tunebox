<script lang="ts">
  import { fade } from "svelte/transition";
  import { picture } from "../covers";
  import { still } from "../motion";
  import { player } from "../stores/player";
  import { enliven, photograph } from "../thumbs";
  import { groups, ink, source, visual, visuals, type Visual } from "../visuals";
  let { chosen }: { chosen?: () => void } = $props();
  let pictures = $state<Partial<Record<Visual, HTMLCanvasElement>>>({});
  let moving = $state<Visual>();
  let cover = $state.raw<HTMLCanvasElement>();
  let song = $derived($player?.track?.id);
  // One of them is made from the cover, so its preview has to be as well.
  let mood = $derived({ ink: $ink, original: $source === "original", song });
  let rest = 0;
  let first = true;

  // Colors fade over, so wait until they have settled.
  $effect(() => {
    const now = mood;
    let stop: (() => void) | undefined;
    const timer = setTimeout(() => {
      stop = photograph(visuals.map(([id]) => id), now, (id, print) => pictures[id] = print);
    }, first ? 0 : 300);
    first = false;
    return () => { clearTimeout(timer); stop?.(); };
  });
  $effect(() => { void picture(song).then(found => cover = found); });
  function enter(id: Visual) {
    clearTimeout(rest);
    if (!$still) rest = window.setTimeout(() => moving = id, 140);
  }
  function leave() { clearTimeout(rest); moving = undefined; }
  $effect(() => leave);
</script>

<div class="groups">
  {#each groups as { label, items } (label)}
    <fieldset>
      <legend>{label}</legend>
      <div class="grid">
        {#each items as [id, name] (id)}
          <button type="button" aria-pressed={$visual === id} onclick={() => { visual.set(id); chosen?.(); }}
            onpointerenter={() => enter(id)} onpointerleave={leave} onfocus={() => enter(id)} onblur={leave}>
            <span class="view" aria-hidden="true">
              {#if pictures[id]}<span class="print" {@attach node => node.replaceChildren(pictures[id]!)} in:fade={{ duration: 260 }}></span>{/if}
              {#if moving === id}<canvas use:enliven={() => ({ id, ...mood, cover })} transition:fade={{ duration: 420 }}></canvas>{/if}
            </span>
            <span class="name">{name}</span>
          </button>
        {/each}
      </div>
    </fieldset>
  {/each}
</div>

<style>
  .groups { display: flex; flex-direction: column; gap: 20px; }
  fieldset { border: 0; margin: 0; padding: 0; min-width: 0; }
  legend { padding: 0 0 8px; color: var(--muted); font-size: 13px; font-weight: 620; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(132px, 1fr)); gap: 12px 10px; }
  .grid button { display: block; margin: 0; padding: 0; border-radius: 13px; background: none; color: var(--muted); font-weight: 620; text-align: left; white-space: nowrap; }
  .grid button:hover, .grid button[aria-pressed=true] { color: var(--text); }
  .view { position: relative; display: block; aspect-ratio: 16 / 10; border-radius: 12px; overflow: hidden; background: radial-gradient(circle at 50% 42%, var(--surface), var(--bg) 62%); box-shadow: 0 0 0 1px var(--line); transition: box-shadow .18s; }
  .print, .view canvas, .print > :global(canvas) { position: absolute; inset: 0; width: 100%; height: 100%; }
  .view > canvas { background: radial-gradient(circle at 50% 42%, var(--surface), var(--bg) 62%); }
  button:hover .view { box-shadow: 0 0 0 1px var(--muted); }
  button[aria-pressed=true] .view { box-shadow: 0 0 0 2px var(--surface), 0 0 0 4px var(--accent); }
  .name { display: block; overflow: hidden; padding: 8px 2px 0; text-overflow: ellipsis; }
</style>
