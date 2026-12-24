<script lang="ts">
  import { commands, type Playlist, type PlaylistEntry, type Tag_Serialize as Tag } from "../bindings";
  import TagEditor from "./TagEditor.svelte";
  import TagFilter from "./TagFilter.svelte";
  import { send } from "../stores/player";
  import Icon from "./Icon.svelte";
  import EntrySong from "./EntrySong.svelte";
  import ViewToggle, { gridPreference } from "./ViewToggle.svelte";
  import CollectionTile from "./CollectionTile.svelte";
  const collections = gridPreference("playlists");
  const songs = gridPreference("playlist-songs");
  import PlaylistDialog from "./PlaylistDialog.svelte";

  let { revision, scanning }: { revision: number; scanning: boolean } = $props();
  let lists = $state.raw<Playlist[]>([]);
  let editor: TagEditor;
  let tags = $state.raw<Tag[]>([]);
  let ids = $state<number[]>([]);
  let all = $state(false);
  let search = $state("");
  let terms = $derived(search.trim().toLowerCase().split(/\s+/));
  function names(list: Playlist) {
    return tags.filter(t => list.tag_ids.includes(t.id)).map(t => t.name).join(" · ");
  }
  let matching = $derived(lists.filter(list => {
    const text = `${list.name} ${names(list)}`.toLowerCase();
    const has = (id: number) => list.tag_ids.includes(id);
    return terms.every(word => text.includes(word)) && (!ids.length || (all ? ids.every(has) : ids.some(has)));
  }));
  let entries = $state.raw<PlaylistEntry[]>([]);
  let id = $state(Number(localStorage.getItem("activePlaylist")) || 0);
  let active = $derived(lists.find(p => p.id === id));
  let checked = $state<number[]>([]);
  let destination: PlaylistDialog;
  let confirm: HTMLDialogElement;
  let mode = $state<"Rename" | "Delete">("Rename");
  let name = $state("");
  let busy = $state(false);
  let loading = $state(true);
  let status = $state("");
  let error = $state("");
  let version = $state(0);
  let dragging = $state<number>();
  let over = $state<number>();

  // Native Windows folder drops take over HTML drag events in WebView2.
  function dragTarget(e: PointerEvent) {
    const list = (e.currentTarget as HTMLElement).closest(".list");
    const row = document.elementFromPoint(e.clientX, e.clientY)?.closest<HTMLElement>("[data-entry-index]");
    return row && list?.contains(row) ? Number(row.dataset.entryIndex) : undefined;
  }

  function open(next: number) {
    id = next;
    localStorage.setItem("activePlaylist", String(next));
    checked = [];
    entries = [];
    error = status = "";
    version++;
  }

  $effect(() => {
    void version;
    void revision;
    const target = id;
    let current = true;
    loading = true;
    Promise.all([commands.getPlaylists(), target ? commands.playlistEntries(target) : [], commands.getTags({Tracks:[]})]).then(([all, rows, available]) => {
      if (!current) return;
      lists = all;
      tags = available;
      entries = rows;
      loading = false;
    }).catch(() => {
      if (current) { loading = false; error = "Couldn’t load playlists."; }
    });
    return () => { current = false; };
  });

  async function run(action: () => Promise<void>) {
    if (busy) return;
    busy = true;
    error = status = "";
    try { await action(); }
    catch (e) {
      error = e === "PlaylistName" ? "Choose a different name."
        : e === "InvalidFile" ? "Choose an M3U or M3U8 file containing local songs, or a supported audio file for relinking."
        : e === "ScanBusy" ? "Wait for the scan to finish."
        : e === "StaleSelection" ? "The selection changed. Refresh and try again."
        : "Couldn’t complete the playlist operation.";
    } finally { busy = false; }
  }

  function edit(action: typeof mode) {
    mode = action;
    name = active?.name ?? "";
    error = "";
    confirm.showModal();
  }

  function submit() {
    void run(async () => {
      if (mode === "Delete") { await commands.deletePlaylist(id); open(0); }
      else { await commands.renamePlaylist(id,name); version++; }
      confirm.close();
    });
  }

  function play(entry: number | null) {
    void send(commands.playContext({ Playlist: { id, entry } }));
  }

  function move(from: number, to: number) {
    if (from === to || loading || busy) return;
    const reordered = [...entries];
    reordered.splice(to,0,reordered.splice(from,1)[0]);
    void run(async () => {
      await commands.reorderPlaylist(id,reordered.map(e => e.id));
      entries = reordered;
    });
  }

  function remove(ids: number[]) {
    void run(async () => {
      await commands.removeEntries(id,ids);
      checked = checked.filter(key => !ids.includes(key));
      version++;
    });
  }

  function addSelected() {
    void destination.open(entries.filter(e => checked.includes(e.id)).map(e => e.track_id));
  }
