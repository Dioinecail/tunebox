<script lang="ts">
  import Cover from "./Cover.svelte";
  import GridLabel from "./GridLabel.svelte";
  import Icon from "./Icon.svelte";
  import { songs } from "../play";
  import type { Category } from "../bindings";
  let { name, subtitle, count, detail, cover, kind, open, play, disabled = false, expanded }: {
    name: string; subtitle?: string; count: number; cover?: number | null;
    /** Shown in place of the song count. */
    detail?: string;
    /** Set for tiles that slide open in place. */
    expanded?: boolean;
    kind: Category | "playlists"; open: () => void; play?: () => void; disabled?: boolean;
  } = $props();
</script>

<div class="card" class:disabled class:expanded>
  <div class="art halo" class:round={kind === "Artist"}>
    <Cover id={cover ?? undefined} tile fallback={kind} />
    {#if play}
      <button class="play" type="button" {disabled} aria-label="Play {name}" title="Play {name}" onclick={play}><Icon name="play" /></button>
    {/if}
  </div>
  <button class="open" type="button" {disabled} aria-expanded={expanded}
    aria-label={`Open ${name}${subtitle ? ` · ${subtitle}` : ""} · ${songs(count)}`}
    title={subtitle ? `${name} · ${subtitle}` : name} onclick={open}>
    <strong><GridLabel>{name}</GridLabel></strong>
    <span><GridLabel>{subtitle || detail || songs(count)}</GridLabel></span>
    {#if subtitle && detail}<span>{detail}</span>{/if}
  </button>
</div>

<style>
  .card { position: relative; min-width: 0; }
  .card.disabled { opacity: .55; }
  /* Above the open button so play can be pressed. The rest lets clicks through. */
  .art { z-index: 1; pointer-events: none; width: 100%; aspect-ratio: 1; border-radius: 12px; box-shadow: 0 10px 24px -14px #000; transition: transform .5s var(--spring), box-shadow .3s; }
  .art.round { border-radius: 50%; }
  .card:hover .art { transform: translateY(-4px) scale(1.015); box-shadow: 0 22px 36px -18px color-mix(in srgb, var(--primary) 80%, transparent); }
  .expanded .art { transform: scale(.94); box-shadow: 0 0 0 3px var(--accent); }
  .play { position: absolute; right: 10px; bottom: 10px; z-index: 4; width: 42px; height: 42px; padding: 0; border-radius: 50%; background: var(--accent); color: var(--on-accent); box-shadow: 0 8px 20px -4px #000b; opacity: 0; pointer-events: none; transform: translateY(12px) scale(.7); transition: opacity .18s, transform .45s var(--spring); }
  .card:hover .play, .card:has(:focus-visible) .play { opacity: 1; pointer-events: auto; transform: none; }
  .play:hover:enabled { background: var(--accent); color: var(--on-accent); transform: scale(1.1); }
  .open { display: grid; grid-template-columns: minmax(0, 1fr); gap: 1px; width: 100%; padding: 10px 2px 0; color: var(--text); font: inherit; text-align: left; }
  /* The whole card opens it, while the names on top can still scroll. */
  .open::before { content: ""; position: absolute; inset: 0; border-radius: 12px; }
  .open:hover:enabled { background: none; }
  .open:focus-visible { outline: none; }
  .open:focus-visible::before { outline: 2px solid var(--primary); outline-offset: 2px; }
  .open:active:enabled { transform: none; }
  strong, span { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  strong { font-size: 14px; font-weight: 640; }
  span { color: var(--muted); font-size: 13px; }
</style>
