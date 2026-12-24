<script lang="ts">
  import type { Tag_Serialize as Tag } from "../bindings";
  import Icon from "./Icon.svelte";
  let { tags, ids = $bindable(), all = $bindable() }: {
    tags: Tag[]; ids: number[]; all: boolean;
  } = $props();
  let dialog: HTMLDialogElement;
  let search = $state("");
  let selected = $state<number[]>([]);
  let matchAll = $state(false);
  let label = $derived(tags.filter(t => ids.includes(t.id)).map(t => t.name).join(all ? " + " : " / "));

  function open() {
    selected = [...ids];
    matchAll = all;
    search = "";
    dialog.showModal();
  }
</script>

<button class:active={ids.length} title={label || "Filter by tags"} aria-label="Filter by tags" onclick={open}>
  <Icon name="tags" /><span>{label || "Tags"}</span>
</button>
{#if ids.length}<button class="clear" aria-label="Clear tag filter" onclick={() => ids = []}><Icon name="close" /></button>{/if}
<dialog bind:this={dialog} aria-label="Filter by tags">
  <h2>Filter by tags</h2>
  <div>
    <label><input type="radio" name="mode" value={false} bind:group={matchAll} /> Match any</label>
    <label><input type="radio" name="mode" value={true} bind:group={matchAll} /> Match all</label>
  </div>
  <input type="search" placeholder="Find a tag" aria-label="Find a tag" bind:value={search} />
  <section>
    {#each tags.filter(t => t.name.toLowerCase().includes(search.trim().toLowerCase())) as tag (tag.id)}
      <label><input type="checkbox" value={tag.id} bind:group={selected} />
        <i style:background={tag.color ?? "var(--accent)"}></i>{tag.name}</label>
    {:else}<p>{tags.length ? "No matching tags." : "Use Tags in the sidebar to create a tag."}</p>{/each}
  </section>
  <footer>
    <button onclick={() => selected = []}>Clear</button>
    <button onclick={() => dialog.close()}>Cancel</button>
    <button class="primary" onclick={() => { ids = [...selected]; all = matchAll; dialog.close(); }}>Apply</button>
  </footer>
</dialog>

<style>
  .active { color: var(--accent); background: color-mix(in srgb,var(--accent) 12%,transparent); }
  .clear { padding: 4px; }
  span { max-width: 125px; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  dialog { font: 15px "Segoe UI",sans-serif; }
  div,footer,label { display: flex; align-items: center; gap: 9px; flex-wrap: wrap; }
  label { cursor: pointer; padding: 9px 4px; }
  section { overflow: auto; max-height: 32vh; }
  section label:hover { background: var(--hover); }
  i { width: 10px; height: 10px; border-radius: 50%; }
  input { accent-color: var(--accent); }
  input[type=search] { width: 100%; padding: 10px; font: inherit; margin-block: 8px; }
  footer { margin-top: 16px; }
  footer button:first-child { margin-right: auto; }
</style>
