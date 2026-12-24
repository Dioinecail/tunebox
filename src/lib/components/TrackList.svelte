<script lang="ts">
  import { onMount, untrack, tick } from "svelte";
  import ViewToggle, { gridPreference } from "./ViewToggle.svelte";
  import { commands, type Group, type Sort, type Tag_Serialize as Tag, type Track_Serialize as Track, type TrackDetail_Serialize as Detail } from "../bindings";
  import TagEditor from "./TagEditor.svelte";
  import TagFilter from "./TagFilter.svelte";
  import Icon from "./Icon.svelte";
  import Cover from "./Cover.svelte";
  import GridLabel from "./GridLabel.svelte";
  import GroupLink from "./GroupLink.svelte";
  import PlaylistDialog from "./PlaylistDialog.svelte";
  import { SvelteMap } from "svelte/reactivity";
  const checked = new SvelteMap<number,number>();
  let destination: PlaylistDialog;
  let message = $state("");

  function addSelection() {
    void destination.open([...checked].sort((a,b) => a[1]-b[1]).map(([id]) => id));
  }

  async function relink(id: number) {
    menu.close();
    try {
      if (await commands.relinkTrack(id)) { refresh(); message = "Song relinked."; }
    } catch { message = "Couldn’t relink this file. Rescan and try again."; }
  }
  import { player, send } from "../stores/player";
  import { halo } from "../motion";

  let activeId = $derived($player?.track?.id);
  let playing = $derived($player?.status === "Playing");
  let selected = $state<number>();
  let menu: HTMLDialogElement;
  let target = $state<Track>();

  function play(id: number) {
    selected = id;
    void send(commands.playContext({ View: { view, start: id } }));
  }

  function actions(track: Track) {
    target = track;
    menu.showModal();
  }

  let { folder, subfolder, group, revision, scanning, refresh, initialTag }: {
    initialTag?: number;
    refresh: () => void;
    folder: number | null; subfolder: string; group: Group | null; revision: number; scanning: boolean
  } = $props();
  let editor: TagEditor;
  let tags = $state.raw<Tag[]>([]);
  let tagIds = $state<number[]>(untrack(() => initialTag ? [initialTag] : []));
  let matchAll = $state(false);
  async function loadTags() {
    try { tags = await commands.getTags({ Tracks: [] }); }
    catch { message = "Couldn’t load tags."; }
  }
  onMount(() => { void loadTags(); });
  async function selectAll() {
    const current = view;
    try {
      const ids = await commands.getTrackIds(current);
      if (current !== view) return;
      checked.clear();
      ids.forEach((id,i) => checked.set(id,i));
    } catch { message = "Couldn’t select all songs."; }
  }
  const sorts: Record<Sort,string> = {
    Title:"Title", Artist:"Artist", Album:"Album", Genre:"Genre", Year:"Year", Added:"Date added", Modified:"Date modified", Tag:"Tags"
  };
  // Library keys this component by the current screen and selection.
  const section = untrack(() => group?.kind ?? (folder ? "Folders" : "All"));
  const pref = `sort:${section}`;
  const tiles = gridPreference(`tracks:${section}`);
  const saved = localStorage.getItem(pref)?.split(":");
  let sort = $state<Sort>(saved && Object.keys(sorts).includes(saved[0]) ? saved[0] as Sort :
    untrack(() => group?.kind === "Album" ? "Album" : "Title"));
  let descending = $state(saved?.[1] === "desc");
  let column = $derived(sort === "Artist" || sort === "Title" ? "Album" : sort);
  const date = new Intl.DateTimeFormat();
  function value(track: Track) {
    switch (column) {
      case "Genre": return track.genre;
      case "Tag": return track.custom_tags.split("\n").join(" · ");
      case "Year": return track.year?.toString();
      case "Added": return date.format((track.date_added ?? 0)*1000);
      case "Modified": return date.format((track.modified ?? 0)*1000);
      default: return track.album;
    }
  }
  let width = $state(0);
  let columns = $derived($tiles ? Math.max(1, Math.floor(width / 158)) : 1);
  let rowHeight = $derived($tiles ? Math.floor(width / columns) + 76 : 52);
  let search = $state("");
  let query = $state("");
  let view = $derived({ folder, subfolder, group, query, sort, descending, tag_ids: tagIds, match_all: matchAll });
  let retry = $state(0);
  let total = $state<number>();
  let scroll = $state(0);
  let height = $state(0);
  let list: HTMLDivElement;
  let first = $derived(Math.floor(scroll / rowHeight) * columns);
  // Leave room for the visible cards and a partially visible last row within
  // the backend's 250-song request limit, even on a large display.
  let visible = $derived((Math.ceil(height / rowHeight) + 1) * columns);
  let page = $derived(Math.max(1, Math.min(50, Math.floor((250 - visible) / 3))));
  let start = $derived(Math.max(0, Math.floor(first / page) * page - page));
  let limit = $derived(Math.min(250, 3 * page + visible));
  let rows = $state.raw<Track[]>([]);
  let offset = $state(0);
  let failure = $state("");
  let dialog: HTMLDialogElement;
  let detail = $state<Detail | null>();

  // Anchor the first visible song when the layout or number of columns changes.
  let previous: { columns: number; rowHeight: number } | undefined;
  $effect.pre(() => {
    const before = previous;
    previous = { columns, rowHeight };
    if (!before || !list) return;
    const index = Math.floor(untrack(() => scroll) / before.rowHeight) * before.columns;
    const top = Math.floor(index / columns) * rowHeight;
    let live = true;
    void tick().then(() => {
      if (live && list) {
        list.scrollTop = top;
        scroll = list.scrollTop;
      }
    });
    return () => { live = false; };
  });

  $effect(() => {
    const value = search.trim();
    if (value === query) return;
    const timer = setTimeout(() => {
      query = value;
    }, 180);
    return () => clearTimeout(timer);
  });

  $effect(() => {
    void view;
    localStorage.setItem(pref, `${sort}:${descending ? "desc" : "asc"}`);
    list.scrollTop = scroll = 0;
    checked.clear();
    message = "";
    total = undefined;
    rows = [];
  });

  $effect(() => {
    // Count and window requests share the same filter. Ignore stale replies.
    void revision;
    void retry;
    let current = true;
    failure = "";
    commands.countTracks(view).then(count => {
      if (current) total = count;
    }).catch(() => { if (current) failure = "Couldn’t count songs."; });
    return () => { current = false; };
  });

  $effect(() => {
    void revision;
    void retry;
    const from = start;
    let current = true;
    commands.getTracks(view, from, limit).then(tracks => {
      if (!current) return;
      rows = tracks;
      offset = from;
    }).catch(() => { if (current) failure = "Couldn’t load songs."; });
    return () => { current = false; };
  });

  async function inspect(id: number) {
    detail = undefined;
    dialog.showModal();
    try {
      detail = await commands.getTrackDetail(id);
    } catch {
      detail = null;
    }
  }

  function duration(ms: number | null) {
    if (!ms) return "—";
    const seconds = Math.round(ms / 1000);
    return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
  }
