<script lang="ts">
  import { openMenu, type Target } from "../menu";
  import Cover from "./Cover.svelte";
  import GridLabel from "./GridLabel.svelte";
  import GroupLink from "./GroupLink.svelte";

  let { id, number, title, artist, play, unavailable, path, close, tile = false, target }: {
    id: number; number: number; title: string; artist: string; play: () => void;
    unavailable: boolean; path?: string; close?: () => void; tile?: boolean;
    /** What the menu acts on instead, such as a selection. */
    target?: Target;
  } = $props();
</script>

<div class="song" class:tile role="group" oncontextmenu={e => openMenu(e, target ?? { kind: "songs", ids: [id], title, subtitle: artist, missing: unavailable, play })}>
  <span>{number}</span>
  <Cover {id} {tile} />
  <div class="text">
    <button disabled={unavailable} title={path ?? title} aria-label="Play {number}: {title}" onclick={play}>
      {#if tile}<GridLabel>{title}</GridLabel>{:else}{title}{/if}
    </button>
    <small>
      {#if unavailable}Unavailable{path ? ` · ${path}` : ""}
      {:else}<GroupLink name={artist} {close} {tile} />{/if}
    </small>
  </div>
</div>

<style>
  .song { position: relative; display: flex; align-items: center; min-width: 0; flex: 1; gap: 14px; padding: 8px; border-radius: 8px; font-size: 14px; }
  .song:hover { background: var(--raised); }
  .text { min-width: 0; flex: 1; }
  button, small { display: block; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  button { padding: 0; color: inherit; text-align: left; width: 100%; }
  button::before { content: ""; position: absolute; inset: 0; }
  span, small { color: var(--muted); font-size: 13px; }
  @media(max-width: 660px) { .song { gap: 4px; padding: 4px; } }
  .song.tile { flex: 0 0 100%; flex-direction: column; align-items: stretch; padding: 0; gap: 8px; }
  .tile span { position: absolute; top: 6px; left: 6px; z-index: 1; border-radius: 4px; background: #000b; color: white; padding: 2px 6px; pointer-events: none; }
  .tile button { font-weight: 600; }
</style>
