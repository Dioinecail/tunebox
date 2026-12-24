<script module lang="ts">
  import { writable } from "svelte/store";

  export function gridPreference(section: string, fallback: "grid" | "list" = "list") {
    const key = `layout:${section}`;
    const store = writable((localStorage.getItem(key) ?? fallback) === "grid");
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
  div { display: flex; flex: none; padding: 3px; border: 1px solid var(--line); border-radius: 11px; background: var(--field); }
  button { padding: 7px 9px; border-radius: 8px; }
  button[aria-pressed=true], button[aria-pressed=true]:hover:enabled { color: var(--on-primary); background: var(--primary); }
</style>
