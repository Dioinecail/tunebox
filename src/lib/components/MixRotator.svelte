<script lang="ts">
  import { fly } from "svelte/transition";
  import type { Mix } from "../bindings";
  import { still } from "../motion";
  import { songs } from "../play";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";
  let { mixes, play }: { mixes: Mix[]; play: (mix: Mix) => void } = $props();
  const HOLD = 7000;
  let index = $state(0);
  let held = $state(false);
  let mix = $derived(mixes[index % mixes.length]);
</script>

<!-- svelte-ignore a11y_no_static_element_interactions (Hovering only pauses the rotation.) -->
<div class="rotator" class:held={held || $still} onpointerenter={() => held = true} onpointerleave={() => held = false}
  onfocusin={() => held = true} onfocusout={() => held = false}>
  {#key mix.key}
    <button class="mix" aria-label="Play {mix.name}" onclick={() => play(mix)} in:fly={{ x: 46, duration: $still ? 0 : 520 }} out:fly={{ x: -46, duration: $still ? 0 : 260 }}>
      <span class="wash"><Cover id={mix.covers[0]} fill /></span>
      <span class="fan">{#each mix.covers.slice(0, 3) as id, i (id)}<span style:--i={i}><Cover {id} tile /></span>{/each}</span>
      <span class="text"><strong>{mix.name}</strong><small>{mix.detail} · {songs(mix.tracks.length)}</small></span>
      <span class="play"><Icon name="play" /></span>
    </button>
  {/key}
  <div class="dots">
    {#each mixes as entry, i (entry.key)}
      <button aria-label="Show {entry.name}" aria-current={entry === mix} onclick={() => index = i}>
        {#if entry === mix}<i style:animation-duration="{HOLD}ms" onanimationend={() => { if (!$still) index = (index + 1) % mixes.length; }}></i>{/if}
      </button>
    {/each}
  </div>
</div>

<style>
  .rotator { position: relative; overflow: hidden; border-radius: inherit; width: 100%; height: 100%; container-type: size; }
  .mix { position: absolute; inset: 0; display: flex; align-items: center; justify-content: start; padding: 22px 24px 30px; border-radius: inherit; text-align: left; overflow: hidden; }
  .mix:hover:enabled { background: none; }
  .mix:active:enabled { transform: none; }
  .wash { position: absolute; inset: -30%; filter: blur(44px) saturate(calc(1.6 * var(--vivid))); opacity: .55; }
  .text { position: relative; z-index: 4; display: grid; gap: 5px; min-width: 0; max-width: 56%; margin-right: auto; }
  strong { font-size: clamp(20px, 4.2cqi, 30px); font-weight: 800; font-stretch: 114%; letter-spacing: -.025em; line-height: 1.06; color: var(--text); text-wrap: balance; }
  small { color: color-mix(in srgb, var(--text) 78%, transparent); font-size: 14px; font-weight: 520; }
  .fan { position: absolute; right: 9%; top: 50%; width: 40%; height: 0; }
  .fan > span { position: absolute; right: calc(var(--i) * 34%); top: 0; width: 112px; border-radius: 12px; box-shadow: 0 12px 30px -8px #000c; transform: translateY(-50%) rotate(calc((1 - var(--i)) * 7deg)); z-index: calc(3 - var(--i)); transition: transform .6s var(--spring); }
  .mix:hover .fan > span { transform: translateY(-54%) translateX(calc((1 - var(--i)) * 14px)) rotate(calc((1 - var(--i)) * 12deg)); }
  .play { position: absolute; z-index: 5; right: 20px; bottom: 26px; display: grid; place-items: center; width: 46px; height: 46px; border-radius: 50%; background: var(--accent); color: var(--on-accent); box-shadow: 0 8px 20px -4px #000b; transition: transform .4s var(--spring); }
  .mix:hover .play { transform: scale(1.12); }
  .dots { position: absolute; left: 24px; bottom: 16px; display: flex; gap: 5px; }
  .dots button { position: relative; width: 8px; height: 5px; padding: 0; border-radius: 9px; overflow: hidden; background: color-mix(in srgb, var(--text) 32%, transparent); transition: width .4s var(--out); }
  .dots button::after { content: ""; position: absolute; inset: -8px 0; }
  .dots button[aria-current=true] { width: 34px; }
  i { position: absolute; inset: 0; border-radius: inherit; background: var(--text); transform-origin: left; animation: fill linear both; }
  .held i { animation-play-state: paused; }
  @container (max-width: 480px) {
    .fan > span { width: 88px; }
    strong { font-size: 22px; }
  }
  /* Tall and narrow: covers on top, words underneath. */
  @container (max-width: 480px) and (min-height: 230px) {
    .mix { align-items: end; padding-bottom: 40px; }
    .fan { top: 37%; right: 26px; width: 62%; }
    .fan > span { width: 118px; }
    .text { max-width: 74%; }
    strong { font-size: 27px; }
  }
  @keyframes fill { from { transform: scaleX(0); } }
</style>
