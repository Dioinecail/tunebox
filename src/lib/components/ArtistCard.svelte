<script lang="ts">
  import type { Artist_Serialize as Artist } from "../bindings";
  import { still, tilt } from "../motion";
  import Cover from "./Cover.svelte";

  // A card that gives way under the pointer like one held in the hand. It shows
  // what the listener and the artist have been through, with the photo on its back.
  let { artist, picture, colors }: { artist: Artist; picture: string; colors: string[] } = $props();
  let turned = $state(false);
  let covers = $derived(artist.albums.slice(0, 3));
  function span(ms: number) {
    const hours = ms / 3_600_000;
    return hours >= 10 ? `${Math.round(hours).toLocaleString()} hr` : hours >= 1 ? `${hours.toFixed(1)} hr` : `${Math.round(hours * 60)} min`;
  }
  function ago(seconds: number) {
    const day = (date: Date) => new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();
    const date = new Date(seconds * 1000);
    const days = Math.round((day(new Date()) - day(date)) / 86_400_000);
    return days < 1 ? "Today" : days === 1 ? "Yesterday" : days < 14 ? `${days} days ago`
      : date.toLocaleDateString("en", days < 300 ? { month: "short", day: "numeric" } : { month: "short", year: "numeric" });
  }
  let since = $derived(artist.first_play ? new Date(artist.first_play * 1000).toLocaleDateString("en", { month: "long", year: "numeric" }) : "");
  // Without any plays, the card tells what there is to discover instead.
  let known = $derived(artist.plays > 0);
  let figure = $derived((known ? artist.plays : artist.songs).toLocaleString());
  let share = $derived(artist.songs ? artist.heard_songs / artist.songs : 0);
  let pick = $derived(known ? artist.most_played[0] : artist.top[0]);
</script>

