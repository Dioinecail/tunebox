<script lang="ts">
  import Cover from "./Cover.svelte";
  import GridLabel from "./GridLabel.svelte";
  import Icon from "./Icon.svelte";
  import type { Category } from "../bindings";
  let { name, subtitle, count, cover, kind, open, play, disabled = false }: {
    name: string; subtitle?: string; count: number; cover?: number | null;
    kind: Category | "playlists"; open: () => void; play?: () => void; disabled?: boolean;
  } = $props();
</script>

<div class="card" class:disabled>
  <div class="art">
    <Cover id={cover ?? undefined} tile fallback={kind} />
    {#if play}
      <button class="play" type="button" {disabled} aria-label="Play {name}" title="Play {name}" onclick={play}>
        <Icon name="play" />
      </button>
    {/if}
  </div>
  <button class="open" type="button" {disabled}
    aria-label={`Open ${name}${subtitle ? ` · ${subtitle}` : ""} · ${count} ${count === 1 ? "song" : "songs"}`}
    title={subtitle ? `${name} · ${subtitle}` : name} onclick={open}>
    <strong><GridLabel>{name}</GridLabel></strong>
    {#if subtitle}<span><GridLabel>{subtitle}</GridLabel></span>{/if}
    <small>{count} {count === 1 ? "song" : "songs"}</small>
  </button>
</div>

<style>
  .card { position: relative; display: flex; flex-direction: column; align-items: start; justify-content: start; box-sizing: border-box; width: 100%; min-width: 0; gap: 3px; padding: 8px; text-align: left; border-radius: 12px; }
  .card:hover { background: var(--hover); }
  .card.disabled { opacity: .55; }
  .art { position: relative; width: 100%; }
  .play { position: absolute; right: 5px; bottom: 5px; z-index: 2; display: grid; place-items: center; width: 30px; height: 30px; padding: 0; border-radius: 50%; background: var(--accent-fill); color: var(--on-accent); box-shadow: 0 2px 8px #0008; opacity: 0; pointer-events: none; transition: opacity .12s; }
  .card:hover .play, .card:has(:focus-visible) .play { opacity: 1; pointer-events: auto; }
  .play:hover:enabled { background: var(--accent-hover); color: var(--on-accent); }
  .play :global(svg) { width: 16px; height: 16px; }
  .open { display: flex; flex-direction: column; align-items: start; width: 100%; gap: 3px; padding: 0; text-align: left; font: inherit; }
  .open::before { content: ""; position: absolute; inset: 0; border-radius: 12px; }
  .open:hover:enabled { background: transparent; color: inherit; }
  strong, span, small { max-width: 100%; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  strong { color: var(--text); margin-top: 5px; font-weight: 600; }
  span, small { color: var(--muted); font-size: 13px; }
</style>
