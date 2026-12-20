<script module lang="ts">
  import { createContext } from "svelte";
  import type { Group } from "../bindings";

  export const [getGroupNavigation, setGroupNavigation] = createContext<(group: Group) => void>();
</script>

<script lang="ts">
  let { name, credit, close }: { name: string; credit?: string; close?: () => void } = $props();
  const navigate = getGroupNavigation();
  let kind: Group["kind"] = $derived(credit === undefined ? "Artist" : "Album");
</script>

<button type="button" title={name} aria-label="Open {kind.toLowerCase()} {name}"
  onclick={() => { close?.(); navigate({ kind, name, credit: credit ?? "" }); }}>
  {name}
</button>

<style>
  button {
    position: relative; display: block; width: fit-content; max-width: 100%;
    overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
    font: inherit; color: inherit; text-align: left; padding: 0; border-radius: 2px;
  }
  button:hover:enabled, button:focus-visible {
    color: var(--accent); background: transparent; text-decoration: underline;
  }
</style>
