<script lang="ts">
  import { onMount } from "svelte";
  import { fly } from "svelte/transition";
  import { player } from "../stores/player";
  import { still } from "../motion";
  import Disc from "./Disc.svelte";
  import Icon from "./Icon.svelte";
  import GroupLink from "./GroupLink.svelte";
  import LevelRing from "./LevelRing.svelte";
  import Timeline from "./Timeline.svelte";
  import Transport from "./Transport.svelte";
  import SlidingTabs from "./SlidingTabs.svelte";
  import Visualizer from "./Visualizer.svelte";
  import InkButton from "./InkButton.svelte";
  import { visual, visuals } from "../visuals";

  let { close }: { close: () => void } = $props();
  let dialog: HTMLDialogElement;
  let idle = $state(false);
  let timer = 0;
  let track = $derived($player?.track);
  let playing = $derived($player?.status === "Playing");
  function stir() {
    idle = false;
    clearTimeout(timer);
    timer = window.setTimeout(() => idle = playing && !dialog.querySelector(":focus-visible"), 3200);
  }
  onMount(() => { dialog.showModal(); stir(); return () => clearTimeout(timer); });
</script>

<dialog class="stage" class:idle bind:this={dialog} aria-label="Visualizer" onclose={close} onpointermove={stir} onkeydown={stir}>
  {#if !$still}<Visualizer mode="stage" {playing} />{/if}
  {#if !$still}<div class="swap controls"><SlidingTabs tabs={visuals} bind:value={$visual} label="Visualizer" /><InkButton /></div>{/if}
  <button class="exit controls" title="Close (Esc)" aria-label="Close visualizer" onclick={() => dialog.close()}><Icon name="down" /></button>
  <div class="center">
    <div class="record"><LevelRing /><Disc id={track?.id} {playing} size="70%" picture /></div>
    {#key track?.id}
      <div class="song" in:fly={{ y: 22, duration: $still ? 0 : 420 }}>
        <h1>{track?.title ?? "Nothing playing"}</h1>
        {#if track}<GroupLink name={track.artist} close={() => dialog.close()} />{:else}<p>Pick something and come back.</p>{/if}
      </div>
    {/key}
    <div class="controls bottom"><Timeline /><Transport large /></div>
  </div>
</dialog>

<style>
  .stage { position: fixed; inset: 0; margin: 0; padding: 0; border: 0; border-radius: 0; width: 100vw; height: 100vh; max-width: none; max-height: none; overflow: hidden;
    background: radial-gradient(circle at 50% 42%, var(--surface), var(--bg) 62%); }
  .center { position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: clamp(6px, 2vh, 20px); padding: 24px; }
  /* Settles the picture behind the title and controls, whatever is playing. */
  .center { isolation: isolate; }
  .center::before { content: ""; position: absolute; z-index: -1; top: 52%; bottom: -8%; left: 50%; width: max(108%, 900px); translate: -50%; background: radial-gradient(closest-side, color-mix(in srgb, var(--bg) 93%, transparent) 66%, transparent); transition: opacity 1s; }
  .idle .center::before { opacity: .6; }
  .record { position: relative; display: grid; place-items: center; width: min(58vh, 74vw); aspect-ratio: 1; flex: none; }
  .song { max-width: min(860px, 88vw); text-align: center; display: flex; flex-direction: column; align-items: center; gap: 6px; font-size: 17px; color: var(--text); text-shadow: 0 1px 14px var(--bg), 0 0 3px #0008; }
  h1 { color: var(--text); font-size: clamp(26px, 5vh, 52px); max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 820; padding-block: 2px; }
  p { margin: 0; color: inherit; }
  .bottom { display: flex; flex-direction: column; align-items: center; gap: 10px; width: min(560px, 88vw); }
  .bottom > :global(:first-child) { width: 100%; }
  .controls { transition: opacity .6s; }
  .idle .controls { opacity: 0; }
  .idle { cursor: none; }
  .swap { display: flex; align-items: center; gap: 10px; position: absolute; z-index: 2; top: 18px; left: 18px; right: 76px; }
  .exit { position: absolute; z-index: 2; top: 18px; right: 18px; padding: 12px; border-radius: 50%; color: var(--text); background: color-mix(in srgb, var(--bg) 60%, transparent); }
</style>
