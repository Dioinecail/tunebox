<script lang="ts">
  import { fly } from "svelte/transition";
  import { commands } from "../bindings";
  import { become } from "../frame";
  import { still } from "../motion";
  import { player, transportError } from "../stores/player";
  import { ambient } from "../visuals";
  import FrameButtons from "./FrameButtons.svelte";
  import GroupLink from "./GroupLink.svelte";
  import NowCover from "./NowCover.svelte";
  import Timeline from "./Timeline.svelte";
  import Transport from "./Transport.svelte";
  import Visualizer from "./Visualizer.svelte";
  import Volume from "./Volume.svelte";

  let track = $derived($player?.track);
  let playing = $derived($player?.status === "Playing");
  let error = $derived($transportError || $player?.error);
  // Without a title bar, everything that isn't a control moves the window.
  function grab(event: MouseEvent) {
    if (event.button || (event.target as Element).closest("button, input, a")) return;
    event.preventDefault();
    if (event.detail === 2) void become("Full");
    else void commands.dragWindow().catch(() => { /* It stays where it is. */ });
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions (Windows moves windows with the keyboard by itself.) -->
<main aria-label="Miniplayer" onmousedown={grab}>
  {#if $ambient && !$still}<div class="behind"><Visualizer mode="strip" {playing} /></div>{/if}
  <div class="both">
    <div class="cover"><NowCover flat /></div>
    <section aria-label="Now playing">
      {#key track?.id}
        <div class="song" in:fly={{ x: 14, duration: $still ? 0 : 320 }}>
          <strong title={track?.title}>{track?.title ?? "Nothing playing"}</strong>
          {#if error}<small class="error" role="alert" title={error}>{error}</small>
          {:else}<small>{#if track}<GroupLink name={track.artist} />{:else}Pick a song in the library{/if}</small>{/if}
        </div>
      {/key}
      <div class="keys"><Transport brief /><Volume /></div>
      <Timeline />
    </section>
  </div>
  <div class="tools"><FrameButtons /></div>
</main>

<style>
  main { grid-area: main; position: relative; container: mini / size; min-height: 0; min-width: 0; overflow: hidden; background: linear-gradient(90deg, var(--panel)); cursor: default; user-select: none; }
  .behind { position: absolute; inset: 0; opacity: .85; mask: linear-gradient(90deg, #000, #0008 60%); }
  .both { display: flex; height: 100%; }
  .cover { position: relative; flex: none; align-self: center; width: min(100cqh, 46cqw); }
  section { position: relative; flex: 1; min-width: 0; display: flex; flex-direction: column; justify-content: center; gap: 2px; padding: 8px 14px 6px 16px; }
  section > :global(div) { flex: none; }
  strong, small { display: block; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  strong { font-size: 16px; font-weight: 760; font-stretch: 112%; letter-spacing: -.02em; line-height: 1.25; }
  small { margin-top: 1px; font-size: 13px; color: color-mix(in oklab, var(--text) 84%, var(--bg)); }
  .error { color: var(--warn); }
  .keys { display: flex; align-items: center; justify-content: space-between; margin-left: -9px; }
  .keys > :global(.volume) { flex: 0 1 96px; }
  /* Out of the way of the title until the pointer comes. */
  .tools { position: absolute; top: 0; right: 0; padding: 6px 6px 10px 44px; border-bottom-left-radius: 30px; background: linear-gradient(90deg, transparent, var(--bg) 40px); opacity: 0; transition: opacity .18s; }
  main:hover .tools, .tools:focus-within { opacity: 1; }
  @container mini (max-width: 460px) {
    .keys > :global(.volume) { flex: none; width: auto; }
    .keys > :global(.volume input) { display: none; }
  }
  @container mini (max-width: 384px) and (min-aspect-ratio: 7/4) {
    .keys :global(:is([aria-label=Shuffle], [aria-label^=Repeat])) { display: none; }
  }
  /* Pulled taller, the cover moves to the top. */
  @container mini (max-aspect-ratio: 7/4) {
    .both { flex-direction: column; }
    .cover { width: min(100cqw, 100cqh - 122px); }
    section { width: 100%; box-sizing: border-box; padding-bottom: 10px; }
    .behind { mask: none; }
  }
</style>
