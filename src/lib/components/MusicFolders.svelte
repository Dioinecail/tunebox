<script lang="ts">
  import { onMount } from "svelte";
  import { commands } from "../bindings";
  import Icon from "./Icon.svelte";

  let { add }: { add: () => void } = $props();
  let folders = $state<string[]>();
  let error = $state("");
  onMount(() => {
    commands.getFolders().then(roots => folders = roots.map(f => f.path), () => error = "Couldn’t load your folders.");
  });
</script>

<section>
  <h3>Music folders</h3>
  {#if folders?.length}
    <ul>{#each folders as path}<li><Icon name="folder" /><span class="text">{path}</span></li>{/each}</ul>
  {:else if folders}<p>No folders yet.</p>{/if}
  <div role="status">{error}</div>
  <div><button onclick={add}><Icon name="add" />Add folder</button></div>
</section>

<style>
  ul { display: grid; gap: 6px; margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: 11px; min-width: 0; padding: 10px 14px; border-radius: 11px; background: var(--field); }
  li :global(svg) { color: var(--muted); }
  li span { min-width: 0; }
  button { margin-left: -12px; color: var(--link); }
  [role=status] { color: var(--warn); }
  [role=status]:empty { display: none; }
</style>