</script>

<TagEditor bind:this={editor} saved={() => { checked = []; version++; status = "Tags saved."; }} />
<PlaylistDialog bind:this={destination} saved={(next, title) => {
  if (!active) open(next);
  else { checked = []; status = `Added to ${title}`; version++; }
}} />
<dialog bind:this={confirm} aria-label="Edit playlist">
  <form onsubmit={e => { e.preventDefault(); submit(); }}>
    {#if mode === "Delete"}
      <h2>Delete “{active?.name}”?</h2>
      <p>The audio files will stay on disk.</p>
    {:else}
      <h2>Rename playlist</h2>
      <input type="text" aria-label="Playlist name" maxlength="100" bind:value={name} />
    {/if}
    {#if error}<p role="alert">{error}</p>{/if}
    <button type="button" onclick={() => { confirm.close(); error = ""; }}>Cancel</button>
    <button class="primary" disabled={busy || !name.trim()}>{mode}</button>
  </form>
</dialog>

{#if active}
  <button class="back" disabled={busy} onclick={() => open(0)}>← All playlists</button>
  <div class="heading">
    <h1 title={active.name}>{active.name}</h1>
    <button class="primary" disabled={busy || loading || !entries.some(e => !e.unavailable)} onclick={() => play(null)}>
      <Icon name="play" />Play playlist
    </button>
  </div>
  {#if active.tag_ids.length}<p class="labels">{names(active)}</p>{/if}
  <div class="tools">
    {#if checked.length}
      <small>{checked.length} selected</small>
      <button disabled={busy} onclick={() => editor.open({Tracks:[...new Set(entries.filter(e => checked.includes(e.id)).map(e => e.track_id))]})}>Edit song tags</button>
      <button disabled={busy} onclick={addSelected}>Add to playlist</button>
      <button disabled={busy} onclick={() => remove(checked)}>Remove selected</button>
      <button onclick={() => checked = []}>Clear</button>
    {:else}
      <small>{entries.length} {entries.length === 1 ? "song" : "songs"}</small>
      <button disabled={busy} onclick={() => editor.open({Playlist:id})}><Icon name="tags" />Edit tags</button>
      <button disabled={busy} onclick={() => edit("Rename")}>Rename</button>
      <button disabled={busy || !entries.length} onclick={() => run(async () => {
        if (await commands.exportPlaylist(id)) status = "Playlist exported.";
      })}>Export…</button>
      <button disabled={busy} onclick={() => edit("Delete")}>Delete</button>
    {/if}
    <ViewToggle layout={songs} />
  </div>
{:else if !loading}
  <div class="heading">
    <h1>Playlists</h1>
    <button disabled={busy || scanning} onclick={() => run(async () => {
      const imported = await commands.importPlaylist();
      if (imported) open(imported);
    })}>Import…</button>
    <button class="primary" disabled={busy} onclick={() => destination.open([])}><Icon name="add" />New playlist</button>
  </div>
  <div class="tools">
    <input type="search" placeholder="Search playlists and tags" aria-label="Search playlists and tags" bind:value={search} />
    <TagFilter {tags} bind:ids bind:all />
    <ViewToggle layout={collections} />
  </div>
{/if}
{#if error}
  <p role="alert">{error} <button onclick={() => { error = ""; version++; }}>Refresh</button></p>
{:else if status}<p role="status">{status}</p>{/if}
<div class="list" class:tiles={active ? $songs : $collections}>
  {#if loading && !entries.length}
    <p>Loading playlists…</p>
  {:else if active}
    {#each entries as row, i (row.id)}
      <div class="entry" data-entry-index={i} class:over={over === i} class:chosen={checked.includes(row.id)} role="group">
        <span class="grip" role="img" aria-label="Drag to reorder" title="Drag to reorder"
          onpointerdown={e => {
            if (busy || loading || e.button !== 0 || !e.isPrimary) return;
            e.currentTarget.setPointerCapture(e.pointerId);
            dragging = row.id;
          }}
          onpointermove={e => {
            if (dragging !== row.id) return;
            const list = e.currentTarget.closest(".list")!;
            const bounds = list.getBoundingClientRect();
            if (e.clientY < bounds.top + 20) list.scrollTop -= 12;
            if (e.clientY > bounds.bottom - 20) list.scrollTop += 12;
            over = dragTarget(e);
          }}
          onpointerup={e => {
            const to = dragTarget(e);
            if (dragging === row.id && to !== undefined) move(i, to);
          }}
          onlostpointercapture={() => dragging = over = undefined}><Icon name="grip" /></span>
        <input type="checkbox" aria-label="Select {i+1}: {row.title}" value={row.id} bind:group={checked} />
        <EntrySong id={row.track_id} number={i+1} title={row.title} artist={row.artist} tile={$songs}
          unavailable={row.unavailable} path={row.path} play={() => play(row.id)} />
        {#if row.unavailable}
          <button disabled={busy || scanning} title="Choose a replacement for this song in all playlists"
            onclick={() => run(async () => {
              if (await commands.relinkTrack(row.track_id)) { status = "Song relinked in all playlists."; version++; }
            })}>Relink…</button>
        {/if}
        <button class="arrow" disabled={busy || !i} aria-label="Move {i+1} up" onclick={() => move(i,i-1)}><Icon name="up" /></button>
        <button class="arrow" disabled={busy || i === entries.length-1} aria-label="Move {i+1} down" onclick={() => move(i,i+1)}><Icon name="down" /></button>
        <button disabled={busy} aria-label="Remove {i+1}: {row.title}" onclick={() => remove([row.id])}><Icon name="close" /></button>
      </div>
    {:else}
      <p>Choose songs in your library and select <strong>Add to playlist</strong>.</p>
    {/each}
  {:else}
    {#each matching as list (list.id)}
      {#if $collections}
        <CollectionTile name={list.name} subtitle={names(list)} count={list.count} cover={list.cover_id}
          kind="playlists" disabled={busy} open={() => open(list.id)} />
      {:else}
        <button class="playlist" disabled={busy} onclick={() => open(list.id)}>
          <Icon name="playlists" /><span>{list.name}{#if list.tag_ids.length}<small>{names(list)}</small>{/if}</span>
          <small>{list.count} {list.count === 1 ? "song" : "songs"}</small><Icon name="right" />
        </button>
      {/if}
    {:else}
      <p>{lists.length ? "No playlists match this filter." : "Create your first playlist or import a local M3U or M3U8 file."}</p>
    {/each}
  {/if}
</div>

<style>
  .labels { margin: 0 0 10px; color: var(--accent); font-size: 13px; overflow-wrap: anywhere; }
  input[type=search] { font: inherit; font-size: 14px; padding: 9px 12px; border-radius: 9px; border: 1px solid var(--border); background: var(--field); }
  .heading,.tools,.entry { display: flex; align-items: center; gap: 6px; }
  .heading,.tools { flex-wrap: wrap; margin-bottom: 12px; }
  h1,.tools small { margin-right: auto; }
  h1,span,small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .back { align-self: start; padding-left: 0; color: var(--accent); }
  .list { flex: 1; overflow-y: auto; min-height: 0; }
  .playlist,.entry { border-bottom: 1px solid var(--line); }
  .playlist { width: 100%; font-size: 16px; color: var(--accent); padding: 18px 10px; gap: 16px; }
  .playlist span { flex: 1; text-align: left; color: var(--text); }
  .entry.over { box-shadow: inset 0 2px var(--accent); }
  .entry.chosen { background: color-mix(in srgb, var(--accent) 10%, transparent); }
  .entry button { padding: 8px; }
  .grip { display: flex; cursor: grab; padding-block: 12px; color: var(--muted); touch-action: none; user-select: none; }
  small { display: block; color: var(--muted); font-size: 13px; }
  input[type=checkbox] { accent-color: var(--accent); }
  input[type=text] { display: block; margin-block: 20px; width: 100%; font: inherit; padding: 10px; }
  p[role=alert] { color: var(--error); }
  @media(max-width: 660px) {
    .entry { gap: 0; flex-wrap: wrap; }
    .entry button { padding: 4px; }
  }
  .tiles { display: grid; grid-template-columns: repeat(auto-fill,minmax(min(178px,100%),1fr)); align-content: start; }
  .tiles p { grid-column: 1/-1; }
  .tiles .entry { min-width: 0; padding: 8px; gap: 3px; border: none; border-radius: 12px; flex-wrap: wrap; align-content: start; }
  .tiles .entry :global(.song) { order: -1; }
  .tiles .entry button { padding: 5px; }
  .tiles .grip { padding: 7px 2px; }
  .tiles .entry.over { box-shadow: inset 2px 0 var(--accent); }
</style>
