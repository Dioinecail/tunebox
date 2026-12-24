<script lang="ts">
  import { untrack } from "svelte";
  import { commands, type Playlist, type PlaylistEntry, type Tag_Serialize as Tag } from "../bindings";
  import { dialog, say } from "../desk";
  import { openMenu, type Target } from "../menu";
  import TagFilter from "./TagFilter.svelte";
  import { send } from "../stores/player";
  import { loadPlaylists, openPlaylist, playlists } from "../stores/playlists";
  import { halo } from "../motion";
  import Icon from "./Icon.svelte";
  import EntrySong from "./EntrySong.svelte";
  import ViewToggle, { gridPreference } from "./ViewToggle.svelte";
  import CollectionTile from "./CollectionTile.svelte";
  const collections = gridPreference("playlists");
  const songs = gridPreference("playlist-songs");

  let { revision, scanning }: { revision: number; scanning: boolean } = $props();
  let lists = $derived($playlists);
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
  let id = $derived($openPlaylist);
  let active = $derived(lists.find(p => p.id === id));
  let checked = $state<number[]>([]);
  let busy = $state(false);
  let loading = $state(true);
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
    openPlaylist.set(next);
    version++;
  }

  // The side panel can switch playlists too.
  $effect.pre(() => {
    void id;
    untrack(() => {
      checked = [];
      entries = [];
      error = "";
    });
  });

  $effect(() => {
    void version;
    void revision;
    const target = id;
    let current = true;
    loading = true;
    Promise.all([loadPlaylists(), target ? commands.playlistEntries(target) : [], commands.getTags({Tracks:[]})]).then(([, rows, available]) => {
      if (!current) return;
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
    error = "";
    try { await action(); }
    catch (e) {
      error = e === "PlaylistName" ? "Choose a different name."
        : e === "InvalidFile" ? "Choose an M3U, M3U8 or MusicBee playlist with songs on this computer, or a supported audio file for relinking."
        : e === "ScanBusy" ? "Wait for the scan to finish."
        : e === "StaleSelection" ? "The selection changed. Refresh and try again."
        : "Couldn’t complete the playlist operation.";
    } finally { busy = false; }
  }

  const about = (list: Playlist): Target => ({ kind: "playlist", id: list.id, name: list.name, count: list.count, cover: list.cover_id });

  function play(entry: number | null) {
    void send(commands.playContext({ Playlist: { id, entry } }));
  }

  function move(from: number, to: number) {
    if (from === to || loading || busy) return;
    const reordered = [...entries];
    reordered.splice(to,0,reordered.splice(from,1)[0]);
    const target = id;
    void run(async () => {
      await commands.reorderPlaylist(target,reordered.map(e => e.id));
      if (id === target) entries = reordered;
    });
  }

  function remove(ids: number[]) {
    void run(async () => {
      await commands.removeEntries(id,ids);
      checked = checked.filter(key => !ids.includes(key));
      version++;
    });
  }

  const done = () => checked = [];
  const selection = () => entries.filter(e => checked.includes(e.id)).map(e => e.track_id);
  const chosen = (row: PlaylistEntry): Target | undefined => checked.length > 1 && checked.includes(row.id)
    ? { kind: "songs", ids: [...new Set(selection())], title: "Selected songs", done } : undefined;
</script>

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
      <button disabled={busy} onclick={() => dialog.set({ at: "playlist", ids: selection(), done })}>Add to playlist</button>
      <button disabled={busy} onclick={() => dialog.set({ at: "edit", ids: [...new Set(selection())], done })}>Edit file tags</button>
      <button disabled={busy} onclick={() => dialog.set({ at: "tags", target: { Tracks: [...new Set(selection())] }, done })}>Custom tags</button>
      <button disabled={busy} onclick={() => remove(checked)}>Remove selected</button>
      <button onclick={() => checked = []}>Clear</button>
    {:else}
      <small>{entries.length} {entries.length === 1 ? "song" : "songs"}</small>
      <button disabled={busy} onclick={() => dialog.set({ at: "tags", target: { Playlist: id } })}><Icon name="tags" />Custom tags</button>
      <button disabled={busy} onclick={() => dialog.set({ at: "rename", id, name: active!.name })}>Rename</button>
      <button disabled={busy || !entries.length} onclick={() => run(async () => {
        if (await commands.exportPlaylist(id)) say("Playlist exported");
      })}>Export…</button>
      <button disabled={busy} onclick={() => dialog.set({ at: "delete", id, name: active!.name })}>Delete</button>
    {/if}
    <ViewToggle layout={songs} />
  </div>
{:else if !loading}
  <div class="heading">
    <h1>Playlists</h1>
    <button disabled={busy || scanning} onclick={() => run(async () => {
      const imported = await commands.importPlaylist();
      if (imported) open(imported);
    })}>Import file…</button>
    <button disabled={busy || scanning} onclick={() => dialog.set({ at: "musicbee" })}><Icon name="import" />Import from MusicBee…</button>
    <button class="primary" disabled={busy} onclick={() => dialog.set({ at: "playlist", ids: [] })}><Icon name="add" />New playlist</button>
  </div>
  <div class="tools">
    <input type="search" placeholder="Search playlists and tags" aria-label="Search playlists and tags" bind:value={search} />
    <TagFilter {tags} bind:ids bind:all />
    <ViewToggle layout={collections} />
  </div>
{/if}
{#if error}
  <p role="alert">{error} <button onclick={() => { error = ""; version++; }}>Refresh</button></p>
{/if}
<div class="list" class:tiles={active ? $songs : $collections} use:halo>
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
          unavailable={row.unavailable} path={row.path} play={() => play(row.id)} target={chosen(row)} />
        {#if row.unavailable}
          <button disabled={busy || scanning} title="Choose a replacement for this song in all playlists"
            onclick={() => run(async () => {
              if (await commands.relinkTrack(row.track_id)) say("Song relinked in all playlists")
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
          kind="playlists" disabled={busy} open={() => open(list.id)} menu={e => openMenu(e, about(list))}
          play={list.count ? () => send(commands.playContext({ Playlist: { id: list.id, entry: null } })) : undefined} />
      {:else}
        <button class="playlist" disabled={busy} onclick={() => open(list.id)} oncontextmenu={e => openMenu(e, about(list))}>
          <Icon name="playlists" /><span>{list.name}{#if list.tag_ids.length}<small>{names(list)}</small>{/if}</span>
          <small>{list.count} {list.count === 1 ? "song" : "songs"}</small><Icon name="right" />
        </button>
      {/if}
    {:else}
      <p>{lists.length ? "No playlists match this filter." : "Create your first playlist or import one from MusicBee or an M3U file."}</p>
    {/each}
  {/if}
</div>

<style>
  .labels { margin: 0 0 10px; color: var(--link); font-size: 13px; overflow-wrap: anywhere; }
  .heading,.tools,.entry { display: flex; align-items: center; gap: 6px; }
  .heading,.tools { flex-wrap: wrap; margin-bottom: 12px; }
  h1,.tools small { margin-right: auto; }
  h1,span,small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .back { align-self: start; padding-left: 0; color: var(--link); }
  .list { flex: 1; overflow-y: auto; min-height: 0; }
  .playlist,.entry { border-bottom: 1px solid var(--line); }
  .playlist { width: 100%; font-size: 16px; color: var(--link); padding: 18px 10px; gap: 16px; }
  .playlist span { flex: 1; text-align: left; color: var(--text); }
  .entry.over { box-shadow: inset 0 2px var(--primary); }
  .entry.chosen { background: color-mix(in srgb, var(--primary) 10%, transparent); }
  .entry button { padding: 8px; }
  .grip { display: flex; cursor: grab; padding-block: 12px; color: var(--muted); touch-action: none; user-select: none; }
  small { display: block; color: var(--muted); font-size: 13px; }
  input[type=checkbox] { accent-color: var(--primary); }
  p[role=alert] { color: var(--warn); }
  @media(max-width: 660px) {
    .entry { gap: 0; flex-wrap: wrap; }
    .entry button { padding: 4px; }
  }
  .tiles { display: grid; grid-template-columns: repeat(auto-fill,minmax(min(160px,100%),1fr)); gap: 22px 18px; align-content: start; padding-top: 6px; }
  .tiles p { grid-column: 1/-1; }
  .tiles .entry { min-width: 0; padding: 8px; gap: 3px; border: none; border-radius: 12px; flex-wrap: wrap; align-content: start; }
  .tiles .entry :global(.song) { order: -1; }
  .tiles .entry button { padding: 5px; }
  .tiles .grip { padding: 7px 2px; }
  .tiles .entry.over { box-shadow: inset 2px 0 var(--primary); }
</style>