</script>

<div class="tools">
  <label>
    <Icon name="search" />
    <input type="search" placeholder="Search songs and tags" aria-label="Search songs and tags" bind:value={search} />
  </label>
  <TagFilter {tags} bind:ids={tagIds} bind:all={matchAll} />
  <div class="sorting">
    <select aria-label="Sort songs by" bind:value={sort}>
      {#each Object.entries(sorts) as [key, label]}<option value={key}>{label}</option>{/each}
    </select>
    <button aria-label={descending ? "Sort ascending" : "Sort descending"}
      title={descending ? "Descending" : "Ascending"} onclick={() => descending = !descending}>
      <Icon name={descending ? "down" : "up"} />
    </button>
  </div>
  <span class="count">{total === undefined ? "" : `${total.toLocaleString()} ${total === 1 ? "song" : "songs"}`}</span>
  <ViewToggle layout={tiles} />
  <button class="play-all" disabled={!total || search.trim() !== query} onclick={() => send(commands.playContext({ View: { view, start: null } }))}>
    <Icon name="play" />{query || tagIds.length ? "Play results" : folder ? "Play folder" : "Play all"}
  </button>
</div>
<PlaylistDialog bind:this={destination} saved={(_,name) => { checked.clear(); message = `Added to ${name}`; }} />
<TagEditor bind:this={editor} saved={() => {
  checked.clear(); message = "Tags saved."; refresh(); void loadTags();
}} />
{#if checked.size}
  <div class="selection">
    {checked.size} selected
    {#if total && total > checked.size}<button onclick={selectAll}>Select all {total}</button>{/if}
    <button onclick={() => editor.open({ Tracks: [...checked.keys()] })}><Icon name="tags" />Edit tags</button>
    <button onclick={addSelection}><Icon name="playlists" />Add to playlist</button>
    <button onclick={() => checked.clear()}>Clear</button>
  </div>
{:else if message}
  <div class="selection" role="status"><span>{message}</span><button aria-label="Dismiss" onclick={() => message = ""}><Icon name="close" /></button></div>
{/if}
{#if !$tiles}
  <div class="grid columns" aria-hidden="true">
    <span>Title</span><span>Artist</span><span class="album">{sorts[column]}</span><Icon name="clock" />
  </div>
{/if}
<!-- svelte-ignore a11y_no_noninteractive_tabindex (Keyboard users need to scroll the virtual viewport independently of individual rows.) -->
<div class="list" role="region" aria-label="Songs" tabindex="0"
  use:halo bind:this={list} bind:clientWidth={width} bind:clientHeight={height} onscroll={() => scroll = list.scrollTop}>
  {#if failure}
    <p>{failure} <button onclick={() => retry++}>Retry</button></p>
  {:else if total === undefined}
    <p class="wait">Loading songs…</p>
  {:else if !total}
    <p>{query || tagIds.length ? "No songs match this filter." : scanning ? "Looking for music…" : "No audio files found. Add music to the folder and rescan."}</p>
  {:else}
    <div class="space" style:height="{Math.ceil(total / columns) * rowHeight}px">
      <div class="window" class:tiles={$tiles} style:top="{Math.floor(offset / columns) * rowHeight}px"
        style:grid-template-columns="repeat({columns}, minmax(0, 1fr))">
        {#each rows as track, i (track.id)}
          {@const current = activeId === track.id}
          <div class="row" class:missing={track.missing} class:current class:selected={selected === track.id}
            style:grid-column={i === 0 ? offset % columns + 1 : undefined} style:height="{rowHeight}px">
            <input type="checkbox" aria-label="Select {track.title}" checked={checked.has(track.id)}
              onchange={e => { if (e.currentTarget.checked) checked.set(track.id, offset+i); else checked.delete(track.id); }} />
            <button class="action" class:halo={$tiles} disabled={track.missing}
              aria-label="{current && playing ? 'Pause' : 'Play'} {track.title}"
              onclick={() => current ? send(playing ? commands.pause() : commands.resume()) : play(track.id)}>
              <Cover id={track.id} size={34} tile={$tiles} />
              <span class="overlay"><Icon name={current && playing ? "pause" : "play"} /></span>
            </button>
            <div class="grid song" role="group" oncontextmenu={e => { e.preventDefault(); actions(track); }}>
              <button class="title" title={track.title} aria-pressed={selected === track.id}
                onclick={e => {
                  selected = track.id;
                  if (e.detail === 0) track.missing ? inspect(track.id) : play(track.id);
                }}
                ondblclick={() => track.missing ? inspect(track.id) : play(track.id)}>
                {#snippet songTitle()}
                  {#if track.missing}<em>Missing</em>{:else if track.tag_error}<em>Tag error</em>{/if}
                  {track.title}
                {/snippet}
                {#if $tiles}<GridLabel>{@render songTitle()}</GridLabel>{:else}<span>{@render songTitle()}</span>{/if}
              </button>
              <GroupLink name={track.artist} tile={$tiles} />
              <span class="album" title={value(track) ?? ""}>
                {#if column === "Album" && track.album}
                  <GroupLink name={track.album} artists="" tile={$tiles} />
                {:else}
                  {value(track) || "—"}
                {/if}
              </span>
              <span class="duration">{duration(track.duration_ms)}</span>
            </div>
            <button class="action" title="Song actions" aria-label="Actions for {track.title}" onclick={() => actions(track)}>
              <Icon name="more" />
            </button>
          </div>
        {/each}
      </div>
    </div>
  {/if}
</div>

<dialog bind:this={menu} class="actions" aria-label="Song actions">
  <button class="close" aria-label="Close actions" onclick={() => menu.close()}><Icon name="close" /></button>
  {#if target}
    {@const song = target}
    <h2>{song.title}</h2>
    <p><GroupLink name={song.artist} close={() => menu.close()} /></p>
    <button onclick={() => { menu.close(); void editor.open({ Tracks:[song.id] }); }}><Icon name="tags" />Edit tags</button>
    <button onclick={() => { menu.close(); void destination.open([song.id]); }}><Icon name="playlists" />Add to playlist</button>
    {#if song.missing}<button disabled={scanning} onclick={() => relink(song.id)}><Icon name="folder" />Relink file…</button>{/if}
    <button disabled={song.missing} onclick={() => { menu.close(); void send(commands.playTrack(song.id)); }}><Icon name="play" />Play only this song</button>
    {#if song.album}
      <button onclick={() => { menu.close(); void send(commands.playContext({ Album: song.id })); }}><Icon name="music" />Play album</button>
    {/if}
    <button disabled={song.missing} onclick={() => { menu.close(); void send(commands.queueAdd(song.id, true)); }}><Icon name="next" />Play next</button>
    <button disabled={song.missing} onclick={() => { menu.close(); void send(commands.queueAdd(song.id, false)); }}><Icon name="add" />Add to queue</button>
    <button onclick={() => { menu.close(); void inspect(song.id); }}><Icon name="info" />Song details</button>
  {/if}
</dialog>

<dialog bind:this={dialog} aria-label="Song details">
  <button class="close" aria-label="Close details" onclick={() => dialog.close()}><Icon name="close" /></button>
  {#if detail}
    <h2>{detail.track.title}</h2>
    <p><GroupLink name={detail.track.artist} close={() => dialog.close()} /></p>
    {#if detail.track.missing}<p>This file is missing.</p>{/if}
    {#if detail.track.tag_error}<p>Couldn’t read tags: {detail.track.tag_error}</p>{/if}
    <dl>
      <dt>Custom tags</dt><dd>{detail.track.custom_tags.split("\n").join(" · ") || "—"}</dd>
      <dt>Album</dt><dd>
        {#if detail.track.album}
          <GroupLink name={detail.track.album} artists="" close={() => dialog.close()} />
        {:else}—{/if}
      </dd>
      <dt>Album artist</dt><dd>{detail.album_artist || "—"}</dd>
      <dt>Track / disc</dt><dd>{detail.track_no ?? "—"} / {detail.disc_no ?? "—"}</dd>
      <dt>Genre</dt><dd>{detail.genre || "—"}</dd>
      <dt>Release year</dt><dd>{detail.year ?? "—"}</dd>
      <dt>Duration</dt><dd>{duration(detail.track.duration_ms)}</dd>
      <dt>Added</dt><dd>{new Date((detail.date_added ?? 0) * 1000).toLocaleString()}</dd>
      <dt>Modified</dt><dd>{new Date((detail.modified ?? 0) * 1000).toLocaleString()}</dd>
      <dt>Size</dt><dd>{detail.size?.toLocaleString()} bytes</dd>
      <dt>File</dt><dd>{detail.path}</dd>
    </dl>
  {:else}
    <p>{detail === null ? "Couldn’t load this song." : "Loading…"}</p>
  {/if}
</dialog>

<style>
  .actions { width: min(320px, 75vw); }
  .actions button:not(.close) { display: flex; width: 100%; justify-content: start; gap: 14px; }
  .play-all { color: var(--link); margin-left: auto; }
  .sorting { display: flex; align-items: center; border: 1px solid var(--line); border-radius: 9px; }
  .sorting button { padding: 8px; color: var(--link); }
  select { background-color: transparent; border: none; padding-block: 9px; box-shadow: none !important; }
  .tools, label { display: flex; align-items: center; gap: 10px; color: var(--muted); font-size: 13px; }
  .tools { margin: 14px 0; justify-content: space-between; flex-wrap: wrap; }
  label { box-sizing: border-box; flex: 1 1 120px; max-width: 340px; min-width: 0; background: var(--field); border-radius: 9px; border: 1px solid var(--line); padding: 8px 12px; }
  label input[type=search] { width: 100%; padding: 0; border: 0; border-radius: 0; background: none; box-shadow: none; }
  label:focus-within { border-color: var(--primary); }
  input { background: transparent; min-width: 0; border: none; font: 500 14px var(--font); outline: none; }
  .count { min-width: 80px; }
  .list { overflow: auto; flex: 1; min-height: 0; scrollbar-gutter: stable; overflow-anchor: none; }
  .space { position: relative; overflow: hidden; }
  .window { position: absolute; width: 100%; left: 0; }
  .grid {
    display: grid; grid-template-columns: minmax(0,1.5fr) minmax(0,1fr) minmax(0,1fr) 55px;
    gap: 16px; align-items: center; padding: 0 12px; text-align: left;
  }
  .selection { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; color: var(--link); font-size: 13px; }
  .row input { accent-color: var(--primary); width: 15px; height: 15px; margin: 0 5px; flex: none; outline: revert; }
  .columns { font-size: 12px; color: var(--muted); height: 38px; border-bottom: 1px solid var(--line); margin-inline: 59px 42px; }
  .columns :global(svg) { justify-self: end; margin-right: 8px; }
  .row { display: flex; align-items: center; box-sizing: border-box; border-bottom: 1px solid var(--line); }
  .row:hover, .row.selected { background: var(--raised); }
  .row.current { background: var(--wash); }
  .current .title, .current .action:first-child { color: var(--live); }
  .song { position: relative; height: 100%; flex: 1; min-width: 0; font-size: 14px; color: var(--muted); }
  .title:hover:enabled { background: transparent; }
  /* Keep the row's play/selection target underneath the two navigation buttons. */
  .title::before { content: ""; position: absolute; inset: 0; }
  .action { width: 34px; padding: 8px; color: var(--muted); }
  .action > :global(svg), .overlay :global(svg) { width: 15px; }
  .action:hover:enabled { color: var(--link); }
  .row .action:first-of-type { position: relative; padding: 0; flex: none; }
  .overlay { position: absolute; inset: 0; display: grid; place-items: center; opacity: 0; background: #05070daa; color: white; border-radius: 6px; }
  .current .overlay, .row:hover .overlay, .action:focus-visible .overlay { opacity: 1; }
  span { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .title { color: var(--text); justify-content: start; min-width: 0; padding: 0; }
  .duration { text-align: right; font-variant-numeric: tabular-nums; font-size: 13px; }
  .missing { opacity: .65; }
  em { font-style: normal; font-size: 12px; margin-right: 5px; color: var(--warn); }
  dl { display: grid; grid-template-columns: 105px minmax(0,1fr); gap: 12px; font-size: 14px; }
  dt { color: var(--muted); }
  dd { margin: 0; }
  @media(max-width: 810px) {
    .grid { grid-template-columns: minmax(0,1.3fr) minmax(0,1fr) 45px; gap: 8px; padding-inline: 4px; }
    .album { display: none; }
  }
  .tiles { display: grid; }
  .tiles .row { min-width: 0; position: relative; flex-direction: column; padding: 8px; border: none; border-radius: 12px; align-items: stretch; }
  .tiles .row:has(input:checked), .tiles .current { background: color-mix(in srgb,var(--primary) 13%,transparent); }
  .tiles .row input { position: absolute; top: 16px; left: 12px; z-index: 1; filter: drop-shadow(0 1px 3px #0009); }
  .tiles .row .action:first-of-type { width: 100%; border-radius: 12px; }
  .tiles .overlay {
    inset: auto 9px 9px auto;
    z-index: 4;
    width: 38px;
    height: 38px;
    border-radius: 50%;
    background: var(--accent);
    color: var(--on-accent);
    box-shadow: 0 8px 20px -4px #000b;
    transform: translateY(10px) scale(.7);
    transition: opacity .15s, transform .45s var(--spring);
  }
  .tiles .overlay :global(svg) { width: 16px; height: 16px; }
  .tiles .row .overlay { opacity: 0; }
  .tiles .row:hover .overlay, .tiles .row .action:focus-visible .overlay { opacity: 1; transform: none; }
  .tiles .song { display: flex; flex-direction: column; align-items: start; gap: 3px; padding: 8px 4px 0; height: auto; font-size: 13px; }
  .tiles .title { width: calc(100% - 32px); font-weight: 600; }
  .tiles .album { display: block; max-width: 100%; color: var(--muted); }
  .tiles .duration { position: absolute; right: 6px; bottom: calc(100% + 6px); color: white; background: #000b; padding: 2px 5px; font-size: 12px; border-radius: 4px; pointer-events: none; }
  .tiles .action:last-child { position: absolute; top: calc(100% - 86px); right: 6px; }
</style>
