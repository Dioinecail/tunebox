<script lang="ts">
  import { getGroupNavigation } from "./GroupLink.svelte";
  // Who made an album. Every name leads to the page of that artist.
  let { names, close }: { names: string[]; close?: () => void } = $props();
  const navigate = getGroupNavigation();
  function open(event: Event, name: string) {
    event.preventDefault();
    event.stopPropagation();
    close?.();
    navigate({ kind: "Artist", name, artists: [] });
  }
</script>

<!-- Buttons can't be cut off with an ellipsis, so these are text. -->
{#each names as name, i (name)}<span role="link" tabindex="0" title="Go to {name}" onclick={e => open(e, name)}
  onkeydown={e => { if (e.key === "Enter") open(e, name); }}>{name}</span>{i < names.length - 1 ? ", " : ""}{/each}

<style>
  span { cursor: pointer; border-radius: 3px; pointer-events: auto; }
  span:hover, span:focus-visible { color: var(--text); text-decoration: underline; text-underline-offset: .16em; }
  span:focus-visible { outline: 2px solid var(--primary); }
</style>
