<script lang="ts">
  import { fly, type TransitionConfig } from "svelte/transition";
  import { backOut, cubicIn } from "svelte/easing";
  import { commands } from "../bindings";
  import { coverUrl } from "../covers";
  import { frame } from "../frame";
  import { artwork, position } from "../layout";
  import { openMenu } from "../menu";
  import { still } from "../motion";
  import { player, seek, send, transportError } from "../stores/player";
  import { ambient } from "../visuals";
  import Disc from "./Disc.svelte";
  import Equalizer from "./Equalizer.svelte";
  import FrameMenu from "./FrameMenu.svelte";
  import GroupLink from "./GroupLink.svelte";
  import Icon from "./Icon.svelte";
  import NowCover from "./NowCover.svelte";
  import Timeline from "./Timeline.svelte";
  import Transport from "./Transport.svelte";
  import Visualizer from "./Visualizer.svelte";
  import Volume from "./Volume.svelte";

  let { panel = $bindable(), stageOpen = $bindable() }: { panel?: "queue" | "lyrics"; stageOpen: boolean } = $props();
  let track = $derived($player?.track);
  let playing = $derived($player?.status === "Playing");
  let error = $derived($transportError || $player?.error);

  // Songs from one album share artwork. Keep that record turning between them
  // and only change discs when the picture does.
  let record = $state.raw<{ id: number; art: string }>();
  $effect(() => {
    const id = track?.id;
    if (!id) { record = undefined; return; }
    let live = true;
    void coverUrl(id).then(art => { if (live && (!record || record.art !== art)) record = { id, art }; });
    return () => { live = false; };
  });
  function drop(_: Element): TransitionConfig {
    return { duration: $still ? 0 : 620, easing: backOut, css: t => `transform: translateX(${(t - 1) * 130}%) rotate(${(t - 1) * 220}deg)` };
  }
  function lift(_: Element): TransitionConfig {
    return { duration: $still ? 0 : 260, easing: cubicIn, css: t => `transform: translateY(${(t - 1) * 120}%) rotate(${(1 - t) * 60}deg); opacity: ${t}` };
  }

  // It already has its place in the queue. Start it over and carry on from there.
  async function restart() {
    await seek(0);
    if (!playing) await send(commands.resume());
  }
  function menu(event: MouseEvent) {
    if (track) openMenu(event, { kind: "songs", ids: [track.id], title: track.title, subtitle: track.artist, play: restart });
  }
  const toggle = (which: typeof panel) => panel = panel === which ? undefined : which;
</script>

