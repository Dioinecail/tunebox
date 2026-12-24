<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { commands, type CatalogSong_Serialize as CatalogSong, type EditFailure, type Release_Serialize as Release, type TrackDetail_Serialize as Detail } from "../bindings";
  import { dialog, places } from "../desk";
  import { blocked, edit, fields, problems, values, write, type Field, type Values } from "../edits";
  import { songs as amount, time } from "../play";
  import { catalogs, preview } from "../previews";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";
  import RemoteCover from "./RemoteCover.svelte";
  import Sheet from "./Sheet.svelte";

  let { ids, done, closed }: { ids: number[]; done?: () => void; closed: () => void } = $props();
  const MOST = 300;
  let sheet: Sheet;
  let songs = $state.raw<Detail[]>();
  let now = $state.raw<Values[]>([]);
  let mode = $state<"song" | "album">("album");
  let title = $state("");
  let artist = $state("");
  let album = $state("");
  let releases = $state.raw<Release[]>();
  let tracks = $state.raw<CatalogSong[]>();
  let failed = $state.raw<string[]>([]);
  let busy = $state(false);
  let opening = $state("");
  let error = $state("");
  // The chosen match: its songs, which of them each local song is, and its cover.
  let match = $state.raw<{ name: string; from: string; songs: CatalogSong[]; thumb: string; cover: string }>();
  let pairs = $state<(number | null)[]>([]);
  let use = $state<Record<Field, boolean>>({ title: true, artist: true, album: true, album_artist: true, genre: true, year: true, track_no: true, disc_no: true });
  let cover = $state(false);
  let bare = $state(false);
  let written = $state<number>();
  let failures = $state.raw<EditFailure[]>([]);

  let several = $derived(new Set(now.map(v => v.album)).size);
  onMount(() => {
    void (async () => {
      try {
        const all = (await commands.getDetails(ids.slice(0, MOST))).filter(s => !s.track.missing);
        now = all.map(values);
        const common = (field: Field) => {
          const count = new Map<string, number>();
          for (const v of now) if (v[field]) count.set(v[field], (count.get(v[field]) ?? 0) + 1);
          return [...count].sort((a, b) => b[1] - a[1])[0]?.[0] ?? "";
        };
        title = all.length === 1 ? now[0].title : "";
        artist = common("album_artist") || common("artist");
        album = common("album");
        if (all.length === 1) { mode = "song"; artist = now[0].artist || artist; }
        songs = all;
        bare = !!all.length && !await commands.getCover(all[0].track.id, false).catch(() => null);
        if (all.length && (title || album)) await search();
      } catch { error = "Couldn’t load these songs. Close and try again."; }
    })();
    const listener = listen<number>("library://edit_progress", event => { if (written !== undefined) written = event.payload; });
    return () => { void listener.then(stop => stop()); };
  });

  async function search(event?: SubmitEvent) {
    event?.preventDefault();
    busy = true;
    error = "";
    releases = tracks = match = undefined;
    try {
      const found = mode === "song" ? await commands.findSongs(title, artist, album, songs![0].track.duration_ms)
        : await commands.findReleases(album, artist, songs!.length);
      if ("songs" in found) tracks = found.songs;
      else releases = found.releases;
      failed = found.failed.map(s => catalogs[s]);
    } catch { error = "Couldn’t search. Check your internet connection."; }
    finally { busy = false; }
  }
  function take(next: typeof match, found: typeof pairs) {
    match = next;
    pairs = found;
    cover = bare && !!next?.cover;
    failures = [];
    sheet.rewind();
  }
  async function open(release: Release) {
    opening = `${release.source}:${release.id}`;
    error = "";
    try {
      const found = await commands.matchRelease(release.source, release.id, songs!.map(s => s.track.id));
      take({ name: release.title, from: [release.artist, release.year, release.note, catalogs[release.source]].filter(Boolean).join(" · "),
        songs: found.songs, thumb: release.thumb, cover: release.cover }, found.pairs);
    } catch { error = "Couldn’t load this album. Try another one."; }
    finally { opening = ""; }
  }
  // Many editions have no picture of their own, but the shops show the same one.
  function borrow() {
    const other = releases?.find(r => r.source !== "MusicBrainz" && r.cover && r.cover !== match?.cover && r.title.toLowerCase().startsWith(match!.name.toLowerCase()));
    match = { ...match!, thumb: other?.thumb ?? "", cover: other?.cover ?? "" };
    cover &&= !!other;
  }
  const choose = (song: CatalogSong) => take({ name: song.title, from: [song.artist, song.album, song.year].filter(Boolean).join(" · "),
    songs: [song], thumb: song.thumb, cover: song.cover }, [0]);

  // A catalog without a value never erases one.
  function offered(song: CatalogSong): Partial<Values> {
    const all = { title: song.title, artist: song.artist, album: song.album, album_artist: song.album_artist, genre: song.genre,
      year: String(song.year ?? ""), track_no: String(song.track_no ?? ""), disc_no: String(song.disc_no ?? "") };
    return Object.fromEntries(Object.entries(all).filter(([field, value]) => value && use[field as Field]));
  }
  let rows = $derived(!match || !songs ? [] : songs.map((song, i) => {
    const at = pairs[i];
    const next = at === null ? {} : offered(match!.songs[at]);
    return { song, next, edit: at === null ? undefined : edit(song.track.id, now[i], next) };
  }));
  let matched = $derived(pairs.filter(p => p !== null).length);
  let list = $derived(rows.flatMap((row, i) => row.edit ? [row.edit] : cover && pairs[i] !== null ? [{ id: row.song.track.id }] : []));
  // Fields where this match has something new to say.
  let useful = $derived.by(() => {
    const found = new Set<Field>();
    if (match) pairs.forEach((at, i) => {
      if (at === null) return;
      const song = match!.songs[at];
      for (const field of Object.keys(fields) as Field[]) {
        const value = String(song[field] ?? "");
        if (value && value !== now[i][field]) found.add(field);
      }
    });
    return found;
  });
  const number = (disc: string | undefined, track: string | undefined) => !track ? "–" : disc && Number(disc) > 1 ? `${disc}.${track}` : track;

  async function save() {
    error = "";
    written = 0;
    try {
      const picture = cover && match!.cover ? await preview(match!.cover) : undefined;
      failures = await write(list, picture ? { Set: picture.hash } : "Keep");
      done?.();
      if (failures.length) return;
      const names = new Set(rows.map((r, i) => pairs[i] === null ? now[i].album : r.next.album ?? now[i].album));
      const [to] = names;
      if (several === 1 && names.size === 1 && to && to !== now[0].album) places.renamed("Album", now[0].album, to);
      sheet.shut();
    } catch (e) {
      error = e === "Offline" ? "Couldn’t download the cover. Untick it, or try again." : blocked(e);
    } finally { written = undefined; }
  }
