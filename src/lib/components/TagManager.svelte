<script lang="ts">
  import { onMount } from "svelte";
  import { commands, type Tag_Serialize as Tag } from "../bindings";
  import Icon from "./Icon.svelte";
  import ViewToggle, { gridPreference } from "./ViewToggle.svelte";
  const tiles = gridPreference("tags");

  let { browse }: { browse: (id: number) => void } = $props();
  let tags = $state.raw<Tag[]>([]);
  let query = $state("");
  let dialog: HTMLDialogElement;
  let mode = $state<"New tag" | "Edit tag" | "Merge" | "Delete">("New tag");
  let selected = $state.raw<Tag>();
  let name = $state("");
  let color = $state<string | null>(null);
  let destination = $state(0);
  let error = $state("");
  let busy = $state(false);
  let failed = $state(false);

  async function load() {
    failed = false;
    try { tags = await commands.getTags({ Tracks: [] }); }
    catch { failed = true; }
  }
  onMount(() => { void load(); });

  function edit(action: typeof mode, tag?: Tag) {
    selected = tag;
    mode = action;
    name = tag?.name ?? "";
    color = tag?.color ?? null;
    destination = 0;
    error = "";
    dialog.showModal();
  }

  async function submit() {
    if (busy) return;
    busy = true;
    error = "";
    try {
      if (mode === "Merge" && selected) await commands.mergeTags(selected.id,destination);
      else if (mode === "Delete" && selected) await commands.deleteTag(selected.id);
      else await commands.saveTag(selected?.id ?? null,{name,color});
      query = "";
      dialog.close();
      await load();
    } catch (e) {
      error = e === "InvalidTag" ? "Choose a unique name with 1–64 characters." : "Couldn’t update this tag.";
    } finally { busy = false; }
  }
</script>

<div class="heading">
  <h1>Tags</h1>
  <button class="primary" disabled={busy} onclick={() => edit("New tag")}><Icon name="add" />New tag</button>
</div>
<div class="heading">
  <input type="search" aria-label="Search tags" placeholder="Search tags" bind:value={query} />
  <ViewToggle layout={tiles} />
</div>
<div class="tags" class:tiles={$tiles}>
  {#if failed}
    <p>Couldn’t load tags. <button onclick={load}>Retry</button></p>
  {:else}
    {#each tags.filter(t => t.name.toLowerCase().includes(query.trim().toLowerCase())) as tag (tag.id)}
      <div class="row">
        <button class="tag" title="Show tagged songs" onclick={() => browse(tag.id)}>
          <i style:background={tag.color ?? "var(--accent)"}></i>
          <span>{tag.name}<small>{tag.songs} {tag.songs === 1 ? "song" : "songs"} · {tag.playlists} {tag.playlists === 1 ? "playlist" : "playlists"}</small></span>
        </button>
        <button aria-label="Edit {tag.name}" onclick={() => edit("Edit tag",tag)}>Edit</button>
        <button aria-label="Merge {tag.name}" disabled={tags.length < 2} onclick={() => edit("Merge",tag)}>Merge</button>
        <button aria-label="Delete {tag.name}" onclick={() => edit("Delete",tag)}>Delete</button>
      </div>
    {:else}
      <p>{query ? "No matching tags." : "Create a tag here or select songs in the library and choose Edit tags."}</p>
    {/each}
  {/if}
</div>
<dialog bind:this={dialog} aria-label="Manage tag">
  <form onsubmit={e => { e.preventDefault(); void submit(); }}>
    {#if mode === "Merge"}
      <h2>Merge “{name}” into…</h2>
      <p>All songs and playlists will use the destination tag. “{name}” will be deleted.</p>
      <select aria-label="Destination tag" bind:value={destination}>
        <option value={0} disabled>Choose a tag</option>
        {#each tags.filter(t => t.id !== selected?.id) as tag (tag.id)}
          <option value={tag.id}>{tag.name}</option>
        {/each}
      </select>
    {:else if mode === "Delete"}
      <h2>Delete “{name}”?</h2>
      <p>This removes the tag from every song and playlist.</p>
    {:else}
      <h2>{mode}</h2>
      <input type="text" aria-label="Tag name" placeholder="Tag name" maxlength="64" bind:value={name} />
      <div class="colors">
        <label>Color <input type="color" aria-label="Tag color" value={color ?? "#77abfa"} oninput={e => color = e.currentTarget.value} /></label>
        <button type="button" disabled={!color} onclick={() => color = null}>{color ? "Reset to default" : "Default color"}</button>
      </div>
    {/if}
    {#if error}<p role="alert">{error}</p>{/if}
    <footer>
      <button type="button" disabled={busy} onclick={() => dialog.close()}>Cancel</button>
      <button class="primary" disabled={busy || !name.trim() || (mode === "Merge" && !destination)}>{mode === "Merge" || mode === "Delete" ? mode : "Save tag"}</button>
    </footer>
  </form>
</dialog>

<style>
  .heading,.row,footer,label,.colors { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  h1 { margin-right: auto; }
  .tags { min-height: 0; flex: 1; overflow: auto; }
  .row { border-bottom: 1px solid var(--line); padding-block: 6px; }
  .tag { flex: 1; min-width: min(170px,100%); justify-content: start; text-align: left; color: inherit; font-size: 16px; gap: 14px; }
  span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  small { display: block; color: var(--muted); font-size: 13px; }
  i { width: 12px; height: 12px; border-radius: 50%; flex: none; }
  input:not([type=color]),select { width: 100%; margin: 16px 0; font: inherit; padding: 10px 12px; background: var(--field); border: 1px solid var(--border); border-radius: 8px; }
  input[type=search] { max-width: 320px; min-width: 0; flex: 1; font-size: 14px; }
  .tiles { display: grid; grid-template-columns: repeat(auto-fill,minmax(min(230px,100%),1fr)); gap: 10px; align-content: start; }
  .tiles p { grid-column: 1/-1; }
  .tiles .row { min-width: 0; background: var(--panel); border: 1px solid var(--line); border-radius: 12px; padding: 8px; gap: 2px; }
  .tiles .tag { flex: 0 0 100%; min-width: 0; }
  .tiles .row button { padding: 8px; }
  .tiles i { width: 22px; height: 22px; }
  footer { margin-top: 20px; justify-content: end; }
  p[role=alert] { color: var(--error); }
</style>
