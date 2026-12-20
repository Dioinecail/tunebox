<script lang="ts">
  import Cover from "./Cover.svelte";
  import GroupLink from "./GroupLink.svelte";

  let { id, number, title, artist, play, unavailable, path, close }: {
    id: number; number: number; title: string; artist: string; play: () => void;
    unavailable: boolean; path?: string; close?: () => void;
  } = $props();
</script>

<div class="song">
  <span>{number}</span>
  <Cover {id} />
  <div class="text">
    <button disabled={unavailable} title={path ?? title} aria-label="Play {number}: {title}" onclick={play}>{title}</button>
    <small>
      {#if unavailable}Unavailable{path ? ` · ${path}` : ""}
      {:else}<GroupLink name={artist} {close} />{/if}
    </small>
  </div>
</div>

<style>
  .song { position: relative; display: flex; align-items: center; min-width: 0; flex: 1; gap: 14px; padding: 8px; border-radius: 8px; font-size: 14px; }
  .song:hover { background: #252b28; }
  .text { min-width: 0; flex: 1; }
  button, small { display: block; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  button { padding: 0; color: inherit; text-align: left; width: 100%; }
  button::after { content: ""; position: absolute; inset: 0; }
  span, small { color: #a3afa8; font-size: 13px; }
  @media(max-width: 660px) { .song { gap: 4px; padding: 4px; } }
</style>
