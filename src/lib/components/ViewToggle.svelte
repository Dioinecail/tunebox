<script module lang="ts">
  import { writable } from "svelte/store";

  export function gridPreference(section: string) {
    const key = `layout:${section}`;
    const store = writable(localStorage.getItem(key) === "grid");
    return {
      subscribe: store.subscribe,
      set(grid: boolean) {
        localStorage.setItem(key, grid ? "grid" : "list");
        store.set(grid);
      }
    };
  }
</script>

<script lang="ts">
  import Icon from "./Icon.svelte";
  let { layout }: { layout: ReturnType<typeof gridPreference> } = $props();
</script>

<div role="group" aria-label="View layout">
  <button title="List view" aria-label="List view" aria-pressed={!$layout} onclick={() => layout.set(false)}><Icon name="list" /></button>
  <button title="Grid view" aria-label="Grid view" aria-pressed={$layout} onclick={() => layout.set(true)}><Icon name="grid" /></button>
</div>

<style>
  div { display: flex; flex: none; padding: 2px; border: 1px solid var(--border); border-radius: 9px; background: var(--sidebar); }
  button { padding: 6px 8px; border-radius: 6px; color: var(--muted); }
  button[aria-pressed=true] { color: var(--accent); background: color-mix(in srgb, var(--accent) 15%, transparent); }
</style>
