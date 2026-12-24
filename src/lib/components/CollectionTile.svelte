<script lang="ts">
  import Artists from "./Artists.svelte";
  import Cover from "./Cover.svelte";
  import GridLabel from "./GridLabel.svelte";
  import Icon from "./Icon.svelte";
  import { songs } from "../play";
  import type { Category } from "../bindings";
  let { name, artists, subtitle, count, detail, cover, picture, kind, open, play, menu, disabled = false, expanded }: {
    name: string; count: number; cover?: number | null;
    /** Who made it. Each name leads to its artist. */
    artists?: string[];
    subtitle?: string;
    /** A photo to show instead of a cover. */
    picture?: string;
    /** Shown in place of the song count. */
    detail?: string;
    /** Set for tiles that slide open in place. */
    expanded?: boolean;
    kind: Category | "playlists"; open: () => void; play?: () => void; disabled?: boolean;
    menu?: (event: MouseEvent) => void;
  } = $props();
  let by = $derived(artists?.join(", ") || subtitle);
</script>

<div class="card" class:disabled class:expanded role="group" oncontextmenu={menu}>
  <div class="art halo" class:round={kind === "Artist"}>
    {#if picture}<img src={picture} alt="" loading="lazy" decoding="async" />{:else}<Cover id={cover ?? undefined} tile fallback={kind} />{/if}
    {#if play}
      <button class="play" type="button" {disabled} aria-label="Play {name}" title="Play {name}" onclick={play}><Icon name="play" /></button>
    {/if}
  </div>
  {#if menu}<button class="more" type="button" aria-label="Actions for {name}" title="Actions" onclick={menu}><Icon name="more" /></button>{/if}
  <button class="open" type="button" {disabled} aria-expanded={expanded}
    aria-label={`Open ${name}${by ? ` · ${by}` : ""} · ${songs(count)}`}
    title={by ? `${name} · ${by}` : name} onclick={open}>
    <strong><GridLabel>{name}</GridLabel></strong>
  </button>
  <div class="about">
    <GridLabel>{#if artists?.length}<Artists names={artists} />{:else}{subtitle || detail || songs(count)}{/if}</GridLabel>
    {#if by && detail}<span>{detail}</span>{/if}
  </div>
</div>

<style>
  .card { position: relative; min-width: 0; }
  .card.disabled { opacity: .55; }
  /* Above the open button so play can be pressed. The rest lets clicks through. */
  .art { z-index: 1; pointer-events: none; width: 100%; aspect-ratio: 1; border-radius: 12px; box-shadow: 0 10px 24px -14px #000; transition: transform .5s var(--spring), box-shadow .3s; }
  .art.round { border-radius: 50%; }
  img { display: block; width: 100%; height: 100%; object-fit: cover; border-radius: inherit; }
  .card:hover .art { transform: translateY(-4px) scale(1.015); box-shadow: 0 22px 36px -18px color-mix(in srgb, var(--primary) 80%, transparent); }
  .expanded .art { transform: scale(.94); box-shadow: 0 0 0 3px var(--accent); }
  .play { position: absolute; right: 10px; bottom: 10px; z-index: 4; width: 42px; height: 42px; padding: 0; border-radius: 50%; background: var(--accent); color: var(--on-accent); box-shadow: 0 8px 20px -4px #000b; opacity: 0; pointer-events: none; transform: translateY(12px) scale(.7); transition: opacity .18s, transform .45s var(--spring); }
  .card:hover .play, .card:has(:focus-visible) .play { opacity: 1; pointer-events: auto; transform: none; }
  .play:hover:enabled { background: var(--accent); color: var(--on-accent); transform: scale(1.1); }
  .more { position: absolute; z-index: 2; top: 8px; right: 8px; width: 32px; height: 32px; padding: 0; border-radius: 50%; background: #05070dbf; color: white; opacity: 0; }
  .more:hover:enabled { background: #05070d; color: white; }
  .card:hover .more, .more:focus-visible, .more:global([aria-expanded=true]) { opacity: 1; }
  .open { display: block; width: 100%; padding: 10px 2px 0; border-radius: 0; color: var(--text); font: inherit; text-align: left; }
  /* The whole card opens it. Only the names of artists lead somewhere else. */
  .open::before { content: ""; position: absolute; inset: 0; border-radius: 12px; }
  .open:hover:enabled { background: none; }
  .open:focus-visible { outline: none; }
  .open:focus-visible::before { outline: 2px solid var(--primary); outline-offset: 2px; }
  .open:active:enabled { transform: none; }
  .about { position: relative; z-index: 1; pointer-events: none; padding: 1px 2px 0; color: var(--muted); font-size: 13px; }
  .about > span { display: block; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  strong { display: block; font-size: 14px; font-weight: 640; }
</style>