<button class="holder" class:turned aria-pressed={turned} aria-label="{artist.name}. {turned ? 'Show your history' : 'Show the photo'}"
  title={turned ? "Show your history" : "Show the photo"} onclick={() => turned = !turned} use:tilt={!$still}
  style:--one={colors[0]} style:--two={colors[1]} style:--three={colors[2]}>
  <span class="glow"></span>
  <span class="card">
    <span class="side">
      <span class="face"><span class="beam"></span></span>
      <span class="stats">
        <span class="head">
          <span class="big" style:--digits={figure.length}>{figure}<small>{known ? artist.plays === 1 ? "play" : "plays" : artist.songs === 1 ? "song to discover" : "songs to discover"}</small></span>
          {#if artist.rank}<span class="rank">#{artist.rank.toLocaleString()}<small>most played</small></span>{/if}
        </span>
        <span class="heard">
          <span><span><b>{artist.heard_songs.toLocaleString()}</b> of {artist.songs.toLocaleString()} songs heard</span><b>{share > 0 && share < .01 ? "<1" : Math.floor(share * 100)}%</b></span>
          <span class="track"><span style:width="{share ? Math.max(4, share * 100) : 0}%"></span></span>
        </span>
        <span class="tiles">
          {#if known}
            <span><b>{span(artist.heard_ms ?? 0)}</b><small>listened</small></span>
            <span><b>{ago(artist.last_play ?? 0)}</b><small>last played</small></span>
          {:else}
            <span><b>{span(artist.duration_ms ?? 0)}</b><small>of music</small></span>
            <span><b>{artist.albums.length || artist.appears_on.length}</b><small>{(artist.albums.length || artist.appears_on.length) === 1 ? "album" : "albums"}</small></span>
          {/if}
        </span>
        {#if pick}
          <span class="pick">
            <Cover id={pick.track.id} size={66} />
            <span><small>{known ? "Your favorite" : "Start with"}</small><b>{pick.track.title}</b>{#if known}<small class="times">{pick.plays.toLocaleString()} {pick.plays === 1 ? "play" : "plays"}</small>{/if}</span>
          </span>
        {/if}
        {#if since}<span class="since">Together since {since}</span>{/if}
      </span>
    </span>
    <span class="side back">
      <span class="face">
        <span class="photo">
          {#if picture}<img src={picture} alt="" draggable="false" />{:else}<Cover id={artist.cover_id} fill large full fallback="Artist" />{/if}
        </span>
        <span class="foil"></span>
        <span class="shade"></span>
        <span class="glare"></span>
      </span>
      <span class="label">
        <strong>{artist.name}</strong>
        {#if artist.genres.length}<span>{artist.genres.slice(0, 2).join(", ")}</span>{/if}
      </span>
      {#if covers.length > 1}
        <span class="covers">{#each covers as album, i (album.name)}<span class="cover" style:--i={i}><Cover id={album.cover_id} size={52} /></span>{/each}</span>
      {/if}
    </span>
  </span>
</button>

<style>
  @property --turn { syntax: "<number>"; inherits: true; initial-value: 0; }
  /* The holder stays put, so the pointer never slides off a card that turns away. */
  .holder { --turn: 0; position: relative; display: block; flex: none; width: 100%; aspect-ratio: 5 / 7; padding: 0; border-radius: 24px; perspective: 950px; font: inherit; color: white; text-align: left; transition: --turn .9s var(--spring); }
  .holder.turned { --turn: 1; }
  .holder:hover:enabled { background: none; color: white; }
  .holder:active:enabled { transform: none; }
  .holder:focus-visible { outline-offset: 8px; }
  .card { position: relative; display: block; width: 100%; height: 100%; transform-style: preserve-3d; will-change: transform;
    transform: rotateX(calc(var(--tilt-y, 0) * -15deg)) rotateY(calc(var(--tilt-x, 0) * 18deg + var(--turn) * 180deg)) scale(calc(1 + var(--near, 0) * .035)); }
  /* Apart from the card, or it would come out in front once that is turned over. */
  .glow { position: absolute; inset: 5%; border-radius: 40px; background: color-mix(in oklab, var(--one) 60%, black); filter: blur(34px); opacity: calc(.6 + var(--near, 0) * .3);
    translate: calc(var(--tilt-x, 0) * -22px) calc(26px - var(--tilt-y, 0) * 18px); }
  .side { position: absolute; inset: 0; transform-style: preserve-3d; }
  .back { transform: rotateY(180deg); }
  .face, .stats > *, .label, .covers, .cover { backface-visibility: hidden; }
  .face { position: absolute; inset: 0; overflow: hidden; border-radius: 24px; background: radial-gradient(120% 90% at 0 0, color-mix(in oklab, var(--one) 42%, #0b0c10), #0b0c10 75%); }
  /* A soft light that follows the pointer. */
  .beam { position: absolute; inset: 0; mix-blend-mode: screen; opacity: calc(var(--near, 0) * .5);
    background: radial-gradient(circle at calc(50% + var(--tilt-x, 0) * 50%) calc(50% + var(--tilt-y, 0) * 50%), color-mix(in oklab, var(--three) 70%, transparent), color-mix(in oklab, var(--one) 40%, transparent) 38%, transparent 72%); }
  /* The rim catches the light on the side of the pointer. */
  .face::after { content: ""; position: absolute; inset: 0; z-index: 4; border-radius: inherit; padding: 2px;
    background: radial-gradient(260px circle at calc(50% + var(--tilt-x, 0) * 50%) calc(50% + var(--tilt-y, 0) * 50%), color-mix(in srgb, var(--three) 45%, white), color-mix(in srgb, var(--one) 60%, transparent) 55%, #ffffff24);
    mask: linear-gradient(#000 0 0) content-box exclude, linear-gradient(#000 0 0); }
  .photo { position: absolute; inset: -6%; transform: translate(calc(var(--tilt-x, 0) * -3%), calc(var(--tilt-y, 0) * -3%)); }
  .photo img { display: block; width: 100%; height: 100%; object-fit: cover; object-position: 50% 30%; }
  .shade { position: absolute; inset: 45% 0 0; background: linear-gradient(transparent, #06070bd9 80%); }
  .foil { position: absolute; inset: 0; mix-blend-mode: color-dodge; opacity: calc(var(--near, 0) * .42);
    background: linear-gradient(115deg, transparent 22%, var(--one) 36%, var(--three) 46%, var(--two) 56%, transparent 72%) calc(50% + var(--tilt-x, 0) * 55%) calc(50% + var(--tilt-y, 0) * 55%) / 240% 240%; }
  .glare { position: absolute; inset: 0; mix-blend-mode: soft-light; opacity: calc(var(--near, 0) * .9);
    background: radial-gradient(circle at calc(50% + var(--tilt-x, 0) * 50%) calc(50% + var(--tilt-y, 0) * 50%), white, transparent 58%); }
  /* The pointer moves the other way for the side that faces away. */
  .back .glare, .back .foil { transform: scaleX(-1); }
  /* These float in front of the picture and move more than it does. */
  .label { position: absolute; left: 20px; right: 20px; bottom: 20px; display: grid; gap: 1px; transform: translateZ(30px); text-shadow: 0 2px 14px #000a; }
  .label strong { font-size: 23px; font-weight: 820; font-stretch: 114%; letter-spacing: -.03em; line-height: 1.12; overflow-wrap: anywhere; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .label span { font-size: 14px; font-weight: 560; color: #ffffffc9; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .covers { position: absolute; transform-style: preserve-3d; top: 18px; right: -14px; display: grid; gap: 8px; transform: translateZ(74px); }
  .cover { display: block; border-radius: 18%; box-shadow: 0 10px 22px -6px #000c; transform: translateZ(calc(var(--i) * -14px)) rotate(calc(4deg - var(--i) * 4deg)); }
  .stats { position: absolute; inset: 0; transform-style: preserve-3d; display: flex; flex-direction: column; justify-content: space-between; gap: 8px; padding: 8.5% 9%; box-sizing: border-box; font-size: 13px; line-height: 1.3; color: #ffffffc4; }
  .stats b { font-weight: 720; color: white; }
  .stats small { display: block; font-size: 13px; font-weight: 560; font-stretch: 100%; letter-spacing: 0; line-height: 1.25; color: #ffffffc4; }
  .head { display: flex; align-items: flex-end; justify-content: space-between; gap: 10px; transform: translateZ(34px); }
  .big, .rank { font-weight: 860; font-stretch: 118%; letter-spacing: -.05em; line-height: .92; color: white; }
  .big { font-size: min(74px, 180px / var(--digits)); }
  .rank { flex: none; font-size: 32px; text-align: right; color: color-mix(in oklab, var(--three) 55%, white); }
  .big small, .rank small { margin-top: 5px; }
  .heard { display: grid; gap: 7px; transform: translateZ(16px); }
  .heard > :first-child { display: flex; justify-content: space-between; gap: 8px; }
  .track { display: block; height: 8px; border-radius: 9px; background: #ffffff24; overflow: hidden; }
  .track span { display: block; height: 100%; border-radius: inherit; background: linear-gradient(90deg, color-mix(in oklab, var(--one) 65%, white), color-mix(in oklab, var(--three) 45%, white)); }
  .tiles { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; transform: translateZ(22px); }
  .tiles > span { min-width: 0; padding: 9px 11px; border-radius: 13px; background: #ffffff14; }
  .tiles b { display: block; font-size: 17px; font-weight: 780; letter-spacing: -.02em; line-height: 1.2; white-space: nowrap; }
  .pick { display: flex; align-items: center; gap: 12px; transform: translateZ(30px); }
  .pick > span:last-child { min-width: 0; }
  .pick b { font-size: 17px; font-weight: 780; letter-spacing: -.02em; line-height: 1.15; overflow-wrap: anywhere; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .stats .times { margin-top: 3px; font-weight: 680; color: color-mix(in oklab, var(--three) 55%, white); }
  .since { transform: translateZ(12px); }
</style>
