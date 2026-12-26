<script lang="ts">
  import { tick } from "svelte";
  import { mixes, type Tint } from "../profile";
  import Icon from "./Icon.svelte";

  let { tint, colors, cover, label, pick }: {
    tint: Tint; colors: string[]; /** Three colors of the listener's favorite cover. */ cover?: string[];
    label: string; pick: (tint: Tint, colors?: string[]) => void;
  } = $props();
  const same = (mix: string[]) => mix.every((color, i) => color.toLowerCase() === colors[i].toLowerCase());
  let ready = $derived(tint === "own" ? mixes.findIndex(same) : -1);
  let row = $state<HTMLElement>();
  /** Goes straight to choosing a color. */
  async function mix() {
    pick("own");
    await tick();
    try { row?.querySelector("input")?.showPicker(); } catch { /* The colors are there to click. */ }
  }
  /** The first color takes half, since it counts most. */
  const slices = ([a, b, c]: string[]) => `background:linear-gradient(135deg, ${a} 52%, ${b} 52% 76%, ${c} 76%)`;
</script>

<div class="picks" role="group" aria-label={label}>
  <button class="own" class:chosen={tint === "own" && ready < 0} title="Your own colors" aria-label="Your own colors" aria-pressed={tint === "own" && ready < 0} onclick={mix}><Icon name="dropper" /></button>
  <button class="theme" class:chosen={tint === "theme"} title="Colors of the theme" aria-label="Colors of the theme" aria-pressed={tint === "theme"} onclick={() => pick("theme")}><Icon name="palette" /></button>
  <button class="cover" class:chosen={tint === "cover"} title="Colors of your favorite cover" aria-label="Colors of your favorite cover" aria-pressed={tint === "cover"} style={cover && slices(cover)} onclick={() => pick("cover")}><Icon name="Album" /></button>
  {#each mixes as mix, i (i)}
    <button class:chosen={ready === i} style={slices(mix)} aria-label="Colors {i + 1}" aria-pressed={ready === i} onclick={() => pick("own", mix)}></button>
  {/each}
</div>
{#if tint === "own"}
  <div class="three" bind:this={row}><span>Your three colors</span>
    {#each colors as color, i}<input type="color" aria-label="Color {i + 1}" value={color} oninput={e => pick("own", colors.map((other, at) => at === i ? e.currentTarget.value : other))} />{/each}
  </div>
{/if}

<style>
  .picks { display: grid; grid-template-columns: repeat(8, minmax(0, 1fr)); gap: 9px; }
  button { padding: 0; aspect-ratio: 1; border-radius: 12px; color: var(--text); box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--text) 14%, transparent); }
  button:hover:enabled { transform: translateY(-2px); }
  .own, .own:hover:enabled { background: var(--field); }
  .theme, .theme:hover:enabled { background: linear-gradient(135deg, var(--primary) 52%, var(--secondary) 52% 76%, var(--accent) 76%); }
  .theme :global(svg), .cover :global(svg) { width: 100%; height: 100%; box-sizing: border-box; padding: 26%; color: #fff; filter: drop-shadow(0 0 3px #000a) drop-shadow(0 1px 1px #0008); }
  .chosen { box-shadow: 0 0 0 2px var(--surface), 0 0 0 4px var(--text); }
  .three { display: flex; align-items: center; gap: 8px; margin-top: 12px; font-size: 14px; color: var(--muted); }
  .three span { margin-right: 6px; }
  input { width: 44px; height: 34px; padding: 0; border: 0; border-radius: 10px; background: none; cursor: pointer; }
  input::-webkit-color-swatch-wrapper { padding: 0; }
  input::-webkit-color-swatch { border: 2px solid var(--line); border-radius: 10px; }
</style>
