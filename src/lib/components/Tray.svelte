<script lang="ts">
  import type { Snippet } from "svelte";
  import { slide } from "svelte/transition";
  import { still } from "../motion";
  import Icon from "./Icon.svelte";

  let { label, title, note = "", part, busy, actions, children }: {
    label: string; title: string; note?: string;
    /** How far everything is, from 0 to 1. */
    part: number; busy: boolean; actions: Snippet; children: Snippet;
  } = $props();
  let open = $state(false);
</script>

<!-- What is being downloaded, at the bottom of the page. -->
<section aria-label={label} transition:slide={{ duration: $still ? 0 : 220 }}>
  {#if open}<div class="list" transition:slide={{ duration: $still ? 0 : 240 }}>{@render children()}</div>{/if}
  <div class="bar">
    <i class:idle={!busy} style:transform="scaleX({part})"></i>
    <button class="open" aria-expanded={open} onclick={() => open = !open}><span class="turn" class:open><Icon name="up" /></span>
      <strong>{title}</strong><small>{note}</small>
    </button>
    {@render actions()}
  </div>
</section>

<style>
  section { flex: none; margin: 0 calc(-1 * var(--gutter)); border-top: 1px solid var(--line); background: var(--surface); }
  .bar { position: relative; display: flex; align-items: center; gap: 4px; padding: 6px var(--gutter) 6px calc(var(--gutter) - 10px); }
  .bar > :global(button) { white-space: nowrap; }
  i { position: absolute; inset: -1px 0 auto; height: 2px; background: var(--glow); transform-origin: 0 0; transition: transform .3s linear, opacity .4s; }
  .idle { opacity: 0; }
  .open { flex: 1; min-width: 0; justify-content: start; padding: 10px; }
  .open:hover:enabled { background: none; }
  .open:active:enabled { transform: none; }
  .turn { display: flex; flex: none; transition: transform .24s var(--slide); padding: 0; }
  .turn.open { transform: rotate(180deg); }
  strong { font-weight: 640; color: var(--text); white-space: nowrap; }
  small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13px; color: var(--muted); font-variant-numeric: tabular-nums; }
  .list { max-height: 38vh; overflow: auto; padding: 12px var(--gutter) 2px; box-sizing: border-box; container-type: inline-size; }
</style>
