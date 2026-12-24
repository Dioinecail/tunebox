<script lang="ts">
  import StartupVolume from "./lib/components/StartupVolume.svelte";
  import Preferences from "./lib/components/Preferences.svelte";
  import { commands } from "./lib/bindings";
  import { player, send } from "./lib/stores/player";
  let editing = $state(false);
  import { applyTheme, loadTheme } from "./lib/theme";
  let theme = $state(loadTheme());
  $effect(() => applyTheme(theme));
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
    <rect width="32" height="32" rx="8" fill="var(--accent-fill)" />
    <path d="M6 12v8m5-11v14m5-17v20m5-16v12m5-9v6" stroke="var(--on-accent)" stroke-width="3" stroke-linecap="round" />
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
    <Preferences bind:theme add={() => { settings.close(); library.addFolder(); }} />
  {/if}
</dialog>

<style>
  :global(body) {
    margin: 0;
    --sidebar: color-mix(in srgb, var(--shade) 2%, var(--main));
    --panel: color-mix(in srgb, var(--shade) 4%, var(--main));
    --field: color-mix(in srgb, var(--shade) 6%, var(--main));
    --hover: color-mix(in srgb, var(--shade) 9%, var(--main));
    --line: color-mix(in srgb, var(--text) 12%, var(--main));
    --border: color-mix(in srgb, var(--text) 19%, var(--main));
    --track: color-mix(in srgb, var(--text) 28%, var(--main));
    --secondary: color-mix(in srgb, var(--text) 40%, var(--muted));
    --selected: color-mix(in srgb, var(--accent) 13%, var(--main));
    color: var(--text);
    background: var(--main);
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
    border-bottom: 1px solid var(--line);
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
    color: var(--secondary);
    cursor: pointer;
  }
  :global(input), :global(select) { color: var(--text); accent-color: var(--accent); }
  :global(input::placeholder) { color: var(--muted); }
  :global(button:hover:enabled) { background: var(--hover); color: var(--text); }
  :global(button:disabled) { cursor: default; opacity: .55; }
  :global(button.primary) {
    background: var(--accent-fill);
    color: var(--on-accent);
    font-weight: 650;
    padding: 11px 18px;
    border-radius: 24px;
  }
  :global(button.primary:hover:enabled) { background: var(--accent-hover); color: var(--on-accent); }
  :global(:focus-visible) { outline: 2px solid var(--accent); outline-offset: -2px; }
  :global(dialog) {
    width: min(520px, 75vw);
    max-height: 75vh;
    overflow-wrap: anywhere;
    padding: 32px;
    border: 1px solid var(--border);
    border-radius: 18px;
    background: var(--panel);
    color: inherit;
  }
  :global(dialog::backdrop) { background: #050806b8; }
  :global(dialog .close) { display: flex; margin: -16px -16px 12px auto; }
  :global(h1), :global(h2) { margin: 0; letter-spacing: -.7px; }
  :global(p) { color: var(--muted); line-height: 1.55; }
  :global(*) {
    scrollbar-width: thin;
    scrollbar-color: var(--track) transparent;
  }
</style>
