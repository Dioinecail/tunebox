<script lang="ts">
  import { fly } from "svelte/transition";
  import { openMenu } from "../menu";
  import { still } from "../motion";
  import { player, transportError } from "../stores/player";
  import { ambient } from "../visuals";
  import FrameButtons from "./FrameButtons.svelte";
  import GroupLink from "./GroupLink.svelte";
  import NowCover from "./NowCover.svelte";
  import Timeline from "./Timeline.svelte";
  import TracksPanel from "./TracksPanel.svelte";
  import Transport from "./Transport.svelte";
  import Visualizer from "./Visualizer.svelte";
  import Volume from "./Volume.svelte";

  let track = $derived($player?.track);
  let playing = $derived($player?.status === "Playing");
  let error = $derived($transportError || $player?.error);
  function menu(event: MouseEvent) {
    if (track) openMenu(event, { kind: "songs", ids: [track.id], title: track.title, subtitle: track.artist, playing: true });
  }
</script>

<main aria-label="Compact player">
  {#if $ambient && !$still}<div class="behind"><Visualizer mode="strip" {playing} /></div>{/if}
  <div class="both">
    <section aria-label="Now playing">
      <div class="cover" class:playing role="group" aria-label="Album cover" oncontextmenu={menu}><NowCover /></div>
      <div class="head">
        {#key track?.id}
          <div class="song" role="group" aria-label="Current song" oncontextmenu={menu} in:fly={{ x: 16, duration: $still ? 0 : 320 }}>
            <strong title={track?.title}>{track?.title ?? "Nothing playing"}</strong>
            <small>{#if track}<GroupLink name={track.artist} />{:else}Pick a song in the library{/if}</small>
          </div>
        {/key}
        <FrameButtons />
      </div>
      {#if error}<p class="error" role="alert">{error}</p>{/if}
      <Timeline />
      <div class="keys"><Transport /><Volume /></div>
    </section>
    <TracksPanel />
  </div>
</main>

<style>
  main { grid-area: main; position: relative; container: compact / size; min-height: 0; min-width: 0; background: linear-gradient(180deg, var(--panel)); }
  .behind { position: absolute; inset: 0 0 auto; height: 62%; overflow: hidden; mask: linear-gradient(#000 60%, transparent); }
  .behind::after { content: ""; position: absolute; inset: 0; background: linear-gradient(transparent 42%, color-mix(in srgb, var(--bg) 56%, transparent) 72%); }
  .both { display: flex; flex-direction: column; height: 100%; }
  /* The shade of the list reaches past its edge and must not cover the player. */
  section { position: relative; z-index: 1; flex: none; display: flex; flex-direction: column; gap: 6px; padding: 18px 16px 8px; }
  .cover { align-self: center; width: min(100%, clamp(104px, 100cqh - 430px, 40cqh)); margin-bottom: 10px; border-radius: 18px; filter: drop-shadow(0 16px 30px #000b); transition: scale .6s var(--spring); }
  .cover:not(.playing) { scale: .955; }
  /* Above the shadow of the cover. */
  .head { position: relative; display: flex; align-items: center; gap: 8px; min-width: 0; }
  .song { flex: 1; min-width: 0; }
  strong, small { display: block; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  strong { font-size: 20px; font-weight: 780; font-stretch: 112%; letter-spacing: -.02em; line-height: 1.25; }
  small { margin-top: 2px; font-size: 14px; color: color-mix(in oklab, var(--text) 84%, var(--bg)); }
  .error { margin: 2px 0; padding: 7px 12px; border-radius: 12px; background: color-mix(in oklab, var(--bg) 78%, var(--warn)); color: var(--warn); font-size: 13px; line-height: 1.35; overflow-wrap: anywhere; }
  section > :global(div:has(> .slider)) { flex: none; }
  .keys { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
  .keys > :global(.volume) { flex: 0 1 112px; }
  .both > :global(aside) { min-height: 0; }
  @container compact (max-width: 384px) {
    .keys > :global(.volume) { flex: none; width: auto; }
    .keys > :global(.volume input) { display: none; }
  }
  /* Wide and low: the songs go beside the player. */
  @container compact (min-width: 640px) and (min-aspect-ratio: 1/1) {
    .behind { inset: 0 auto 0 0; width: 64%; height: auto; mask: linear-gradient(90deg, #000 60%, transparent); }
    .both { flex-direction: row; }
    section { width: 46%; box-sizing: border-box; justify-content: center; padding: 20px 28px; }
    .cover { width: min(100%, 100cqh - 230px); margin-bottom: 18px; }
    .both > :global(aside) { padding-top: 18px; }
  }
</style>