<section class="deck" class:playing class:low={$position === "bottom"} aria-label="Now playing">
  {#if $ambient && !$still && !stageOpen && $frame.shape === "Full"}<div class="smoke"><Visualizer mode="strip" {playing} /></div>{/if}
  <div class="bar">
    <button class="platter" class:square={$artwork === "square"} title="Open the visualizer" aria-label="Open the visualizer" onclick={() => stageOpen = true} oncontextmenu={menu}>
      {#if $artwork === "square"}<NowCover flat />{:else}
        {#key record?.art}
          <span in:drop out:lift><Disc id={record?.id} {playing} picture /></span>
        {/key}
      {/if}
    </button>
    <div class="top">
      {#key track?.id}
        <div class="song" role="group" aria-label="Current song" oncontextmenu={menu} in:fly={{ x: 16, duration: $still ? 0 : 320 }}>
          <strong title={track?.title}>{track?.title ?? "Nothing playing"}</strong>
          <small>{#if track}<GroupLink name={track.artist} close={() => panel = undefined} />{:else}Pick a song to drop the needle{/if}</small>
        </div>
      {/key}
      <Volume />
      <div class="tools">
        <button class:enabled={stageOpen} title="Visualizer" aria-label="Visualizer" onclick={() => stageOpen = true}><Icon name="wave" /></button>
        <Equalizer />
        <button class:enabled={panel === "lyrics"} title="Lyrics (L)" aria-label="Lyrics" aria-expanded={panel === "lyrics"} onclick={() => toggle("lyrics")}><Icon name="lyrics" /></button>
        <button class:enabled={panel === "queue"} title="Queue" aria-label="Queue" aria-expanded={panel === "queue"} onclick={() => toggle("queue")}><Icon name="queue" /></button>
        <FrameMenu />
      </div>
    </div>
    <div class="bottom">
      <Transport />
      <Timeline />
    </div>
  </div>
  {#if error}
    <div class="error" role="alert" transition:fly={{ y: $position === "bottom" ? 12 : -12, duration: $still ? 0 : 200 }}>
      <span>{error}</span>
      <button aria-label="Dismiss error" onclick={() => send(commands.stop())}><Icon name="close" /></button>
    </div>
  {/if}
</section>

<style>
  .deck { position: relative; z-index: 4; grid-area: deck; container: deck / inline-size; min-width: 0; border-bottom: 1px solid var(--line); background: linear-gradient(90deg, var(--panel)); }
  .low { border-bottom: 0; border-top: 1px solid var(--line); }
  .smoke { position: absolute; inset: 0; overflow: hidden; opacity: .85; mask: linear-gradient(90deg, #000 9%, #0007 19% 70%, #0008); }
  .bar { position: relative; display: grid; grid-template: "disc top" auto "disc bottom" auto / 112px minmax(0, 1fr); align-items: center; column-gap: 20px; row-gap: 6px; padding: 10px 20px 10px 18px; }
  .platter { grid-area: disc; position: relative; width: 112px; height: 112px; padding: 0; border-radius: 50%; filter: drop-shadow(0 8px 18px #000a); }
  .platter:hover:enabled { background: none; transform: scale(1.04); }
  .square { border-radius: 14px; }
  .platter span { position: absolute; inset: 0; border-radius: 50%; }
  .top { grid-area: top; display: flex; align-items: center; gap: 14px; min-width: 0; }
  .song { flex: 1; min-width: 0; }
  strong, small { display: block; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  strong { font-size: 19px; font-weight: 760; font-stretch: 112%; letter-spacing: -.02em; line-height: 1.25; }
  small { margin-top: 2px; font-size: 14px; color: color-mix(in oklab, var(--text) 84%, var(--bg)); }
  .tools { display: flex; flex: none; }
  .tools > :global(button) { color: color-mix(in oklab, var(--text) 84%, var(--bg)); }
  .tools > :global(button) { padding: 9px; border-radius: 50%; }
  .tools > :global(button:hover:enabled) { color: var(--text); background: color-mix(in srgb, var(--text) 12%, transparent); }
  .tools > :global(button.enabled) { color: var(--live); }
  .bottom { grid-area: bottom; display: flex; align-items: center; gap: 18px; min-width: 0; }
  .error { position: absolute; z-index: 6; top: calc(100% + 10px); left: 50%; translate: -50%; display: flex; align-items: center; gap: 12px; width: max-content; max-width: 90%; box-sizing: border-box; padding: 8px 8px 8px 18px; border-radius: 14px; background: color-mix(in oklab, var(--bg) 78%, var(--warn)); color: var(--warn); font-size: 14px; box-shadow: 0 12px 40px var(--shadow); overflow-wrap: anywhere; }
  .low .error { top: auto; bottom: calc(100% + 10px); }
  @container (max-width: 660px) {
    .bar { grid-template-columns: 76px minmax(0, 1fr); column-gap: 14px; padding-inline: 12px; }
    .platter { width: 76px; height: 76px; }
  }
  @container (max-width: 480px) {
    .bar { grid-template-areas: "disc top" "bottom bottom"; }
    .top { flex-wrap: wrap; gap: 4px 0; }
    .song { flex-basis: 100%; }
    .bottom { flex-direction: column-reverse; align-items: center; gap: 0; }
    .bottom > :global(:last-child) { width: 100%; }
    .tools > :global(button) { padding: 7px; }
  }
</style>
