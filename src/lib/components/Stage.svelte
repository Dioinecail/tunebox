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
  import Visualizer from "./Visualizer.svelte";
  import VisualPicker from "./VisualPicker.svelte";
  import InkButton from "./InkButton.svelte";
  import { bare, visual, visuals } from "../visuals";

  let { close }: { close: () => void } = $props();
  let dialog: HTMLDialogElement;
  let idle = $state(false);
  let picking = $state(false);
  let name = $derived(visuals.find(([id]) => id === $visual)![1]);
  let opener = $state<HTMLButtonElement>();
  let timer = 0;
  let track = $derived($player?.track);
  let playing = $derived($player?.status === "Playing");
  function stir() {
    idle = false;
    clearTimeout(timer);
    timer = window.setTimeout(() => idle = playing && !picking && !dialog.querySelector(":focus-visible"), 3200);
  }
  function key(event: KeyboardEvent) {
    stir();
    if (event.key === "Escape" && picking) { event.preventDefault(); picking = false; opener?.focus(); }
    else if (event.key.toLowerCase() === "f" && !event.ctrlKey && !event.altKey && !event.metaKey && !$still) bare.update(on => !on);
  }
  function press(event: PointerEvent) {
    if (picking && !(event.target as Element).closest(".swap")) picking = false;
  }
  onMount(() => { dialog.showModal(); stir(); return () => clearTimeout(timer); });
</script>

<dialog class="stage" class:idle class:bare={$bare && !$still} bind:this={dialog} aria-label="Visualizer" onclose={close} onpointermove={stir} onkeydown={key} onpointerdown={press}>
  {#if !$still}<Visualizer mode="stage" {playing} />{/if}
  {#if !$still}<div class="swap controls">
    <button class="pick" bind:this={opener} title="Choose a visualizer (V for the next)" aria-expanded={picking} onclick={() => { picking = !picking; stir(); }}>{name}<span class:open={picking}><Icon name="down" /></span></button>
    <InkButton />
    <button class="pick" title="Show only the visualizer (F)" aria-pressed={$bare} onclick={() => bare.update(on => !on)}>Visualizer only</button>
    {#if picking}<div class="panel" transition:fly={{ y: -8, duration: 160 }}><VisualPicker /></div>{/if}
  </div>{/if}
  <button class="exit controls" title="Close (Esc)" aria-label="Close visualizer" onclick={() => dialog.close()}><Icon name="down" /></button>
  <div class="center">
    {#if !$bare || $still}<div class="record"><LevelRing /><Disc id={track?.id} {playing} size="70%" picture /></div>{/if}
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
  .pick { padding: 12px 16px; border-radius: 99px; border: 1px solid var(--line); background: color-mix(in srgb, var(--bg) 62%, transparent); font-weight: 620; white-space: nowrap; }
  .pick[aria-pressed=true] { border-color: var(--accent); }
  .pick span { display: grid; width: 16px; transition: rotate .2s; }
  .pick span :global(svg) { width: 100%; height: auto; }
  .pick span.open { rotate: 180deg; }
  .panel { position: absolute; top: calc(100% + 10px); left: 0; width: min(720px, calc(100vw - 36px)); max-height: calc(100vh - 100px); overflow: auto; box-sizing: border-box; padding: 18px; border-radius: 18px; border: 1px solid var(--line); background: var(--surface); box-shadow: 0 24px 70px #000a; }
  /* Only the picture: the song sits small in a corner and the controls come when needed. */
  .bare .center { justify-content: flex-end; align-items: flex-start; }
  .bare .center::before { top: auto; bottom: 0; left: 0; translate: none; width: 100%; height: 190px; background: linear-gradient(transparent, color-mix(in srgb, var(--bg) 88%, transparent)); }
  .bare.idle .center::before { opacity: 0; }
  .bare .song { align-items: flex-start; text-align: left; font-size: 15px; transition: opacity .6s; }
  .bare.idle .song { opacity: 0; }
  .bare h1 { font-size: 26px; }
  .bare .bottom { width: 100%; }
  .exit { position: absolute; z-index: 2; top: 18px; right: 18px; padding: 12px; border-radius: 50%; color: var(--text); background: color-mix(in srgb, var(--bg) 60%, transparent); }
</style>
