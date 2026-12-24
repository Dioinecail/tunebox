<script lang="ts">
  import { onMount } from "svelte";
  import { fade, fly } from "svelte/transition";
  import { commands } from "../bindings";
  import { player, send } from "../stores/player";
  import { still } from "../motion";
  import { menu, openMenu } from "../menu";
  import ContextMenu from "./ContextMenu.svelte";
  import Cover from "./Cover.svelte";
  import Disc from "./Disc.svelte";
  import Icon from "./Icon.svelte";
  import GroupLink from "./GroupLink.svelte";
  import LevelRing from "./LevelRing.svelte";
  import LyricsPanel from "./LyricsPanel.svelte";
  import Notice from "./Notice.svelte";
  import Timeline from "./Timeline.svelte";
  import TracksPanel from "./TracksPanel.svelte";
  import Transport from "./Transport.svelte";
  import Visualizer from "./Visualizer.svelte";
  import VisualPicker from "./VisualPicker.svelte";
  import Volume from "./Volume.svelte";
  import InkButton from "./InkButton.svelte";
  import { bare, beside, shape, visual, visuals } from "../visuals";

  let { close }: { close: () => void } = $props();
  let dialog: HTMLDialogElement;
  let idle = $state(false);
  let picking = $state(false);
  let name = $derived(visuals.find(([id]) => id === $visual)![1]);
  let opener = $state<HTMLButtonElement>();
  let timer = 0;
  let track = $derived($player?.track);
  let playing = $derived($player?.status === "Playing");
  // Windows without animation have no visualizer to show by itself.
  let alone = $derived($bare && !$still);
  let side = $derived(alone ? "nothing" : $beside);
  let reading = $derived(side !== "nothing");
  function stir() {
    idle = false;
    clearTimeout(timer);
    timer = window.setTimeout(() => idle = playing && !picking && !$menu && !dialog.querySelector(":focus-visible"), 3200);
  }
  const reshape = () => shape.set($shape === "disc" ? "square" : "disc");
  function open(next: "lyrics" | "tracks") {
    const show = side !== next;
    if (show) bare.set(false);
    beside.set(show ? next : "nothing");
  }
  function actions(event: MouseEvent) {
    if (track) openMenu(event, { kind: "songs", ids: [track.id], title: track.title, subtitle: track.artist, playing: true });
  }
  // Hide the controls again some time after the menu has closed.
  $effect(() => { if (!$menu) stir(); });
  function louder(by: number) {
    if ($player) void send(commands.setVolume(Math.min(100, Math.max(0, $player.volume + by))));
  }
  function key(event: KeyboardEvent) {
    // Another dialog, such as the lyrics search, can be open on top.
    if (event.target instanceof Element && event.target.closest("dialog") !== dialog || $menu) return;
    stir();
    if (event.key === "Escape" && picking) { event.preventDefault(); picking = false; opener?.focus(); return; }
    if (event.ctrlKey || event.altKey || event.metaKey || event.target instanceof HTMLInputElement) return;
    const press = event.key.toLowerCase();
    if (press === "f" && !$still) bare.update(on => !on);
    else if (press === "d") reshape();
    else if (press === "l") open("lyrics");
    else if (press === "t") open("tracks");
    else if (press === "arrowup" || press === "arrowdown") {
      if (picking || (event.target as Element).closest(".lines")) return;
      louder(press === "arrowup" ? 5 : -5);
      event.preventDefault();
    }
  }
  function press(event: PointerEvent) {
    if (picking && !(event.target as Element).closest(".swap")) picking = false;
  }
  onMount(() => { dialog.showModal(); stir(); return () => clearTimeout(timer); });
</script>

