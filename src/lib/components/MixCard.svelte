<script lang="ts">
  import type { Mix } from "../bindings";
  import { songs } from "../play";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";
  let { mix, play, menu }: { mix: Mix; play: () => void; menu?: (event: MouseEvent) => void } = $props();
</script>

<button class="mix" onclick={play} oncontextmenu={menu} aria-label="Play {mix.name} · {songs(mix.tracks.length)}">
  <span class="art halo">
    {#each mix.covers.slice(0, mix.covers.length < 4 ? 1 : 4) as id (id)}<Cover {id} fill />{:else}<Cover fill />{/each}
    <span class="play"><Icon name="play" /></span>
  </span>
  <span class="text"><strong>{mix.name}</strong><small>{mix.detail}</small></span>
</button>

<style>
  .mix { display: block; width: 100%; min-width: 0; padding: 0; text-align: left; border-radius: 16px; }
  .mix:hover:enabled { background: none; }
  .art { display: grid; grid-template-columns: repeat(auto-fit, minmax(40%, 1fr)); grid-auto-rows: minmax(0, 1fr); aspect-ratio: 16 / 10; border-radius: 16px; overflow: hidden; }
  .art > :global(span:not(.play)) { border-radius: 0; transition: transform .6s var(--out); }
  .mix:hover .art > :global(span:not(.play)) { transform: scale(1.07); }
  .art::after { background: linear-gradient(transparent 40%, #000a); mask: none; mix-blend-mode: normal; opacity: 1; }
  .play { position: absolute; z-index: 4; right: 12px; bottom: 12px; display: grid; place-items: center; width: 42px; height: 42px; border-radius: 50%; background: var(--accent); color: var(--on-accent); opacity: 0; transform: translateY(12px) scale(.7); transition: opacity .18s, transform .45s var(--spring); }
  .mix:hover .play, .mix:focus-visible .play { opacity: 1; transform: none; }
  .text { display: grid; padding: 10px 2px 0; }
  strong, small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  strong { color: var(--text); font-size: 15px; font-weight: 680; }
  small { color: var(--muted); font-size: 13px; font-weight: 480; }
</style>
