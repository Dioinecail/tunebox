<script lang="ts">
  import { fly } from "svelte/transition";
  import { commands } from "./lib/bindings";
  import { still } from "./lib/motion";
  import { player, send } from "./lib/stores/player";
  import { ambient, ink, nextSource, nextVisual, source, sources, visual, visuals } from "./lib/visuals";
  import Deck from "./lib/components/Deck.svelte";
  import { setGroupNavigation } from "./lib/components/GroupLink.svelte";
  import Icon from "./lib/components/Icon.svelte";
  import Library from "./lib/components/Library.svelte";
  import Preferences from "./lib/components/Preferences.svelte";
  import SlidingTabs from "./lib/components/SlidingTabs.svelte";
  import ThemePicker from "./lib/components/ThemePicker.svelte";
  import QueuePanel from "./lib/components/QueuePanel.svelte";
  import Stage from "./lib/components/Stage.svelte";
  import StartupVolume from "./lib/components/StartupVolume.svelte";

  let editing = $state(false);
  let queueOpen = $state(false);
  let stageOpen = $state(false);
  let settings: HTMLDialogElement;
  let library: Library;
  setGroupNavigation(group => library.openGroup(group));

  function shortcut(e: KeyboardEvent) {
    // The visualizer is a dialog too, but playback keys should work over it.
    if (e.defaultPrevented || e.altKey || e.metaKey || document.querySelector("dialog[open]:not(.stage)") ||
      (e.target instanceof HTMLElement && e.target.closest("input,textarea,select,[contenteditable=true]"))) return;
    if (e.ctrlKey && e.key === "," && !stageOpen) settings.showModal();
    else if (!e.ctrlKey && e.key.toLowerCase() === "v" && (stageOpen || $ambient)) nextVisual();
    else if (!e.ctrlKey && e.key.toLowerCase() === "c" && (stageOpen || $ambient)) nextSource();
    else if (!$player?.queue_len) return;
    else if (e.ctrlKey && e.key === "ArrowRight") void send(commands.next());
    else if (e.ctrlKey && e.key === "ArrowLeft") void send(commands.prev());
    else if (!e.ctrlKey && e.key === " " && !(e.target instanceof HTMLButtonElement)) {
      if (!e.repeat) void send($player.status === "Playing" ? commands.pause() : commands.resume());
    } else return;
    e.preventDefault();
  }
</script>

<svelte:window onkeydown={shortcut} />
<Library bind:this={library} settings={() => settings.showModal()} />
<Deck bind:queueOpen bind:stageOpen settings={() => settings.showModal()} />
{#if queueOpen}
  <div class="queue" transition:fly={{ x: 60, duration: $still ? 0 : 320 }}><QueuePanel close={() => queueOpen = false} /></div>
{/if}
{#if stageOpen}<Stage close={() => stageOpen = false} />{/if}
<dialog class="settings" bind:this={settings} aria-label="Settings" ontoggle={() => editing = settings.open}>
  <header><h1>Settings</h1><button aria-label="Close settings" onclick={() => settings.close()}><Icon name="close" /></button></header>
  {#if editing}
    <ThemePicker />
    <section>
      <h2>Visualizer</h2>
      <SlidingTabs tabs={visuals} bind:value={$visual} label="Visualizer" />
      <div class="colors"><h3>Colors</h3><span aria-hidden="true">{#each $ink.css as color}<i style:background={color}></i>{/each}</span></div>
      <SlidingTabs tabs={sources} bind:value={$source} label="Visualizer colors" />
      <p>{$source === "theme" ? "From the theme above." : $source === "cover" ? "Picked from the cover of whatever is playing." : "Three new colors with every song."}</p>
      <label><input type="checkbox" bind:checked={$ambient} /> Play it behind the player, too</label>
      <p>Click the record for the full window. While you listen, V switches the visualizer and C its colors.</p>
    </section>
    <StartupVolume />
    <Preferences add={() => { settings.close(); library.addFolder(); }} />
  {/if}
</dialog>

<style>
  :global(#app) {
    --gutter: clamp(14px, 3vw, 34px);
    display: grid; height: 100vh;
    grid-template: "side deck" auto "side main" minmax(0, 1fr) / clamp(158px, 23vw, 252px) minmax(0, 1fr);
  }
  .settings { width: min(660px, 92vw); }
  .settings header { position: sticky; z-index: 3; top: -28px; display: flex; align-items: center; justify-content: space-between; margin: -28px -28px 0; padding: 22px 20px 14px 28px; background: linear-gradient(var(--surface) 78%, transparent); }
  .settings header button { padding: 10px; border-radius: 50%; }
  .settings section { display: grid; gap: 14px; margin-top: 26px; padding-top: 22px; border-top: 1px solid var(--line); font-size: 14px; }
  .settings section p { margin: 0; }
  .colors { display: flex; align-items: center; gap: 12px; margin-top: 6px; }
  .colors span { display: flex; gap: 5px; }
  .colors i { width: 16px; height: 16px; border-radius: 50%; }
  .queue { grid-area: main; justify-self: end; z-index: 5; display: flex; width: min(390px, 100%); min-height: 0; box-sizing: border-box; padding: 12px; pointer-events: none; }
  .queue > :global(*) { pointer-events: auto; }
</style>
