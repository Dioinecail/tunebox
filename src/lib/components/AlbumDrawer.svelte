<script module lang="ts">
  const LINE = 36;
  /** Songs listed in place. Longer albums link to their full page. */
  export const LISTED = 100;

  // The wall needs the height before the songs load so rows can move at once.
  export function shape(songs: number, width: number) {
    const narrow = width < 560;
    const listed = Math.min(songs, LISTED);
    const columns = !narrow && width >= 640 && listed > 4 ? 2 : 1;
    const lines = Math.ceil(listed / columns);
    const list = 84 + lines * LINE + (songs > LISTED ? 44 : 0);
    return { narrow, columns, lines, height: 14 + 48 + (narrow ? list : Math.max(196, list)) + 18 };
  }
</script>

<script lang="ts">
  import type { TransitionConfig } from "svelte/transition";
  import { commands, type AlbumRow_Serialize as AlbumRow, type Track_Serialize as Track } from "../bindings";
  import { coverUrl, tint } from "../covers";
  import { openMenu } from "../menu";
  import { still } from "../motion";
  import { album, playGroup, shuffleGroup, songs, time, view } from "../play";
  import { player, send } from "../stores/player";
  import Artists from "./Artists.svelte";
  import Icon from "./Icon.svelte";
  import Sleeve from "./Sleeve.svelte";

  let { row, width, notch, revision, close, page }: {
    row: AlbumRow; width: number; notch: number; revision: number; close: () => void; page: () => void;
  } = $props();
  let layout = $derived(shape(row.songs, width));
  let tracks = $state.raw<Track[]>([]);
  let failed = $state(false);
  let color = $state("");
  let shown = $state(false);
  let current = $derived($player?.track?.id);
  let playing = $derived($player?.status === "Playing");
  let here = $derived(tracks.some(t => t.id === current));
  let length = $derived(tracks.reduce((sum, t) => sum + (t.duration_ms ?? 0), 0));

  $effect(() => {
    void revision;
    let live = true;
    commands.getTracks(view(album(row.name)), 0, LISTED)
      .then(list => { if (live) { tracks = list; failed = false; } }, () => { if (live) failed = true; });
    return () => { live = false; };
  });
  $effect(() => {
    let live = true;
    void coverUrl(row.cover_id).then(tint).then(value => { if (live) color = value; });
    const timer = setTimeout(() => shown = true, 160);
    return () => { live = false; clearTimeout(timer); };
  });
  function play(track: Track) {
    if (track.id === current) void send(playing ? commands.pause() : commands.resume());
    else void playGroup(album(row.name), track.id);
  }
  const menu = (event: MouseEvent) => openMenu(event, { kind: "group", group: album(row.name, row.artists), cover: row.cover_id, count: row.songs });
  // Uncover from the top at the same rate as the rows below move away.
  function unfold(_: Element, { duration }: { duration: number }): TransitionConfig {
    const slide = (t: number) => 1 - (1 - t) ** 3.4;
    return { duration: $still ? 0 : duration, easing: slide, css: t => `clip-path: inset(-20px 0 ${(1 - t) * 100}% 0 round 22px)` };
  }
</script>

