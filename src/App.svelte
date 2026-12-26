<script lang="ts">
  import { fly } from "svelte/transition";
  import { commands } from "./lib/bindings";
  import { dialog } from "./lib/desk";
  import { become, frame, nextShape, room } from "./lib/frame";
  import { artwork, artworks, position, positions } from "./lib/layout";
  import { lookup } from "./lib/lyrics";
  import { still } from "./lib/motion";
  import { player, send } from "./lib/stores/player";
  import { ambient, ink, nextSource, nextVisual, source, sources } from "./lib/visuals";
  import Closing from "./lib/components/Closing.svelte";
  import CompactPlayer from "./lib/components/CompactPlayer.svelte";
  import ContextMenu from "./lib/components/ContextMenu.svelte";
  import Deck from "./lib/components/Deck.svelte";
  import Dialogs from "./lib/components/Dialogs.svelte";
  import { artistLookup } from "./lib/online";
  import { setGroupNavigation } from "./lib/components/GroupLink.svelte";
  import Icon from "./lib/components/Icon.svelte";
  import Library from "./lib/components/Library.svelte";
  import LyricsPanel from "./lib/components/LyricsPanel.svelte";
  import MiniPlayer from "./lib/components/MiniPlayer.svelte";
  import Notice from "./lib/components/Notice.svelte";
  import Preferences from "./lib/components/Preferences.svelte";
  import SlidingTabs from "./lib/components/SlidingTabs.svelte";
  import VisualPicker from "./lib/components/VisualPicker.svelte";
  import ThemePicker from "./lib/components/ThemePicker.svelte";
  import QueuePanel from "./lib/components/QueuePanel.svelte";
  import Stage from "./lib/components/Stage.svelte";
  import StartupVolume from "./lib/components/StartupVolume.svelte";
  import UpdateCard from "./lib/components/UpdateCard.svelte";
  import Updating from "./lib/components/Updating.svelte";

  let editing = $state(false);
  let panel = $state<"queue" | "lyrics">();
  let stageOpen = $state(false);
  let settings: HTMLDialogElement;
  let library: Library;
  let whole = $derived($frame.shape === "Full");
  /** Back to the library from wherever the listener is. */
  async function leave() {
    stageOpen = false;
    await become("Full");
  }
  setGroupNavigation(async group => { if (!whole) await leave(); library.openGroup(group); });

  function shortcut(e: KeyboardEvent) {
    // The visualizer is a dialog too, but playback keys should work over it.
    if (e.defaultPrevented || e.altKey || e.metaKey || document.querySelector("dialog[open]:not(.stage), :popover-open") ||
      (e.target instanceof HTMLElement && e.target.closest("input,textarea,select,[contenteditable=true]"))) return;
    if (e.ctrlKey && e.key === "," && !stageOpen && whole) settings.showModal();
    else if (!e.ctrlKey && e.key.toLowerCase() === "m") { if (!e.repeat) { stageOpen = false; void nextShape(); } }
    else if (e.key === "Escape" && !whole) void become("Full");
    else if (!e.ctrlKey && e.key.toLowerCase() === "v" && (stageOpen || $ambient)) nextVisual();
    else if (!e.ctrlKey && e.key.toLowerCase() === "c" && (stageOpen || $ambient)) nextSource();
    else if (!e.ctrlKey && e.key.toLowerCase() === "l" && !stageOpen && whole) panel = panel === "lyrics" ? undefined : "lyrics";
    else if (!$player?.queue_len) return;
    else if (e.ctrlKey && e.key === "ArrowRight") void send(commands.next());
    else if (e.ctrlKey && e.key === "ArrowLeft") void send(commands.prev());
    else if (!e.ctrlKey && e.key === " " && !(e.target instanceof HTMLButtonElement)) {
      if (!e.repeat) void send($player.status === "Playing" ? commands.pause() : commands.resume());
    } else return;
    e.preventDefault();
  }
</script>