<dialog class="stage" class:idle class:bare={alone} class:reading bind:this={dialog} aria-label="Visualizer" onclose={close} onpointermove={stir} onkeydown={key} onpointerdown={press}>
  {#if !$still}<div class="picture"><Visualizer mode="stage" {playing} /></div>{/if}
  <div class="tools controls">
    <button class="exit" title="Back (Esc)" aria-label="Back to Soulgem" onclick={() => dialog.close()}><Icon name="back" /></button>
    {#if !$still}<div class="swap">
      <button class="pick" bind:this={opener} title="Choose a visualizer (V for the next)" aria-expanded={picking} onclick={() => { picking = !picking; stir(); }}>{name}<span class="turn" class:open={picking}><Icon name="down" /></span></button>
      <InkButton />
      <button class="pick" title="Show only the visualizer (F)" aria-label="Visualizer only" aria-pressed={$bare} onclick={() => bare.update(on => !on)}><Icon name="wave" /><span class="word">Visualizer only</span></button>
      {#if picking}<div class="panel" transition:fly={{ y: -8, duration: 160 }}><VisualPicker /></div>{/if}
    </div>{/if}
    <span class="gap"></span>
    {#if !alone}<button class="pick" title="Show the cover as a {$shape === 'disc' ? 'square' : 'disc'} (D)" aria-label="Cover: {$shape === 'disc' ? 'disc' : 'square'}" onclick={reshape}>
      <Icon name={$shape === "disc" ? "Album" : "square"} /><span class="word">{$shape === "disc" ? "Disc" : "Square"}</span></button>{/if}
    <button class="pick" title="Lyrics (L)" aria-label="Lyrics" aria-pressed={side === "lyrics"} onclick={() => open("lyrics")}><Icon name="lyrics" /><span class="word">Lyrics</span></button>
    <button class="pick" title="Tracklist (T)" aria-label="Tracklist" aria-pressed={side === "tracks"} onclick={() => open("tracks")}><Icon name="list" /><span class="word">Tracklist</span></button>
  </div>
  <div class="center">
    {#if !alone}<div class="record" class:square={$shape === "square"} role="group" aria-label="Current song" oncontextmenu={actions}>
      {#if $shape === "square"}<div class="sleeve"><Cover id={track?.id} tile large full /></div>{:else}<Disc id={track?.id} {playing} size="70%" picture full />{/if}
      <LevelRing row={$shape === "square"} />
    </div>{/if}
    <div class="dock">
      {#key track?.id}
        <div class="song" role="group" aria-label="Title and artist" oncontextmenu={actions} in:fly={{ y: 22, duration: $still ? 0 : 420 }}>
          <h1 title={track?.title}>{track?.title ?? "Nothing playing"}</h1>
          {#if track}<GroupLink name={track.artist} close={() => dialog.close()} />{:else}<p>Pick something and come back.</p>{/if}
        </div>
      {/key}
      <div class="controls bottom"><Timeline /><div class="row"><Transport large /><Volume /></div></div>
    </div>
  </div>
  {#if reading}
    <div class="words" transition:fly={{ x: 90, duration: $still ? 0 : 460 }}>
      {#key side}<div class="sheet" in:fade={{ duration: $still ? 0 : 260 }}>{#if side === "tracks"}<TracksPanel />{:else}<LyricsPanel stage close={() => beside.set("nothing")} />{/if}</div>{/key}
    </div>
  {/if}
  <div class="notices"><Notice /></div>
  <ContextMenu />
</dialog>

<style>
  .stage { --reading: 0vw; position: fixed; inset: 0; margin: 0; padding: 0; border: 0; border-radius: 0; width: 100vw; height: 100vh; max-width: none; max-height: none; overflow: hidden;
    background: radial-gradient(circle at 50% 42%, var(--surface), var(--bg) 62%); }
  .reading { --reading: 46vw; }
  .picture { position: absolute; inset: 0; transition: opacity .6s; }
  .reading .picture { opacity: .62; }
  /* Everything slides over to make room for the lyrics or songs. */
  .center { position: absolute; inset: 0; isolation: isolate; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: clamp(10px, 3vh, 34px); padding: 24px; transform: translateX(calc(var(--reading) / -2)); transition: transform .56s var(--slide); }
  .record { position: relative; display: grid; place-items: center; width: min(56vh, 74vw, 100vw - var(--reading) - 48px); aspect-ratio: 1; flex: none; }
  /* The cover and, standing below it, the sound. */
  .square { place-items: start center; }
  .sleeve { width: 74%; aspect-ratio: 1; border-radius: 14px; box-shadow: 0 18px 50px -12px #000c; }
  .dock { position: relative; display: flex; flex-direction: column; align-items: center; gap: clamp(8px, 1.8vh, 18px); max-width: min(860px, 88vw, 100vw - var(--reading) - 64px); }
  /* A soft shade that hugs the title and controls, whatever plays behind them. */
  .dock::before { content: ""; position: absolute; z-index: -1; inset: -14px -34px -18px; border-radius: 44px; background: color-mix(in srgb, var(--bg) 82%, transparent); filter: blur(20px); transition: opacity 1s, inset .6s var(--out); }
  .idle .dock::before { inset: -14px -34px calc(100% - 96px); opacity: .85; }
  .song { max-width: 100%; text-align: center; display: flex; flex-direction: column; align-items: center; gap: 6px; font-size: 17px; color: var(--text); text-shadow: 0 1px 14px var(--bg); }
  h1 { color: var(--text); font-size: clamp(26px, 5vh, 52px); max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 820; padding-block: 2px; }
  .reading h1 { font-size: clamp(24px, min(5vh, 3vw), 46px); }
  p { margin: 0; color: inherit; }
  .bottom { display: flex; flex-direction: column; align-items: center; gap: 10px; width: min(600px, 88vw, 100vw - var(--reading) - 64px); }
  .bottom > :global(:first-child) { width: 100%; }
  /* The volume sits at the end without pushing the play button off center. */
  .row { display: grid; grid-template-columns: 1fr auto 1fr; align-items: center; width: 100%; }
  .row > :global(:first-child) { grid-column: 2; }
  .row > :global(:last-child) { justify-self: end; }
  .controls { transition: opacity .6s; }
  .idle .controls { opacity: 0; }
  .idle { cursor: none; }
  .tools { display: flex; align-items: center; gap: 10px; position: absolute; z-index: 3; top: 18px; inset-inline: 18px; }
  .swap { position: relative; display: flex; align-items: center; gap: 10px; min-width: 0; }
  .gap { flex: 1; }
  .exit { flex: none; width: 46px; height: 46px; padding: 0; border-radius: 50%; border: 1px solid var(--line); color: var(--text); background: color-mix(in srgb, var(--bg) 72%, transparent); }
  .exit :global(svg) { width: 22px; height: 22px; }
  .exit:hover:enabled { background: var(--text); color: var(--bg); }
  .pick { padding: 12px 16px; border-radius: 99px; border: 1px solid var(--line); background: color-mix(in srgb, var(--bg) 72%, transparent); color: var(--text); font-weight: 620; white-space: nowrap; }
  .pick[aria-pressed=true] { border-color: var(--accent); box-shadow: inset 0 0 0 1px var(--accent); }
  .turn { display: grid; width: 16px; transition: rotate .2s; }
  .turn :global(svg) { width: 100%; height: auto; }
  .turn.open { rotate: 180deg; }
  .panel { position: absolute; top: calc(100% + 10px); left: 0; width: min(720px, calc(100vw - 92px)); max-height: calc(100vh - 100px); overflow: auto; box-sizing: border-box; padding: 18px; border-radius: 18px; border: 1px solid var(--line); background: var(--surface); box-shadow: 0 24px 70px #000a; }
  .words { position: absolute; z-index: 1; top: 82px; bottom: 20px; right: 0; width: var(--reading); display: flex; box-sizing: border-box; padding: 0 4vw 0 1vw; }
  .sheet { flex: 1; min-width: 0; display: flex; }
  /* Below the buttons at the top, where messages cover neither them nor the player. */
  .notices { position: absolute; z-index: 4; inset: 54px var(--reading) auto 0; display: grid; pointer-events: none; }
  .notices > :global(*) { grid-area: auto; }
  /* Only the picture: the song sits small in a corner and the controls come when needed. */
  .bare .center { justify-content: flex-end; align-items: flex-start; }
  .bare .center::before { content: ""; position: absolute; z-index: -1; inset: auto 0 0; height: 190px; background: linear-gradient(transparent, color-mix(in srgb, var(--bg) 88%, transparent)); transition: opacity 1s; }
  .bare.idle .center::before { opacity: 0; }
  .bare .dock { align-items: flex-start; width: 100%; max-width: 100%; }
  .bare .dock::before { display: none; }
  .bare .song { align-items: flex-start; text-align: left; font-size: 15px; transition: opacity .6s; }
  .bare.idle .song { opacity: 0; }
  .bare h1 { font-size: 26px; }
  .bare .bottom { width: 100%; }
  @media(max-width: 1000px) { .word { display: none; } .pick:has(.word) { padding: 12px; } }
  @media(max-width: 640px) { .tools, .swap { gap: 6px; } }
  /* Too narrow for two sides: the panel takes the record's place. */
  @media(max-width: 860px) {
    .reading { --reading: 0vw; }
    .reading .record { display: none; }
    .reading .center { justify-content: flex-end; }
    .words { inset: 78px 0 250px; width: auto; padding: 0 20px; }
  }
  /* Short windows give the controls their room and shrink the record. */
  @media(max-height: 640px) { .record { width: min(48vh, 74vw, 100vw - var(--reading) - 48px); } }
  @media(max-width: 560px) {
    .row { display: flex; flex-direction: column; gap: 6px; }
    .row > :global(:last-child) { width: 160px; }
  }
  @media(max-width: 560px) and (max-height: 620px) { .record { width: 36vh; } }
</style>
