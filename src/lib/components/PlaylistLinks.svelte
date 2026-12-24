<script lang="ts">
  import { commands } from "../bindings";
  import { openMenu } from "../menu";
  import { send } from "../stores/player";
  import { openPlaylist, playlists } from "../stores/playlists";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";

  let { showing, open }: { showing: boolean; open: (id: number) => void } = $props();
</script>

{#each $playlists as { id, name, count, cover_id } (id)}
  {@const active = showing && $openPlaylist === id}
  <div class:active role="group" oncontextmenu={e => openMenu(e, { kind: "playlist", id, name, count, cover: cover_id })}>
    <button class="name" title={name} aria-current={active ? "page" : undefined} onclick={() => open(id)}>
      <Cover id={cover_id ?? undefined} size={28} fallback="playlists" /><span>{name}</span>
    </button>
    <button class="play" disabled={!count} title="Play {name}" aria-label="Play {name}"
      onclick={() => send(commands.playContext({ Playlist: { id, entry: null } }))}><Icon name="play" /></button>
  </div>
{:else}
  <small>Playlists you make show up here.</small>
{/each}

<style>
  div { position: relative; border-radius: 10px; }
  div:hover { background: var(--raised); }
  .active, .active:hover { background: color-mix(in srgb, var(--primary) 12%, transparent); }
  .active .name { color: var(--link); }
  .name { width: 100%; justify-content: start; gap: 11px; padding: 5px 10px; }
  div:hover .name, .name:has(+ .play:focus-visible) { padding-right: 34px; }
  button:hover:enabled { background: none; }
  span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  small { display: block; margin: 6px 14px; color: var(--muted); line-height: 1.5; }
  .play { position: absolute; right: 2px; top: 50%; translate: 0 -50%; padding: 8px; color: var(--live); opacity: 0; }
  .play :global(svg) { width: 14px; height: 14px; }
  div:hover .play:enabled, .play:focus-visible { opacity: 1; }
</style>