<!-- The browser's own menu offers to reload and print the page. Keep it for text. -->
<svelte:window onkeydown={shortcut} oncontextmenu={e => { if (!(e.target as Element).closest("input,textarea,pre,.text")) e.preventDefault(); }} />
<!-- Behind a small player it keeps its size and stays as it was, but isn't drawn. -->
<div class="whole" class:away={!whole} inert={!whole} style:width={whole ? undefined : `${$room[0]}px`} style:height={whole ? undefined : `${$room[1]}px`}>
  <Library bind:this={library} settings={() => settings.showModal()} {leave} />
  <Deck bind:panel bind:stageOpen />
  {#if panel}
    {#key panel}
      <div class="side" transition:fly={{ x: 60, duration: $still ? 0 : 320 }}>
        {#if panel === "queue"}<QueuePanel close={() => panel = undefined} />{:else}<LyricsPanel close={() => panel = undefined} />{/if}
      </div>
    {/key}
  {/if}
  <!-- Nothing outside the visualizer can be used while it is open, so it brings its own. -->
  {#if !stageOpen && whole}<UpdateCard /><Notice />{/if}
</div>
{#if $frame.shape === "Compact"}<CompactPlayer />{:else if $frame.shape === "Mini"}<MiniPlayer />{/if}
{#if !stageOpen && !whole}<Notice />{/if}
{#if !stageOpen}<ContextMenu />{/if}
<Dialogs />
{#if stageOpen}<Stage close={() => stageOpen = false} />{/if}
<dialog class="settings" bind:this={settings} aria-label="Settings" ontoggle={() => editing = settings.open}>
  <header><h1>Settings</h1><button aria-label="Close settings" onclick={() => settings.close()}><Icon name="close" /></button></header>
  {#if editing}
    <ThemePicker />
    <section>
      <h2>Player</h2>
      <h3>Position</h3>
      <SlidingTabs tabs={positions} bind:value={$position} label="Player position" />
      <h3>Album cover</h3>
      <SlidingTabs tabs={artworks} bind:value={$artwork} label="Album cover in the player" />
      <p>The full window has a switch of its own: press D there.</p>
    </section>
    <Closing />
    <section>
      <h2>Visualizer</h2>
      <VisualPicker />
      <div class="colors"><h3>Colors</h3><span aria-hidden="true">{#each $ink.css as color}<i style:background={color}></i>{/each}</span></div>
      <SlidingTabs tabs={sources} bind:value={$source} label="Visualizer colors" />
      <p>{$source === "theme" ? "From the theme above." : $source === "original" ? "The Windows Media Player ones look the way they did back then. The others follow the theme." : $source === "cover" ? "Picked from the cover of whatever is playing." : "Three new colors with every song."}</p>
      <label><input type="checkbox" bind:checked={$ambient} /> Play it behind the player, too</label>
      <p>Click the record for the full window. While you listen, V switches the visualizer, C its colors, and F hides everything else.</p>
    </section>
    <section>
      <h2>Lyrics</h2>
      <label><input type="checkbox" checked={$lookup === "on"} onchange={e => lookup.set(e.currentTarget.checked ? "on" : "off")} /> Look online for songs that have none</label>
      <p>Only while the lyrics panel is open. Sends the title, artist, album and length of the song to lrclib.net. L opens the panel.</p>
    </section>
    <section>
      <h2>Artists</h2>
      <label><input type="checkbox" checked={$artistLookup === "on"} onchange={e => artistLookup.set(e.currentTarget.checked ? "on" : "off")} /> Look online for pictures, popular songs and similar artists</label>
      <p>When you open an artist or start a mix. Sends only the artist’s name to Deezer, and to MusicBrainz if Deezer doesn’t know it. You can also choose your own picture on their page.</p>
    </section>
    <section>
      <h2>Playlists</h2>
      <div><button onclick={() => { settings.close(); dialog.set({ at: "musicbee" }); }}><Icon name="import" />Import from MusicBee…</button></div>
    </section>
    <StartupVolume />
    <Updating show={() => settings.close()} />
    <Preferences add={() => { settings.close(); library.addFolder(); }} />
  {/if}
</dialog>

<style>
  :global(#app) { --gutter: clamp(14px, 3vw, 34px); display: grid; height: 100vh; grid-template: "main" minmax(0, 1fr) / minmax(0, 1fr); }
  .whole { grid-area: main; display: grid; min-width: 0; min-height: 0; grid-template: "side deck" auto "side main" minmax(0, 1fr) / clamp(158px, 23vw, 252px) minmax(0, 1fr); }
  :global([data-player=bottom]) .whole { grid-template-areas: "side main" "deck deck"; grid-template-rows: minmax(0, 1fr) auto; }
  .away { position: fixed; top: 0; left: 0; content-visibility: hidden; }
  /* The window jumps to its new size while nothing can be seen. */
  :global(#app) { transition: opacity .22s; }
  :global(.turning #app) { opacity: 0; transition-duration: .12s; }
  .settings { width: min(660px, 92vw); }
  .settings header { position: sticky; z-index: 3; top: -28px; display: flex; align-items: center; justify-content: space-between; margin: -28px -28px 0; padding: 22px 20px 14px 28px; background: linear-gradient(var(--surface) 78%, transparent); }
  .settings header button { padding: 10px; border-radius: 50%; }
  .settings section { display: grid; gap: 14px; margin-top: 26px; padding-top: 22px; border-top: 1px solid var(--line); font-size: 14px; }
  .settings section p { margin: 0; }
  .colors { display: flex; align-items: center; gap: 12px; margin-top: 6px; }
  .colors span { display: flex; gap: 5px; }
  .colors i { width: 16px; height: 16px; border-radius: 50%; }
  .settings section button { color: var(--link); margin-left: -12px; }
  .side { grid-area: main; justify-self: end; z-index: 5; display: flex; width: min(390px, 100%); min-height: 0; box-sizing: border-box; padding: 12px; pointer-events: none; }
  .side > :global(*) { pointer-events: auto; }
</style>
