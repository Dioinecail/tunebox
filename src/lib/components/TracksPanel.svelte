<script lang="ts">
  import { commands, type QueueRow } from "../bindings";
  import { changes } from "../desk";
  import { openMenu } from "../menu";
  import { still } from "../motion";
  import { album, playGroup, songs, time, view } from "../play";
  import { player, send } from "../stores/player";
  import { playlists } from "../stores/playlists";
  import { listing } from "../visuals";
  import Icon from "./Icon.svelte";
  import SlidingTabs from "./SlidingTabs.svelte";

  // The songs of the playing playlist or album, or what comes next, beside the record.
  type Song = { key: number; id: number; title: string; artist: string; missing: boolean; length?: number | null };
  type Row = Song & { play: () => unknown };
  type List = { name: string; /** An album without one. */ playlist?: number; year?: number | null; songs: Song[] };
  let id = $derived($player?.track?.id);
  let playing = $derived($player?.status === "Playing");
  let cursor = $derived($player?.queue_index ?? 0);
  let left = $derived(Math.max(0, ($player?.queue_len ?? 0) - cursor - 1));
  let revision = $derived($player?.queue_revision);
  // The playlist the music was started from, as long as it exists.
  let playlist = $derived($playlists.find(list => list.id === $player?.playlist?.id));
  let source = $state.raw<List>();
  let queue = $state.raw<QueueRow[]>();
  let failed = $state(false);
  let retry = $state(0);
  let list = $state<HTMLDivElement>();

  $effect(() => {
    void $changes;
    void retry;
    const list = playlist;
    // The next song may be on another album, but a playlist stays the same.
    const song = list ? undefined : id;
    if (!list && !song || $listing !== "album") return;
    let live = true;
    failed = false;
    async function load(): Promise<List> {
      if (list) {
        const entries = await commands.playlistEntries(list.id);
        return { name: list.name, playlist: list.id, songs: entries.map(e => ({ key: e.id, id: e.track_id, title: e.title, artist: e.artist, missing: e.unavailable, length: e.duration_ms })) };
      }
      const name = (await commands.getTrackDetail(song!))?.track.album ?? "";
      const tracks = name ? await commands.getTracks(view(album(name)), 0, 250) : [];
      return { name, year: tracks.find(t => t.year)?.year, songs: tracks.map(t => ({ key: t.id, id: t.id, title: t.title, artist: t.artist, missing: t.missing, length: t.duration_ms })) };
    }
    load().then(found => { if (live) source = found; }, () => { if (live) failed = true; });
    return () => { live = false; };
  });
  $effect(() => {
    void revision;
    void $changes;
    void retry;
    const from = cursor;
    if ($listing !== "next") return;
    let live = true;
    failed = false;
    commands.getQueue(from, 100).then(rows => { if (live) queue = rows; }, () => { if (live) failed = true; });
    return () => { live = false; };
  });

  let rows = $derived.by((): Row[] | undefined => {
    if ($listing === "next") return queue?.map(q => ({ key: q.key, id: q.track_id, title: q.title, artist: q.artist, missing: q.missing, play: () => send(commands.queuePlay(q.key)) }));
    const from = source;
    return from?.songs.map(song => ({ ...song, play: () => from.playlist
      ? send(commands.playContext({ Playlist: { id: from.playlist, entry: song.key } })) : playGroup(album(from.name), song.id) }));
  });
  // An album by one artist doesn't need the name in every row.
  let mixed = $derived($listing === "next" || new Set(source?.songs.map(song => song.artist)).size > 1);
  let place = $derived($player?.playlist?.place ?? -1);
  let active = $derived.by(() => {
    if (!rows) return -1;
    // The queue starts with the playing song.
    if ($listing === "next") return Math.min(0, rows.length - 1);
    // A playlist can hold a song twice, so its place counts first.
    return source?.playlist && rows[place]?.id === id ? place : rows.findIndex(row => row.id === id);
  });
  let about = $derived.by(() => {
    if ($listing === "next") return left ? `${songs(left)} to go` : "This is the last song";
    const length = source?.songs.reduce((sum, song) => sum + (song.length ?? 0), 0) ?? 0;
    const minutes = Math.round(length / 60_000);
    return [source?.year, songs(source?.songs.length ?? 0), minutes >= 60 ? `${Math.floor(minutes / 60)} hr ${minutes % 60} min` : `${minutes} min`].filter(Boolean).join(" · ");
  });

  function press(row: Row, i: number) {
    if (i === active) void send(playing ? commands.pause() : commands.resume());
    else void row.play();
  }

  // Bring the playing song into view, unless the listener is looking around.
  let looking = $state(false);
  let timer = 0;
  function look() {
    looking = true;
    clearTimeout(timer);
    timer = window.setTimeout(() => looking = false, 4000);
  }
  $effect(() => () => clearTimeout(timer));
  let shown = "";
  $effect(() => {
    const row = list?.querySelectorAll<HTMLElement>("[data-row]")[active];
    if (!list || looking || !row) return;
    const now = `${$listing} ${source?.playlist} ${source?.name}`;
    list.scrollTo({ top: row.offsetTop - list.clientHeight * .38 + row.offsetHeight / 2, behavior: $still || shown !== now ? "instant" : "smooth" });
    shown = now;
  });