</script>

<Sheet bind:this={sheet} {closed} width={860} locked={written !== undefined} title={match ? "Check the new tags" : `Auto tag ${songs?.length === 1 ? "this song" : songs ? amount(songs.length) : ""}`}
  note={match ? undefined : "Looks up titles, artists, years and covers in MusicBrainz, iTunes and Deezer. Nothing is written until you save."}>
  {#if !songs}<p class="wait">{error || "Reading the tags…"}</p>
  {:else if !songs.length}<p>These files are missing. Rescan or relink them first.</p>
  {:else if match}
    <div class="chosen">
      <div class="pic"><RemoteCover url={match.thumb} missing={borrow} /></div>
      <div class="about">
        <h3>{match.name}</h3>
        <p>{match.from}</p>
        <p>{matched === songs.length ? (songs.length === 1 ? "" : "Every song was matched.") : `${matched} of ${amount(songs.length)} matched. Pick the right one for the rest, or leave them as they are.`}</p>
        <button onclick={() => { match = undefined; error = ""; }}><Icon name="left" />Choose another match</button>
      </div>
      <fieldset>
        <legend>Write</legend>
        {#each Object.keys(fields) as Field[] as field (field)}
          <label class:same={!useful.has(field)} title={useful.has(field) ? undefined : "Nothing new for these songs"}><input type="checkbox" disabled={!useful.has(field)} bind:checked={use[field]} />{fields[field]}</label>
        {/each}
        <label class:same={!match.cover}><input type="checkbox" disabled={!match.cover} bind:checked={cover} />Cover{#if !bare && match.cover}<small> (replaces yours)</small>{/if}</label>
      </fieldset>
    </div>
    <div class="table" role="table" aria-label="New tags">
      {#each rows as { song, next, edit: change }, i (song.track.id)}
        <div class="line" class:off={pairs[i] === null} role="row">
          <div role="cell" class="old"><b>{number(now[i].disc_no, now[i].track_no)}</b><span title={song.path}>{now[i].title}<small>{[now[i].artist, time(song.track.duration_ms)].filter(Boolean).join(" · ")}</small></span></div>
          <Icon name="right" />
          <div role="cell" class="new">
            {#if match.songs.length > 1}
              <select aria-label="Match for {song.track.title}" value={pairs[i] ?? -1} onchange={e => pairs[i] = Number(e.currentTarget.value) < 0 ? null : Number(e.currentTarget.value)}>
                <option value={-1}>Leave this one as it is</option>
                {#each match.songs as other, n}<option value={n}>{number(String(other.disc_no ?? ""), String(other.track_no ?? ""))}  {other.title}{other.duration_ms ? ` (${time(other.duration_ms)})` : ""}</option>{/each}
              </select>
            {:else}<strong>{match.songs[0].title}</strong>{/if}
            {#if change}
              <small>{(Object.keys(fields) as Field[]).filter(f => next[f] !== undefined && next[f] !== now[i][f] && (match!.songs.length < 2 || f !== "title")).map(f => `${fields[f]}: ${next[f]}`).join(" · ")}</small>
            {:else if pairs[i] !== null}<small>Already has these tags</small>{/if}
          </div>
        </div>
      {/each}
    </div>
    {#if failures.length}
      <div class="failures" role="alert" {@attach node => node.scrollIntoView({ block: "nearest" })}>
        <strong>{failures.length === 1 ? "One song wasn’t changed" : `${failures.length} songs weren’t changed`}</strong>
        <ul>{#each failures.slice(0, 20) as { id, title, problem } (id)}<li>{title}: {problems[problem]}</li>{/each}</ul>
      </div>
    {/if}
  {:else}
    <form onsubmit={search}>
      {#if songs.length === 1}
        <div class="modes" role="group" aria-label="What to look for">
          <button type="button" aria-pressed={mode === "song"} onclick={() => { mode = "song"; releases = undefined; }}>This song</button>
          <button type="button" aria-pressed={mode === "album"} onclick={() => { mode = "album"; tracks = undefined; }}>Its album</button>
        </div>
      {/if}
      {#if mode === "song"}<label class="field">Title<input type="text" bind:value={title} /></label>{/if}
      <label class="field">Album<input type="text" bind:value={album} /></label>
      <label class="field">Artist<input type="text" bind:value={artist} /></label>
      <button class="primary" disabled={busy || !(mode === "song" ? title.trim() : album.trim() || artist.trim())}><Icon name="search" />{busy ? "Searching…" : "Search"}</button>
    </form>
    {#if several > 1}<p>These songs come from {several} albums. Songs that aren’t on the album you choose stay as they are.</p>{/if}
    {#if ids.length > MOST}<p>Only the first {MOST} songs are included.</p>{/if}
    {#if busy}<p class="wait">Looking through the music catalogs…</p>{/if}
    {#if releases?.length}
      <div class="results">
        {#each releases as release (`${release.source}:${release.id}`)}
          {@const key = `${release.source}:${release.id}`}
          <button disabled={!!opening} class:opening={opening === key} onclick={() => open(release)}>
            <span class="pic"><RemoteCover url={release.thumb} /></span>
            <span class="what"><strong>{release.title}</strong><small>{release.artist}</small><small>{[release.year, amount(release.songs), release.note, catalogs[release.source]].filter(Boolean).join(" · ")}</small></span>
            {#if release.songs === songs.length && songs.length > 1}<em>Same number of songs</em>{/if}
            <Icon name="right" />
          </button>
        {/each}
      </div>
    {:else if tracks?.length}
      <div class="results">
        {#each tracks as song, i (i)}
          <button onclick={() => choose(song)}>
            <span class="pic"><RemoteCover url={song.thumb} /></span>
            <span class="what"><strong>{song.title}</strong><small>{song.artist}</small><small>{[song.album, song.year, time(song.duration_ms)].filter(Boolean).join(" · ")}</small></span>
            {#if song.duration_ms && Math.abs(song.duration_ms - (songs[0].track.duration_ms ?? 0)) < 2500}<em>Same length</em>{/if}
            <Icon name="right" />
          </button>
        {/each}
      </div>
    {:else if (releases || tracks) && !busy}
      <p>{failed.length > 1 ? "The music catalogs didn’t answer. Check your internet connection." : "Nothing found. Try fewer words, or leave out the artist."}</p>
    {/if}
    {#if failed.length === 1 && (releases?.length || tracks?.length)}<p>{failed[0]} didn’t answer, so its results are missing.</p>{/if}
  {/if}
  {#if error && songs}<p class="error" role="alert">{error}</p>{/if}
  {#snippet footer()}
    {#if written !== undefined}
      <progress max={list.length} value={written}></progress><span>{written} of {amount(list.length)}</span>
    {:else}
      {#if songs?.length}<button class="manual" onclick={() => dialog.set({ at: "edit", ids, done })}><Icon name="edit" />Edit by hand</button>{/if}
      <button onclick={() => sheet.shut()}>Cancel</button>
    {/if}
    {#if match}<button class="primary" disabled={!list.length || written !== undefined} onclick={save}>{list.length ? `Save ${amount(list.length)}` : "Nothing to change"}</button>{/if}
  {/snippet}
</Sheet>

<style>
  form { display: grid; grid-auto-flow: column; grid-auto-columns: 1fr; align-items: end; gap: 10px; }
  form > button { width: max-content; }
  .modes { display: flex; grid-column: 1; }
  .modes button { padding: 10px 12px; }
  .modes [aria-pressed=true] { color: var(--link); background: var(--raised); }
  p { font-size: 14px; }
  .results { display: grid; gap: 2px; margin: 16px -10px 0; }
  .results > button { justify-content: start; gap: 14px; padding: 8px 10px; text-align: left; }
  .results .pic { width: 58px; flex: none; }
  .what { flex: 1; min-width: 0; }
  strong, small { display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  strong { color: var(--text); font-size: 15px; font-weight: 660; }
  small { color: var(--muted); font-size: 13px; font-weight: 480; }
  em { flex: none; font-style: normal; font-size: 13px; font-weight: 640; color: var(--live); }
  .opening { opacity: 1 !important; animation: pulse .7s ease-in-out infinite alternate; }
  @keyframes pulse { to { opacity: .55; } }
  .chosen { display: grid; grid-template-columns: 132px minmax(0, 1fr) auto; gap: 22px; align-items: start; }
  .about h3 { font-size: 22px; }
  .about p { margin: 6px 0 0; }
  .about button { margin: 8px 0 0 -8px; padding-left: 6px; gap: 4px; color: var(--link); }
  fieldset { display: grid; grid-template-columns: auto auto; gap: 7px 18px; margin: 0; padding: 0; border: 0; font-size: 14px; }
  legend { padding: 0; margin-bottom: 8px; color: var(--muted); font-size: 13px; }
  fieldset label { display: flex; align-items: center; gap: 7px; }
  fieldset label:last-child { grid-column: 1 / -1; }
  fieldset input { margin: 0; }
  .same { color: var(--faint); }
  .table { margin-top: 20px; }
  .line { display: grid; grid-template-columns: minmax(0, 1fr) auto minmax(0, 1.2fr); align-items: center; gap: 12px; padding: 9px 0; border-top: 1px solid var(--line); }
  .line > :global(svg) { width: 14px; color: var(--muted); }
  .off .old { opacity: .6; }
  .old { display: flex; align-items: center; gap: 12px; min-width: 0; }
  .old span { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  b { flex: none; min-width: 26px; text-align: right; font-weight: 560; font-size: 13px; font-variant-numeric: tabular-nums; color: var(--muted); }
  .new { min-width: 0; }
  .new select { width: 100%; padding-block: 7px; text-overflow: ellipsis; }
  .new small { margin-top: 4px; white-space: normal; }
  .error { color: var(--warn); }
  .failures { margin-top: 18px; padding: 14px 18px; border-radius: 14px; background: color-mix(in oklab, var(--bg) 86%, var(--warn)); color: var(--warn); font-size: 14px; }
  ul { margin: 6px 0 0; padding-left: 18px; }
  .manual { margin-right: auto; }
  progress { flex: 1; accent-color: var(--primary); }
  @media(max-width: 760px) {
    form { grid-auto-flow: row; }
    .chosen { grid-template-columns: 84px minmax(0, 1fr); }
    fieldset { grid-column: 1 / -1; grid-template-columns: repeat(3, auto); justify-content: start; }
  }
</style>