<section class="drawer" class:narrow={layout.narrow} class:compact={width < 860} aria-label={row.name || "Unknown Album"} style:height="{layout.height - 18}px"
  style:--art={color || "color-mix(in oklab, var(--primary) 50%, var(--bg))"} style:--notch="{notch}px" in:unfold={{ duration: 460 }} out:unfold={{ duration: 340 }}>
  <span class="point"></span>
  <div class="panel">
    <div class="sleeve" role="presentation" oncontextmenu={menu}><Sleeve id={row.cover_id} out={shown} playing={here && playing} /></div>
    <div class="body">
      <header role="group" aria-label="Album" oncontextmenu={menu}>
        <div>
          <h2 title={row.name}>{row.name || "Unknown Album"}</h2>
          <p title={row.artists.join(", ")}><Artists names={row.artists} /></p>
          <p>{[row.year, songs(row.songs), length && row.songs <= LISTED ? `${Math.max(1, Math.round(length / 60000))} min` : ""].filter(Boolean).join(" · ")}</p>
        </div>
        <button class="play" aria-label="Play {row.name}" onclick={() => playGroup(album(row.name))}><Icon name="play" /><span>Play</span></button>
        <button class="shuffle" title="Shuffle this album" aria-label="Shuffle {row.name}" onclick={() => shuffleGroup(album(row.name))}><Icon name="shuffle" /></button>
        <button title="Edit tags, find a cover, add to a playlist…" aria-label="Actions for {row.name}" onclick={menu}><Icon name="more" /></button>
        <button title="Open the album page to select songs" aria-label="Open album page" onclick={page}><Icon name="open" /></button>
        <button title="Close (Esc)" aria-label="Close {row.name}" onclick={close}><Icon name="close" /></button>
      </header>
      {#if failed}<p role="alert">Couldn’t load this album.</p>{/if}
      <ol style:grid-template="repeat({layout.lines}, {LINE}px) / repeat({layout.columns}, minmax(0, 1fr))">
        {#each tracks as track, i (track.id)}
          <li style:--i={Math.min(i, 16)}>
            <button class:current={track.id === current} disabled={track.missing} title="{track.title} · {track.artist}" onclick={() => play(track)}
              oncontextmenu={e => openMenu(e, { kind: "songs", ids: [track.id], title: track.title, subtitle: track.artist, missing: track.missing, play: () => playGroup(album(row.name), track.id) })}>
              <span class="number">
                {#if track.id === current && playing}<i class="bars"><b></b><b></b><b></b></i>{:else}<span>{i + 1}</span><Icon name="play" />{/if}
              </span>
              <span class="name">{track.title}</span>
              <span class="time">{track.missing ? "Missing" : time(track.duration_ms)}</span>
            </button>
          </li>
        {/each}
      </ol>
      {#if row.songs > LISTED}<button class="more" onclick={page}>See all {songs(row.songs)}</button>{/if}
    </div>
  </div>
</section>

<style>
  .drawer { --tint: oklch(from var(--art) l calc(c * var(--vivid)) h); position: relative; box-sizing: border-box; padding-top: 14px; }
  .panel { position: relative; display: flex; gap: 30px; height: 100%; box-sizing: border-box; padding: 24px; border-radius: 22px; overflow: hidden;
    background: linear-gradient(115deg, color-mix(in oklab, var(--tint) 58%, var(--bg)), color-mix(in oklab, var(--tint) 24%, var(--bg)) 70%); transition: background .4s; }
  .point { position: absolute; top: 5px; left: var(--notch); width: 22px; height: 22px; margin-left: -11px; border-radius: 5px; transform: rotate(45deg); background: color-mix(in oklab, var(--tint) 46%, var(--bg)); }
  .sleeve { flex: none; width: 180px; margin-right: 44px; }
  .body { flex: 1; min-width: 0; }
  header { display: flex; align-items: start; gap: 4px; height: 84px; }
  header div { flex: 1; min-width: 0; margin-right: 10px; }
  h2 { font-size: 25px; font-weight: 820; padding-bottom: 3px; }
  h2, p { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  p { margin: 1px 0 0; font-size: 14px; color: color-mix(in srgb, var(--text) 80%, transparent); }
  header button { padding: 10px; border-radius: 50%; color: var(--text); }
  header button:hover:enabled { background: color-mix(in srgb, var(--text) 14%, transparent); }
  header .play { padding: 10px 18px 10px 14px; margin-right: 4px; border-radius: 99px; background: var(--text); color: var(--bg); font-weight: 720; }
  header .play:hover:enabled { background: var(--accent); color: var(--on-accent); }
  ol { display: grid; grid-auto-flow: column; column-gap: 14px; margin: 0; padding: 0; list-style: none; }
  li { min-width: 0; animation: arrive .42s calc(120ms + var(--i) * 18ms) var(--out) backwards; }
  li button { width: 100%; height: 34px; gap: 10px; padding: 0 10px; border-radius: 9px; justify-content: start; color: var(--text); font-weight: 520; }
  li button:hover:enabled { background: color-mix(in srgb, var(--text) 12%, transparent); }
  li button:active:enabled { transform: scale(.985); }
  .current { color: var(--live) !important; font-weight: 700; }
  .number { display: grid; place-items: center; width: 20px; flex: none; font-size: 13px; font-variant-numeric: tabular-nums; color: color-mix(in srgb, var(--text) 70%, transparent); }
  .number > :global(*) { grid-area: 1 / 1; }
  .number :global(svg) { width: 13px; opacity: 0; color: var(--text); }
  li button:is(:hover, :focus-visible):enabled .number > span { opacity: 0; }
  li button:is(:hover, :focus-visible):enabled .number :global(svg) { opacity: 1; }
  .name { flex: 1; min-width: 0; text-align: left; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .time { flex: none; font-size: 13px; font-variant-numeric: tabular-nums; color: color-mix(in srgb, var(--text) 74%, transparent); }
  .bars { display: flex; align-items: end; gap: 2px; height: 12px; }
  .bars b { width: 3px; height: 100%; border-radius: 1px; background: var(--accent); transform-origin: bottom; animation: bounce .7s ease-in-out infinite alternate; }
  .bars b:nth-child(2) { animation-duration: .52s; }
  .bars b:nth-child(3) { animation-duration: .84s; }
  .more { margin-top: 8px; color: var(--text); }
  .compact .panel { gap: 18px; }
  .compact .sleeve { width: 150px; margin-right: 38px; }
  .compact .play { padding: 11px; }
  .compact .play span { display: none; }
  .narrow .sleeve, .narrow .shuffle { display: none; }
  .narrow .panel { padding: 24px 14px; }
  .narrow h2 { font-size: 18px; }
  .narrow header { gap: 0; }
  .narrow header div { margin-right: 6px; }
  @keyframes arrive { from { opacity: 0; transform: translateY(10px); } }
  @keyframes bounce { from { transform: scaleY(.25); } }
</style>
