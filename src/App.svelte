<script lang="ts">
  import StartupVolume from "./lib/components/StartupVolume.svelte";
  import Preferences from "./lib/components/Preferences.svelte";
  import { commands } from "./lib/bindings";
  import { player, send } from "./lib/stores/player";
  let editing = $state(false);
  const accents = { Default: "", Mint: "#97e4c4", Amber: "#fbc779", Lilac: "#c8afff" };
  let theme = $state(localStorage.getItem("theme") || "Default");
  $effect(() => {
    document.body.style.setProperty("--accent", accents[theme as keyof typeof accents] || "");
    localStorage.setItem("theme", theme);
  });
  function shortcut(e: KeyboardEvent) {
    if (e.defaultPrevented || e.altKey || e.metaKey || document.querySelector("dialog[open]") ||
      (e.target instanceof HTMLElement && e.target.closest("input,textarea,select,[contenteditable=true]"))) return;
    if (e.ctrlKey && e.key === ",") settings.showModal();
    else if (!$player?.queue_len) return;
    else if (e.ctrlKey && e.key === "ArrowRight") void send(commands.next());
    else if (e.ctrlKey && e.key === "ArrowLeft") void send(commands.prev());
    else if (!e.ctrlKey && e.key === " " && !(e.target instanceof HTMLButtonElement)) {
      if (!e.repeat) void send($player.status === "Playing" ? commands.pause() : commands.resume());
    } else return;
    e.preventDefault();
  }
  import Library from "./lib/components/Library.svelte";
  import { setGroupNavigation } from "./lib/components/GroupLink.svelte";
  import NowPlaying from "./lib/components/NowPlaying.svelte";
  import Equalizer from "./lib/components/Equalizer.svelte";
  import Icon from "./lib/components/Icon.svelte";
  let settings: HTMLDialogElement;
  let library: Library;
  setGroupNavigation(group => library.openGroup(group));
</script>

<svelte:window onkeydown={shortcut} />
<header>
  <svg width="32" height="32" viewBox="0 0 32 32" aria-hidden="true">
    <rect width="32" height="32" rx="8" fill="var(--accent)" />
    <path d="M6 12v8m5-11v14m5-17v20m5-16v12m5-9v6" stroke="#13231e" stroke-width="3" stroke-linecap="round" />
  </svg>
  Tunebox
  <Equalizer />
  <button onclick={() => settings.showModal()}><Icon name="settings" />Settings</button>
</header>
<Library bind:this={library} />
<NowPlaying />
<dialog bind:this={settings} aria-label="Settings" ontoggle={() => editing = settings.open}>
  <button class="close" aria-label="Close settings" onclick={() => settings.close()}><Icon name="close" /></button>
  {#if editing}
    <StartupVolume />
    <Preferences bind:theme themes={Object.keys(accents)} add={() => { settings.close(); library.addFolder(); }} />
  {/if}
</dialog>

<style>
  :global(body) {
    margin: 0;
    color-scheme: dark;
    --accent: #77abfa;
    color: #f5f6f3;
    background: #111413;
    font: 16px "Segoe UI", sans-serif;
  }
  :global(#app) {
    display: grid;
    grid-template-rows: auto minmax(0,1fr) auto;
    height: 100vh;
  }
  header {
    display: flex;
    align-items: center;
    gap: 11px;
    padding: 16px 24px;
    border-bottom: 1px solid #292c2b;
    font-size: 21px;
    font-weight: 650;
    letter-spacing: -0.8px;
  }
  :global(button) {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    border: 0;
    border-radius: 8px;
    padding: 9px 12px;
    font: 500 14px "Segoe UI", sans-serif;
    background: transparent;
    color: #bac2bd;
    cursor: pointer;
  }
  :global(button:hover:enabled) { background: #252b28; color: white; }
  :global(button:disabled) { cursor: default; opacity: .55; }
  :global(button.primary) {
    background: var(--accent);
    color: #13231e;
    font-weight: 650;
    padding: 11px 18px;
    border-radius: 24px;
  }
  :global(button.primary:hover:enabled) { background: #dcffaf; color: #13231e; }
  :global(:focus-visible) { outline: 2px solid var(--accent); outline-offset: -2px; }
  :global(dialog) {
    width: min(520px, 75vw);
    max-height: 75vh;
    overflow-wrap: anywhere;
    padding: 32px;
    border: 1px solid #383f3a;
    border-radius: 18px;
    background: #181c1a;
    color: inherit;
  }
  :global(dialog::backdrop) { background: #050806b8; }
  :global(dialog .close) { display: flex; margin: -16px -16px 12px auto; }
  :global(h1), :global(h2) { margin: 0; letter-spacing: -.7px; }
  :global(p) { color: #a6b0ac; line-height: 1.55; }
  :global(*) {
    scrollbar-width: thin;
    scrollbar-color: #414944 transparent;
  }
</style>
