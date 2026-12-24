<script lang="ts">
  import { ink, nextSource, source, sources } from "../visuals";
  let name = $derived(sources.find(([id]) => id === $source)![1]);
</script>

<button title="Visualizer colors (C)" aria-label="Visualizer colors: {name}" onclick={nextSource}>
  <span class="dots" aria-hidden="true">{#each $ink.css as color}<i style:background={color}></i>{/each}</span><span class="name">{name}</span>
</button>

<style>
  button { flex: none; padding: 12px 16px; border-radius: 99px; border: 1px solid var(--line); background: var(--field); font-weight: 620; }
  .dots { display: flex; }
  i { width: 14px; height: 14px; border-radius: 50%; box-shadow: 0 0 0 2px var(--field); }
  i + i { margin-left: -4px; }
  @media(max-width: 640px) { .name { display: none; } button { padding: 12px; } }
</style>
