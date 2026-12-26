<script lang="ts">
  import { fly } from "svelte/transition";
  import { commands } from "./lib/bindings";
  import { become, frame, nextShape, room } from "./lib/frame";
  import { still } from "./lib/motion";
  import { player, send } from "./lib/stores/player";
  import { ambient, nextSource, nextVisual } from "./lib/visuals";
  import CompactPlayer from "./lib/components/CompactPlayer.svelte";
  import ContextMenu from "./lib/components/ContextMenu.svelte";
  import Deck from "./lib/components/Deck.svelte";
  import Dialogs from "./lib/components/Dialogs.svelte";
  import { setGroupNavigation } from "./lib/components/GroupLink.svelte";
  import Library from "./lib/components/Library.svelte";
  import LyricsPanel from "./lib/components/LyricsPanel.svelte";
  import MiniPlayer from "./lib/components/MiniPlayer.svelte";
  import Notice from "./lib/components/Notice.svelte";
  import QueuePanel from "./lib/components/QueuePanel.svelte";
  import Settings from "./lib/components/Settings.svelte";
  import Stage from "./lib/components/Stage.svelte";
  import UpdateCard from "./lib/components/UpdateCard.svelte";

  let panel = $state<"queue" | "lyrics">();
  let stageOpen = $state(false);
  let settings: Settings;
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
    if (e.ctrlKey && e.key === "," && !stageOpen && whole) settings.show();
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
  <Library bind:this={library} settings={() => settings.show()} {leave} />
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
<Settings bind:this={settings} add={() => library.addFolder()} />

<style>
  :global(#app) { --gutter: clamp(14px, 3vw, 34px); display: grid; height: 100vh; grid-template: "main" minmax(0, 1fr) / minmax(0, 1fr); }
  .whole { grid-area: main; display: grid; min-width: 0; min-height: 0; grid-template: "side deck" auto "side main" minmax(0, 1fr) / clamp(158px, 23vw, 252px) minmax(0, 1fr); }
  :global([data-player=bottom]) .whole { grid-template-areas: "side main" "side deck"; grid-template-rows: minmax(0, 1fr) auto; }
  .away { position: fixed; top: 0; left: 0; content-visibility: hidden; }
  /* The window jumps to its new size while nothing can be seen. */
  :global(#app) { transition: opacity .22s; }
  :global(.turning #app) { opacity: 0; transition-duration: .12s; }
  .side { grid-area: main; justify-self: end; z-index: 5; display: flex; width: min(390px, 100%); min-height: 0; box-sizing: border-box; padding: 12px; pointer-events: none; }
  .side > :global(*) { pointer-events: auto; }
</style>