</script>

<aside aria-label="Tracklist">
  <header>
    <h2 title={$listing === "album" ? source?.name : undefined}>{$listing === "next" ? "Up next" : source?.name || "Tracklist"}</h2>
    {#if rows?.length}<p>{about}</p>{/if}
  </header>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex (Keyboard users need to scroll the list.) -->
  <div class="lines" role="region" aria-label={$listing === "next" ? "Songs up next" : source?.playlist ? "Songs of the playlist" : "Songs of the album"} tabindex="0" bind:this={list}
    onwheel={look} onpointerdown={look} ontouchmove={look}>
    {#if !id}
      <p>Play a song to see its album.</p>
    {:else if failed}
      <p>Couldn’t load the songs.</p>
      <button class="primary" onclick={() => retry++}>Try again</button>
    {:else if rows && !rows.length}
      <p>{source?.playlist ? "This playlist is empty." : "This song has no album in its tags."}</p>
    {:else if rows}
      {#each rows as row, i (row.key)}
        <button data-row class="song" class:active={i === active} aria-current={i === active ? "true" : undefined} disabled={row.missing}
          aria-label="{i === active && playing ? 'Pause' : 'Play'} {row.title}" onclick={() => press(row, i)}
          oncontextmenu={e => openMenu(e, { kind: "songs", ids: [row.id], title: row.title, subtitle: row.artist, missing: row.missing, play: row.play })}>
          <span class="number">{#if i === active && playing}<i class="bars"><b></b><b></b><b></b></i>{:else}<span>{$listing === "next" ? i || "" : i + 1}</span>{/if}<Icon name={i === active && playing ? "pause" : "play"} /></span>
          <span class="title">{row.title}{#if mixed}<small>{row.artist}</small>{/if}</span>
          <span class="time">{row.missing ? "Missing" : row.length ? time(row.length) : ""}</span>
        </button>
      {/each}
    {/if}
  </div>
  <footer><SlidingTabs tabs={[["album", playlist ? "Playlist" : "Album"], ["next", "Up next"]]} bind:value={$listing} label="Which songs" /></footer>
</aside>

<style>
  /* The same soft shade as behind the lyrics. */
  aside { flex: 1; min-width: 0; display: flex; flex-direction: column; position: relative; isolation: isolate; }
  aside::before { content: ""; position: absolute; z-index: -1; inset: 0 -18px; border-radius: 60px; background: color-mix(in srgb, var(--bg) 66%, transparent); filter: blur(30px); }
  header { padding: 14px 20px 6px; }
  h2 { font-size: clamp(22px, 2.3vw, 38px); font-weight: 820; line-height: 1.12; letter-spacing: -.025em; overflow-wrap: anywhere; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  p { margin: 0; font-size: 15px; color: color-mix(in srgb, var(--text) 78%, transparent); }
  header p { margin-top: 5px; }
  .lines { position: relative; flex: 1; min-height: 0; overflow: auto; padding: 14px 8px 40px; outline-offset: -4px; scrollbar-width: none; mask: linear-gradient(transparent, #000 16px calc(100% - 40px), transparent); }
  .lines > p { padding: 8px 12px 14px; }
  .lines > .primary { margin-left: 12px; }
  .song { display: flex; align-items: center; gap: 14px; width: 100%; padding: 9px 12px; border-radius: 12px; text-align: left; font-size: clamp(16px, 1.45vw, 23px); font-weight: 680; line-height: 1.22; letter-spacing: -.012em; color: color-mix(in srgb, var(--text) 70%, transparent); transition: color .3s, background-color .18s; content-visibility: auto; contain-intrinsic-size: auto 48px; }
  .song:hover:enabled, .active { color: var(--text); }
  .song:hover:enabled { background: color-mix(in srgb, var(--text) 9%, transparent); }
  .song:active:enabled { transform: none; }
  .active { font-weight: 800; }
  .number { flex: none; display: grid; place-items: center; width: 26px; font-size: .78em; font-variant-numeric: tabular-nums; }
  .number > :global(*) { grid-area: 1 / 1; }
  .number > :global(svg) { width: 15px; opacity: 0; }
  .song:is(:hover, :focus-visible):enabled .number > :not(:global(svg)) { opacity: 0; }
  .song:is(:hover, :focus-visible):enabled .number > :global(svg) { opacity: 1; }
  .title { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  small { display: block; margin-top: 2px; font-size: max(13px, .7em); font-weight: 520; letter-spacing: 0; opacity: .85; }
  .time { flex: none; font-size: max(13px, .7em); font-weight: 560; letter-spacing: 0; font-variant-numeric: tabular-nums; }
  .bars { display: flex; align-items: end; gap: 2px; height: 14px; }
  .bars b { width: 3px; height: 100%; border-radius: 1px; background: var(--accent); transform-origin: bottom; animation: bounce .7s ease-in-out infinite alternate; }
  .bars b:nth-child(2) { animation-duration: .52s; }
  .bars b:nth-child(3) { animation-duration: .84s; }
  @keyframes bounce { from { transform: scaleY(.25); } }
  footer { padding: 6px 16px 10px; transition: opacity .6s; }
  :global(.idle) footer { opacity: 0; }
</style>
