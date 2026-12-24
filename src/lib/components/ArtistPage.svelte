<script module lang="ts">
  import type { Artist_Serialize as Artist } from "../bindings";
  // Shown while a fresh copy loads, so coming back never blanks the page.
  const seen = new Map<string, Artist>();
  // One question for each artist is enough until the next start.
  const asked = new Map<string, Promise<unknown>>();
</script>

<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { fade, fly } from "svelte/transition";
  import { commands, type AlbumRow_Serialize as AlbumRow, type Group } from "../bindings";
  import { coverUrl, paint, tint } from "../covers";
  import { openMenu } from "../menu";
  import { startMix } from "../mix";
  import { halo, still } from "../motion";
  import { album, playGroup, playSongs, shuffleGroup, songs, view } from "../play";
  import { artistLookup } from "../online";
  import { player, send } from "../stores/player";
  import AlbumGrid from "./AlbumGrid.svelte";
  import ArtistCard from "./ArtistCard.svelte";
  import CollectionTile from "./CollectionTile.svelte";
  import Icon from "./Icon.svelte";
  import Shelf from "./Shelf.svelte";
  import Sleeve from "./Sleeve.svelte";
  import SongRow from "./SongRow.svelte";

  let { group, revision, back, open, all }: {
    group: Group; revision: number; back: () => void; open: (group: Group) => void; all: () => void;
  } = $props();
  const name = $derived(group.name);
  let artist = $state.raw<Artist | undefined>();
  let failed = $state(false);
  let retry = $state(0);
  let looking = $state(false);
  let more = $state(false);

  $effect(() => {
    void revision;
    void retry;
    const wanted = name;
    const online = $artistLookup === "on";
    let live = true;
    looking = false;
    artist = seen.get(wanted) ?? artist;
    async function load() {
      const found = await commands.getArtist(wanted);
      if (!live) return;
      failed = false;
      artist = found ?? undefined;
      if (found) seen.set(wanted, found);
      if (!found?.stale || !online) return;
      let answer = asked.get(wanted);
      if (!answer) asked.set(wanted, answer = commands.lookUpArtist(wanted));
      looking = true;
      try {
        await answer;
        const fresh = await commands.getArtist(wanted);
        if (fresh) { seen.set(wanted, fresh); if (live) artist = fresh; }
      } catch { asked.delete(wanted); /* Offline. The page works without it. */ }
      if (live) looking = false;
    }
    load().catch(() => { if (live) failed = true; });
    return () => { live = false; };
  });

  let picture = $derived(artist?.picture ? convertFileSrc(artist.picture) : "");
  let cover = $state("");
  let color = $state("");
  let colors = $state.raw<string[]>([]);
  // Without a photo, the newest cover stands in for it.
  $effect(() => {
    const own = picture;
    const id = artist?.cover_id;
    if (!artist) return;
    let live = true;
    void (async () => {
      const url = own || await coverUrl(id);
      if (!live) return;
      cover = own ? "" : url;
      const [main, set] = await Promise.all([tint(url), paint(url)]);
      if (live) { color = main; colors = set ?? []; }
    })();
    return () => { live = false; };
  });

  let latest = $derived(artist?.albums[0]);
  let facts = $derived.by(() => {
    if (!artist) return [];
    const minutes = Math.round((artist.duration_ms ?? 0) / 60_000);
    const { first_year: first, last_year: last, albums } = artist;
    return [
      songs(artist.songs), albums.length && `${albums.length} ${albums.length === 1 ? "album" : "albums"}`,
      first && (first === last ? first : `${first}–${last}`),
      minutes >= 60 ? `${Math.floor(minutes / 60)} hr ${minutes % 60} min` : minutes && `${minutes} min`
    ].filter(Boolean);
  });
  let top = $derived(artist?.top.slice(0, more ? 10 : 5) ?? []);
  let most = $derived(artist?.most_played ?? []);
  let peak = $derived(Math.max(1, ...most.map(song => song.plays)));

  function pick(list: { track: { id: number } }[], index: number) {
    const id = list[index].track.id;
    if (id === $player?.track?.id) void send($player.status === "Playing" ? commands.pause() : commands.resume());
    else void playSongs(list.map(song => song.track.id), index);
  }
  // The best known songs first, and then the albums in order.
  async function play() {
    const first = artist!.top.map(song => song.track.id);
    const rest = await commands.getTrackIds({ ...view(group), sort: "Album" }).catch(() => []);
    await playSongs([...new Set([...first, ...rest])], 0);
  }
  const mix = async () => startMix(await commands.getTrackIds(view(group)), name);
  const menu = (event: MouseEvent) => openMenu(event, { kind: "group", group, cover: artist?.cover_id, count: artist?.songs ?? 0, portrait: { chosen: !!artist?.chosen } });
  const page = (row: AlbumRow) => open(album(row.name, row.artists));
