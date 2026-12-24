<script lang="ts">
  import { commands, type Tag_Serialize as Tag, type TagTarget } from "../bindings";
  import Icon from "./Icon.svelte";

  let { saved }: { saved: () => void } = $props();
  let dialog: HTMLDialogElement;
  let target = $state.raw<TagTarget>({ Tracks: [] });
  let total = $derived(target.Tracks?.length ?? 1);
  let tags = $state.raw<Tag[]>([]);
  let add = $state<number[]>([]);
  let remove = $state<number[]>([]);
  let create = $state<string[]>([]);
  let search = $state("");
  let query = $derived(search.trim().toLowerCase());
  let error = $state("");
  let busy = $state(false);
  let assigned = $derived(tags.filter(t => t.assigned || add.includes(t.id)));
  let suggestions = $derived(tags.filter(t => !t.assigned && !add.includes(t.id) && t.name.toLowerCase().includes(query)));
  let canCreate = $derived(query && !tags.some(t => t.name.toLowerCase() === query) && !create.some(n => n.toLowerCase() === query));

  export async function open(selection: TagTarget) {
    if (busy) return;
    target = selection;
    search = error = "";
    add = [];
    remove = [];
    create = [];
    tags = [];
    busy = true;
    dialog.showModal();
    try { tags = await commands.getTags(target); }
    catch { error = "Couldn’t load tags. Close and try again."; }
    finally { busy = false; }
  }

  function assign(id: number) {
    remove = remove.filter(n => n !== id);
    add.push(id);
    search = "";
  }

  function reset(id: number) {
    add = add.filter(n => n !== id);
    remove = remove.filter(n => n !== id);
  }

  function accept() {
    const match = suggestions.find(t => t.name.toLowerCase() === query);
    if (match) assign(match.id);
    else if (canCreate) {
      create.push(search.trim());
      search = "";
    }
  }

  async function save() {
    busy = true;
    error = "";
    try {
      await commands.editTags(target,{add,remove,create:create.map(name => ({name,color:null}))});
      dialog.close();
      saved();
    } catch (e) {
      error = e === "InvalidTag" ? "Choose a different tag name." : "Couldn’t apply these changes. Reopen the editor and try again.";
    } finally { busy = false; }
  }
</script>

<dialog bind:this={dialog} aria-label="Edit tags">
  <h2>{target.Tracks ? `Tags for ${total} ${total === 1 ? "song" : "songs"}` : "Playlist tags"}</h2>
  <p>Changes stay in Tunebox. Audio files are untouched.</p>
  <div class="assigned">
    {#each assigned as tag (tag.id)}
      {@const adding = add.includes(tag.id)}
      {@const removing = remove.includes(tag.id)}
      <div class:removing>
        <i style:background={tag.color ?? "var(--accent)"}></i><span>{tag.name}</span>
        {#if removing || adding}
          <small>{removing ? "Removing" : "Adding"}</small>
          <button onclick={() => reset(tag.id)}>Undo</button>
        {:else}
          {#if tag.assigned < total}
            <small>{tag.assigned}/{total}</small>
            <button onclick={() => assign(tag.id)}>Add to all</button>
          {/if}
          <button aria-label="Remove {tag.name}" title="Remove from selection" onclick={() => remove.push(tag.id)}><Icon name="close" /></button>
        {/if}
      </div>
    {/each}
    {#each create as name}
      <div><span>{name}</span><small>New</small><button aria-label="Remove {name}" onclick={() => create = create.filter(n => n !== name)}><Icon name="close" /></button></div>
    {/each}
    {#if !assigned.length && !create.length}<p>{busy ? "Loading…" : "No tags assigned"}</p>{/if}
  </div>
  <form onsubmit={e => { e.preventDefault(); accept(); }}>
    <input type="search" maxlength="64" aria-label="Find or create tag" placeholder="Find or create a tag" disabled={busy || !!error} bind:value={search} />
    {#if canCreate}<button disabled={busy}><Icon name="add" />Create tag</button>{/if}
  </form>
  <div class="suggestions">
    {#each suggestions as tag (tag.id)}
      <button onclick={() => assign(tag.id)}><i style:background={tag.color ?? "var(--accent)"}></i>{tag.name}</button>
    {/each}
  </div>
  {#if error}<p role="alert">{error}</p>{/if}
  <footer>
    <button disabled={busy} onclick={() => dialog.close()}>Cancel</button>
    <button class="primary" disabled={busy || !(add.length || remove.length || create.length)} onclick={save}>Save tags</button>
  </footer>
</dialog>

<style>
  dialog { width: min(555px,90vw); }
  p,small { color: var(--muted); font-size: 13px; }
  form,footer,.assigned div,.suggestions { display: flex; gap: 8px; align-items: center; }
  .assigned,.suggestions { max-height: 21vh; overflow: auto; }
  .assigned div { border-bottom: 1px solid var(--line); }
  .assigned p { margin: 8px 0; }
  span { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  .removing span { text-decoration: line-through; color: var(--muted); }
  i { width: 10px; height: 10px; border-radius: 50%; flex: none; }
  form { margin: 16px 0 8px; }
  input { flex: 1; min-width: 0; background: var(--main); border: 1px solid var(--border); border-radius: 8px; color: inherit; padding: 11px; font: inherit; }
  .suggestions { flex-wrap: wrap; }
  .suggestions button { background: var(--hover); overflow-wrap: anywhere; }
  footer { justify-content: end; margin-top: 20px; }
  p[role=alert] { color: var(--error); }
</style>
