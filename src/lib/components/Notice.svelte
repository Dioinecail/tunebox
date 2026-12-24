<script lang="ts">
  import { fly } from "svelte/transition";
  import { notice } from "../desk";
  import { still } from "../motion";
  import Icon from "./Icon.svelte";

  let held = $state(false);
  $effect(() => {
    if (!$notice || held) return;
    const timer = setTimeout(() => notice.set(undefined), $notice.warn || $notice.action ? 8000 : 4500);
    return () => clearTimeout(timer);
  });
</script>

<div class="space" role="status">
  <!-- A leaving message keeps its own words while the next one arrives. -->
  {#each $notice ? [$notice] : [] as item (item)}
    <div class="notice" class:warn={item.warn} role="presentation" onpointerenter={() => held = true} onpointerleave={() => held = false}
      in:fly={{ y: 20, duration: $still ? 0 : 260 }} out:fly={{ y: 12, duration: $still ? 0 : 160 }}>
      <span>{item.text}</span>
      {#if item.action}<button class="act" onclick={() => { notice.set(undefined); item.action?.run(); }}>{item.action.label}</button>{/if}
      <button aria-label="Dismiss" onclick={() => notice.set(undefined)}><Icon name="close" /></button>
    </div>
  {/each}
</div>

<style>
  .space { grid-area: main; z-index: 7; display: grid; align-items: end; justify-items: center; pointer-events: none; min-height: 0; padding: 20px; }
  .notice { grid-area: 1 / 1; pointer-events: auto; display: flex; align-items: center; gap: 4px; max-width: min(560px, 100%); box-sizing: border-box; padding: 7px 7px 7px 20px; border-radius: 99px; background: var(--text); color: var(--bg); font-weight: 600; font-size: 14px; box-shadow: 0 16px 44px var(--shadow); }
  .notice.warn { border-radius: 18px; background: color-mix(in oklab, var(--bg) 78%, var(--warn)); color: var(--warn); }
  span { overflow-wrap: anywhere; min-width: 0; margin-right: 6px; }
  button { padding: 8px; border-radius: 99px; color: inherit; flex: none; }
  .act { padding-inline: 14px; font-weight: 740; }
  button:hover:enabled { color: inherit; background: color-mix(in srgb, currentColor 14%, transparent); }
</style>
