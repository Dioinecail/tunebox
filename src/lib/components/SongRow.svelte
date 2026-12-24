<script lang="ts">
  import type { Track_Serialize as Track } from "../bindings";
  import { openMenu } from "../menu";
  import { time } from "../play";
  import { player } from "../stores/player";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";

  let { track, number, play, plays, share }: {
    track: Track; number: number; play: () => void; plays?: number;
    /** Fills the row up to here, from 0 to 1, to compare it with its neighbours. */
    share?: number;
  } = $props();
  let current = $derived($player?.track?.id === track.id);
  let playing = $derived(current && $player?.status === "Playing");
  const menu = (event: MouseEvent) => openMenu(event, { kind: "songs", ids: [track.id], title: track.title, subtitle: track.artist, missing: track.missing, play });
</script>

<div class="song" class:current role="group" oncontextmenu={menu}>
  {#if share !== undefined}<span class="bar" style:--share={share}></span>{/if}
  <span class="number">{#if playing}<i class="bars"><b></b><b></b><b></b></i>{:else}<span>{number}</span>{/if}<Icon name={playing ? "pause" : "play"} /></span>
  <Cover id={track.id} size={44} />
  <button class="name" disabled={track.missing} title="{track.title}{track.album ? ` · ${track.album}` : ''}" aria-label="{playing ? 'Pause' : 'Play'} {track.title}" onclick={play}>
    <strong>{track.title}</strong>
    <small>{[track.album, track.year].filter(Boolean).join(" · ")}</small>
  </button>
  {#if plays}<span class="plays" title="Your plays">{plays.toLocaleString()} {plays === 1 ? "play" : "plays"}</span>{/if}
  <span class="time">{track.missing ? "Missing" : time(track.duration_ms)}</span>
  <button class="more" aria-label="Actions for {track.title}" title="Actions" onclick={menu}><Icon name="more" /></button>
</div>

<style>
  .song { position: relative; display: flex; align-items: center; gap: 14px; min-width: 0; padding: 7px 6px 7px 12px; border-radius: 12px; isolation: isolate; transition: background-color .18s; }
  .song:hover, .song:has(.name:focus-visible) { background: color-mix(in srgb, var(--text) 8%, transparent); }
  .bar { position: absolute; z-index: -1; inset: 0; border-radius: inherit; background: linear-gradient(90deg, color-mix(in srgb, var(--tint, var(--primary)) 14%, transparent), color-mix(in srgb, var(--tint, var(--primary)) 52%, transparent)); transform-origin: left; transform: scaleX(var(--share)); animation: grow .9s var(--slide) backwards; }
  @keyframes grow { from { transform: scaleX(0); } }
  .number { display: grid; place-items: center; width: 20px; flex: none; font-size: 14px; font-weight: 640; font-variant-numeric: tabular-nums; color: color-mix(in srgb, var(--text) 72%, transparent); }
  .number > :global(*) { grid-area: 1 / 1; }
  .number > :global(svg) { width: 14px; opacity: 0; color: var(--text); }
  .song:hover .number > :not(:global(svg)), .song:has(.name:focus-visible) .number > :not(:global(svg)) { opacity: 0; }
  .song:hover .number > :global(svg), .song:has(.name:focus-visible) .number > :global(svg) { opacity: 1; }
  .name { flex: 1; min-width: 0; display: grid; gap: 0; justify-content: stretch; justify-items: start; padding: 0; border-radius: 0; color: var(--text); text-align: left; }
  /* All of the row plays the song, apart from its menu. */
  .name::before { content: ""; position: absolute; inset: 0; border-radius: 12px; }
  .name:hover:enabled { background: none; }
  .name:active:enabled { transform: none; }
  .name:focus-visible { outline: none; }
  .name:focus-visible::before { outline: 2px solid var(--primary); }
  strong, small { max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  strong { font-size: 15px; font-weight: 640; }
  small { font-size: 13px; font-weight: 480; color: color-mix(in srgb, var(--text) 66%, transparent); }
  .current strong { color: var(--live); }
  .plays, .time { flex: none; font-size: 13px; font-variant-numeric: tabular-nums; color: color-mix(in srgb, var(--text) 72%, transparent); }
  .time { min-width: 40px; text-align: right; }
  .more { position: relative; flex: none; padding: 8px; border-radius: 50%; color: var(--text); opacity: 0; }
  .song:hover .more, .more:focus-visible, .more:global([aria-expanded=true]) { opacity: 1; }
  .bars { display: flex; align-items: end; gap: 2px; height: 13px; }
  .bars b { width: 3px; height: 100%; border-radius: 1px; background: var(--accent); transform-origin: bottom; animation: bounce .7s ease-in-out infinite alternate; }
  .bars b:nth-child(2) { animation-duration: .52s; }
  .bars b:nth-child(3) { animation-duration: .84s; }
  @keyframes bounce { from { transform: scaleY(.25); } }
  @media(prefers-reduced-motion: reduce) { .bar, .bars b { animation: none; } }
</style>