</script>

<div class="artist" style:--art={color || "color-mix(in oklab, var(--primary) 40%, var(--bg))"}>
  <div class="wash"></div>
  <header>
    <div class="banner" aria-hidden="true">
      {#key picture || cover}
        <div class="scene" class:soft={!picture} in:fade={{ duration: $still ? 0 : 700 }}>
          {#if picture || cover}<img src={picture || cover} alt="" />{/if}
        </div>
      {/key}
      <div class="melt"></div>
    </div>
    <button class="back" title="Back" aria-label="Back" onclick={back}><Icon name="back" /></button>
    <div class="intro">
      <h1 title={name} style:--letters={Math.min(26, Math.max(7, name.length))}>{name || "Unknown Artist"}</h1>
      <p class="facts">{#each facts as fact, i}{#if i}<span class="dot">·</span>{/if}<span>{fact}</span>{/each}{#if looking}<span class="dot">·</span><span class="wait">Looking up {name}…</span>{/if}</p>
      <div class="actions">
        <button class="play" disabled={!artist?.songs} onclick={play}><Icon name="play" />Play</button>
        <button disabled={!artist?.songs} onclick={() => shuffleGroup(group)}><Icon name="shuffle" />Shuffle</button>
        <button disabled={!artist?.songs} title="Songs that sound like {name} or belong with them" onclick={mix}><Icon name="mix" />Mix</button>
        <button class="round" title="More" aria-label="Actions for {name}" onclick={menu}><Icon name="more" /></button>
      </div>
    </div>
    <div class="holder">
      {#if artist}{#key artist.name}<div class="card" in:fly={{ y: 40, duration: $still ? 0 : 640 }}><ArtistCard {artist} {picture} colors={colors.length ? colors : ["#8c8c8c", "#5a5a5a", "#d8d8d8"]} /></div>{/key}{/if}
    </div>
  </header>

  {#if failed}
    <p class="note" role="alert">Couldn’t load this artist. <button onclick={() => retry++}>Retry</button></p>
  {:else if artist}
    <div class="content">
      <div class="lead" class:alone={!latest || !artist.top.length}>
        {#if latest}
          <section class="latest">
            <h2>{latest.year ? "Latest release" : "From your library"}</h2>
            <div class="release">
              <div class="sleeve"><Sleeve id={latest.cover_id} out /></div>
              <div class="about">
                {#if latest.year}<span>{latest.year}</span>{/if}
                <strong title={latest.name}>{latest.name}</strong>
                <span>{songs(latest.songs)}</span>
              </div>
              <button class="open" aria-label="Open {latest.name}" onclick={() => page(latest)}
                oncontextmenu={e => openMenu(e, { kind: "group", group: album(latest.name, latest.artists), cover: latest.cover_id, count: latest.songs })}></button>
              <button class="go" title="Play {latest.name}" aria-label="Play {latest.name}" onclick={() => playGroup(album(latest.name))}><Icon name="play" /></button>
            </div>
          </section>
        {/if}
        {#if artist.top.length}
          <section class="top">
            <header class="title"><h2>Top songs</h2>
              {#if artist.songs > 5}<button onclick={all}>See all {songs(artist.songs)}</button>{/if}</header>
            {#each top as song, i (song.track.id)}<SongRow track={song.track} number={i + 1} plays={song.plays} play={() => pick(artist!.top, i)} />{/each}
            {#if artist.top.length > 5}<button class="fold" aria-expanded={more} onclick={() => more = !more}>{more ? "Show fewer" : "Show more"}</button>{/if}
          </section>
        {/if}
      </div>

      {#if artist.songs}
        <section>
          <header class="title"><h2>Your most played</h2></header>
          {#if most.length}
            <div class="most" style:--rows={Math.ceil(most.length / 2)}>{#each most as song, i (song.track.id)}<SongRow track={song.track} number={i + 1} plays={song.plays} share={Math.max(.06, song.plays / peak)} play={() => pick(most, i)} />{/each}</div>
          {:else}<p class="note">Nothing yet. The songs you play most by {name} will line up here.</p>{/if}
        </section>
      {/if}

      {#if artist.albums.length > 1}<AlbumGrid title="Albums" albums={artist.albums} {revision} {page} />{/if}
      {#if artist.appears_on.length}<AlbumGrid title="Appears on" albums={artist.appears_on} {revision} {page} credits />{/if}

      {#if artist.similar.length}
        <Shelf title="Similar in your library">
          {#each artist.similar as { artist: other, picture: face } (other.group.name)}
            <CollectionTile name={other.group.name} count={other.songs} cover={other.cover_id} picture={face ? convertFileSrc(face) : undefined} kind="Artist"
              open={() => open(other.group)} play={() => playGroup(other.group)} menu={e => openMenu(e, { kind: "group", group: other.group, cover: other.cover_id, count: other.songs })} />
          {/each}
        </Shelf>
      {/if}
      {#if artist.charted || (artist.picture && !artist.chosen)}<small class="credit">{artist.charted && artist.picture && !artist.chosen ? "Picture and song popularity" : artist.charted ? "Song popularity" : "Picture"} from Deezer</small>{/if}
    </div>
  {/if}
</div>

<style>
  .artist { --tint: oklch(from var(--art) l calc(c * var(--vivid)) h); position: relative; isolation: isolate; height: 100%; overflow: hidden auto; container-type: inline-size; scrollbar-gutter: stable; }
  /* The picture's color runs on below it and fades into the page. */
  .wash { position: absolute; z-index: -1; inset: 0 0 auto; height: 1250px; background: linear-gradient(color-mix(in oklab, var(--tint) 44%, var(--bg)), color-mix(in oklab, var(--tint) 26%, var(--bg)) 46%, var(--bg)); mask: linear-gradient(#000 60%, transparent); transition: background .8s; }

  .artist > header { position: relative; display: flex; align-items: end; justify-content: space-between; gap: 32px; min-height: clamp(400px, 44cqi, 540px); box-sizing: border-box; padding: 84px calc(var(--gutter) + 10px) 26px var(--gutter); }
  .banner { position: absolute; inset: 0 0 -70px; z-index: -1; overflow: hidden; mask: linear-gradient(#000 52%, transparent); }
  .scene, .melt { position: absolute; inset: 0; }
  .scene img { width: 100%; height: 100%; object-fit: cover; object-position: 50% 42%; filter: brightness(.86); }
  .scene.soft img { scale: 1.25; filter: blur(38px) saturate(1.3) brightness(.72); }
  /* Out of focus towards the bottom, like it runs into the page. */
  .melt { backdrop-filter: blur(18px); mask: linear-gradient(transparent 48%, #000 86%); }
  .banner::after { content: ""; position: absolute; inset: 0; background: linear-gradient(80deg, color-mix(in srgb, var(--bg) 74%, transparent), transparent 62%), linear-gradient(transparent 30%, color-mix(in srgb, color-mix(in oklab, var(--tint) 34%, var(--bg)) 86%, transparent) 88%); }
  @supports (animation-timeline: scroll()) {
    @media(prefers-reduced-motion: no-preference) {
      .scene { animation: drift linear both; animation-timeline: scroll(nearest); animation-range: 0 620px; }
      @keyframes drift { to { transform: translateY(110px) scale(1.06); } }
    }
  }
  .back { position: absolute; top: 20px; left: var(--gutter); width: 44px; height: 44px; padding: 0; border-radius: 50%; border: 1px solid color-mix(in srgb, var(--text) 18%, transparent); background: color-mix(in srgb, var(--bg) 62%, transparent); color: var(--text); }
  .back:hover:enabled { background: var(--text); color: var(--bg); }
  .back :global(svg) { width: 20px; height: 20px; }

  .intro { flex: 1; min-width: 0; container-type: inline-size; }
  h1 { font-size: clamp(34px, calc(150cqi / var(--letters)), 104px); font-weight: 860; font-stretch: 122%; letter-spacing: -.045em; line-height: .98; padding-bottom: .08em; overflow-wrap: break-word; text-wrap: balance; display: -webkit-box; -webkit-line-clamp: 3; line-clamp: 3; -webkit-box-orient: vertical; overflow: hidden; }
  .facts { display: flex; flex-wrap: wrap; gap: 0 8px; margin: 12px 0 0; min-height: 24px; font-weight: 560; color: color-mix(in srgb, var(--text) 86%, transparent); }
  .actions { display: flex; flex-wrap: wrap; gap: 10px; margin-top: 20px; }
  .actions button { min-height: 46px; padding: 0 22px 0 18px; border-radius: 99px; font-weight: 700; color: var(--text); background: color-mix(in srgb, var(--text) 14%, transparent); backdrop-filter: blur(14px); }
  .actions button:hover:enabled { background: color-mix(in srgb, var(--text) 24%, transparent); }
  .actions .play { background: var(--text); color: var(--bg); }
  .actions .play:hover:enabled { background: var(--accent); color: var(--on-accent); }
  .actions .round { width: 46px; padding: 0; }
  .holder { flex: none; width: clamp(240px, 26cqi, 300px); aspect-ratio: 5 / 7; margin-right: 12px; }

  .content { display: grid; grid-template-columns: minmax(0, 1fr); gap: 44px; padding: 22px var(--gutter) 40px; }
  .lead { display: grid; grid-template-columns: minmax(250px, 5fr) 8fr; gap: 30px 34px; }
  .lead.alone { grid-template-columns: minmax(0, 1fr); }
  .lead > *, .content > * { min-width: 0; }
  .title { display: flex; align-items: center; justify-content: space-between; gap: 14px; min-height: 38px; margin-bottom: 8px; }
  .title button, .fold { padding: 7px 14px; border-radius: 99px; border: 1px solid color-mix(in srgb, var(--text) 18%, transparent); color: var(--text); }
  .title button:hover:enabled, .fold:hover:enabled { background: color-mix(in srgb, var(--text) 12%, transparent); }
  .fold { margin: 10px 0 0 12px; }
  .latest { display: flex; flex-direction: column; }
  .latest h2 { display: flex; align-items: center; min-height: 38px; margin-bottom: 8px; }
  .release { position: relative; flex: 1; display: flex; flex-direction: column; justify-content: space-between; gap: 18px; padding: 22px; border-radius: 24px; overflow: hidden; background: color-mix(in srgb, var(--text) 8%, transparent); transition: background-color .25s; }
  .release:hover { background: color-mix(in srgb, var(--text) 12%, transparent); }
  .sleeve { width: min(70%, 250px); transition: transform .6s var(--spring); }
  .release:hover .sleeve { transform: rotate(-2.5deg) scale(1.03); }
  .release:hover .sleeve :global(.record) { transform: translateX(42%) rotate(60deg); }
  .about { display: grid; gap: 2px; padding-right: 62px; color: color-mix(in srgb, var(--text) 80%, transparent); font-size: 14px; }
  .about strong { font-size: clamp(18px, 2.3cqi, 25px); font-weight: 800; font-stretch: 112%; letter-spacing: -.03em; line-height: 1.15; color: var(--text); overflow-wrap: anywhere; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .open { position: absolute; inset: 0; padding: 0; border-radius: inherit; }
  .open:hover:enabled { background: none; }
  .open:active:enabled { transform: none; }
  .go { position: absolute; right: 20px; bottom: 20px; width: 50px; height: 50px; padding: 0; border-radius: 50%; background: var(--text); color: var(--bg); }
  .go:hover:enabled { background: var(--accent); color: var(--on-accent); transform: scale(1.1); }
  .most { display: grid; grid-template-rows: repeat(var(--rows), auto); grid-auto-flow: column; grid-auto-columns: minmax(0, 1fr); gap: 6px 26px; }
  .note { margin: 0; }
  .artist > .note { padding: 0 var(--gutter); }
  .credit { color: var(--muted); }

  @container (max-width: 880px) {
    .lead { grid-template-columns: minmax(0, 1fr); }
    .release { flex-direction: row; align-items: center; justify-content: start; gap: 60px; }
    .sleeve { width: min(38%, 170px); }
    .about { flex: 1; }
    .most { grid-template-rows: none; grid-auto-flow: row; }
  }
  @container (max-width: 640px) {
    .artist > header { flex-direction: column; align-items: start; gap: 22px; }
    .holder { order: -1; }
    .intro { width: 100%; flex: none; }
  }
</style>
