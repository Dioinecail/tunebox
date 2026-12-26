<script lang="ts">
  import type { ComponentProps } from "svelte";
  import { dialog } from "../desk";
  import { artwork, artworks, position, positions } from "../layout";
  import { lookup } from "../lyrics";
  import { artistLookup } from "../online";
  import { saved } from "../theme";
  import { updates } from "../updates";
  import { ambient, ink, source, sources } from "../visuals";
  import AudioOutput from "./AudioOutput.svelte";
  import Closing from "./Closing.svelte";
  import DiagnosticLog from "./DiagnosticLog.svelte";
  import Icon from "./Icon.svelte";
  import MusicFolders from "./MusicFolders.svelte";
  import Shortcuts from "./Shortcuts.svelte";
  import SlidingTabs from "./SlidingTabs.svelte";
  import StartupVolume from "./StartupVolume.svelte";
  import ThemePicker from "./ThemePicker.svelte";
  import Updating from "./Updating.svelte";
  import VisualPicker from "./VisualPicker.svelte";

  let { add }: { /** Choose another music folder. */ add: () => void } = $props();

  const tabs = [
    ["general", "General", "settings"], ["looks", "Appearance", "palette"], ["sound", "Sound", "volume"],
    ["library", "Library", "library"], ["keys", "Shortcuts", "keyboard"]
  ] as const satisfies readonly (readonly [string, string, ComponentProps<typeof Icon>["name"]])[];
  const ids = tabs.map(([id]) => id);
  type Tab = typeof ids[number];

  /** Settings open where the listener left them. */
  const tab = saved<Tab>("settings-tab", ids);
  let at = $derived(ids.indexOf($tab));
  let node: HTMLDialogElement;
  let buttons = $state<HTMLButtonElement[]>([]);
  // A tab is made when it is first needed and then stays, along with whatever was
  // typed or scrolled there, until the settings close.
  let made = $state<Tab[]>([]);
  export function show() { node.showModal(); buttons[at].focus(); }
  const shut = () => node.close();
  function toggled() {
    if (node.open) made = [$tab];
    // Wait until it has faded out.
    else setTimeout(() => { if (!node.open) made = []; }, 200);
  }
  function choose(id: Tab) {
    if (!made.includes(id)) made.push(id);
    tab.set(id);
  }
  function step(event: KeyboardEvent) {
    const last = ids.length - 1;
    const next = event.key === "ArrowDown" || event.key === "ArrowRight" ? (at + 1) % ids.length
      : event.key === "ArrowUp" || event.key === "ArrowLeft" ? (at + last) % ids.length
      : event.key === "Home" ? 0 : event.key === "End" ? last : undefined;
    if (next === undefined || event.ctrlKey || event.altKey || event.metaKey) return;
    event.preventDefault();
    choose(ids[next]);
    buttons[next].focus();
  }
</script>

<dialog bind:this={node} aria-label="Settings" ontoggle={toggled}>
  <div class="rail">
    <h1>Settings</h1>
    <div class="tabs" role="tablist" aria-label="Settings" tabindex="-1" style:--at={at} style:--count={tabs.length} onkeydown={step}>
      <span class="marker" aria-hidden="true"><i></i></span>
      {#each tabs as [id, name, icon], i (id)}
        <button bind:this={buttons[i]} role="tab" id="settings-{id}" aria-selected={$tab === id} aria-controls="settings-{id}-panel" tabindex={$tab === id ? 0 : -1} onclick={() => choose(id)}><Icon name={icon} /><span>{name}</span></button>
      {/each}
    </div>
  </div>
  <header><h2>{tabs[at][1]}</h2><button aria-label="Close settings" title="Close (Esc)" onclick={shut}><Icon name="close" /></button></header>
  <small class="version">{$updates ? `Soulgem ${$updates.version}` : ""}</small>
  <div class="panels">
    {#each made as id (id)}
      <div class="panel" class:on={$tab === id} role="tabpanel" id="settings-{id}-panel" aria-labelledby="settings-{id}" inert={$tab !== id}>
        {#if id === "general"}
          <Closing />
          <Updating show={shut} />
          <DiagnosticLog />
        {:else if id === "looks"}
          <section class="pair">
            <div>
              <h3>Player position</h3>
              <SlidingTabs tabs={positions} bind:value={$position} label="Player position" />
            </div>
            <div>
              <h3>Album cover in the player</h3>
              <SlidingTabs tabs={artworks} bind:value={$artwork} label="Album cover in the player" />
              <p>The full window has a switch of its own: press D there.</p>
            </div>
          </section>
          <section><ThemePicker /></section>
          <section>
            <h3>Visualizer</h3>
            <label><input type="checkbox" bind:checked={$ambient} /> Play it behind the player, too</label>
            <p>Click the record for the full window. While you listen, V switches the visualizer, C its colors, and F hides everything else.</p>
            <div class="colors"><h4>Colors</h4><span aria-hidden="true">{#each $ink.css as color}<i style:background={color}></i>{/each}</span></div>
            <SlidingTabs tabs={sources} bind:value={$source} label="Visualizer colors" />
            <p>{$source === "theme" ? "From the theme above." : $source === "original" ? "The Windows Media Player ones look the way they did back then. The others follow the theme." : $source === "cover" ? "Picked from the cover of whatever is playing." : "Three new colors with every song."}</p>
            <VisualPicker />
          </section>
        {:else if id === "sound"}
          <AudioOutput />
          <StartupVolume />
        {:else if id === "library"}
          <MusicFolders add={() => { shut(); add(); }} />
          <section>
            <h3>Playlists</h3>
            <div><button class="plain" onclick={() => { shut(); dialog.set({ at: "musicbee" }); }}><Icon name="import" />Import from MusicBee…</button></div>
          </section>
          <section>
            <h3>Lyrics</h3>
            <label><input type="checkbox" checked={$lookup === "on"} onchange={e => lookup.set(e.currentTarget.checked ? "on" : "off")} /> Look online for songs that have none</label>
            <p>Only while the lyrics panel is open. Sends the title, artist, album and length of the song to lrclib.net. L opens the panel.</p>
          </section>
          <section>
            <h3>Artists</h3>
            <label><input type="checkbox" checked={$artistLookup === "on"} onchange={e => artistLookup.set(e.currentTarget.checked ? "on" : "off")} /> Look online for pictures, popular songs and similar artists</label>
            <p>When you open an artist or start a mix. Sends only the artist’s name to Deezer, and to MusicBrainz if Deezer doesn’t know it. You can also choose your own picture on their page.</p>
          </section>
        {:else}
          <Shortcuts />
        {/if}
      </div>
    {/each}
  </div>
</dialog>

<style>
  dialog { width: min(880px, 92vw); height: min(660px, 84vh); padding: 0; overflow: hidden; }
  dialog[open] { display: grid; grid-template: "rail header" auto "rail panels" minmax(0, 1fr) / 214px minmax(0, 1fr); }

  .rail { grid-area: rail; min-height: 0; overflow: hidden auto; box-sizing: border-box; padding: 26px 14px 14px; background: linear-gradient(var(--panel)); border-right: 1px solid var(--line); }
  h1 { padding: 0 12px 20px; font-size: 26px; }
  .tabs { --size: 44px; --gap: 5px; position: relative; display: grid; grid-auto-rows: var(--size); gap: var(--gap); }
  .tabs button { position: relative; justify-content: start; gap: 13px; min-width: 0; padding: 0 14px; border-radius: 14px; font-weight: 600; }
  .tabs button:hover:enabled { background: color-mix(in oklab, var(--raised) 60%, transparent); }
  .tabs button[aria-selected=true], .tabs button[aria-selected=true]:hover { background: none; color: var(--text); font-weight: 680; cursor: default; }
  .tabs button :global(svg) { transition: transform .4s var(--spring); }
  .tabs button:hover :global(svg) { transform: scale(1.14) rotate(-4deg); }
  .tabs button:focus-visible { outline-offset: -3px; }
  /* One marker slides from tab to tab, lit from below like the side panel. */
  .marker { position: absolute; top: 0; left: 0; width: 100%; height: var(--size); transform: translateY(calc(var(--at) * (100% + var(--gap)))); transition: transform .32s var(--slide); }
  .marker::after, .marker i, .marker i::before { content: ""; position: absolute; inset: 0; border-radius: 14px; }
  .marker::after { z-index: -1; inset: 62% 7% -9px; background: var(--glow); opacity: .8; filter: blur(9px); }
  .marker i { background: linear-gradient(var(--raised), var(--bg)); }
  .marker i::before { padding: 1.5px; background: var(--glow); mask: linear-gradient(to top, #000, #0003 70%, transparent) intersect, linear-gradient(#000 0 0) content-box exclude, linear-gradient(#000 0 0); }

  .version { grid-area: rail; place-self: end start; padding: 0 26px 18px; font-size: 12px; color: var(--faint); pointer-events: none; }

  header { grid-area: header; display: flex; align-items: center; justify-content: space-between; padding: 20px 18px 12px 30px; }
  header h2 { font-size: 22px; }
  header button { padding: 10px; border-radius: 50%; }

  .panels { grid-area: panels; display: grid; grid-template: minmax(0, 1fr) / minmax(0, 1fr); min-height: 0; }
  .panel { grid-area: 1 / 1; min-width: 0; overflow: hidden auto; padding: 8px 30px 30px; visibility: hidden; opacity: 0; transform: translateY(10px); }
  .panel.on { visibility: visible; opacity: 1; transform: none; transition: opacity .2s, transform .32s var(--out); }
  .panel > :global(section) { display: grid; grid-template-columns: minmax(0, 1fr); gap: 13px; min-width: 0; font-size: 14px; }
  .panel > :global(section + section) { margin-top: 24px; padding-top: 22px; border-top: 1px solid var(--line); }
  .panel :global(h3) { font-size: 17px; }
  .panel :global(section p) { margin: 0; }
  .panel > .pair { grid-template-columns: repeat(auto-fit, minmax(min(250px, 100%), 1fr)); gap: 24px 18px; }
  .pair div { display: grid; align-content: start; gap: 13px; min-width: 0; }
  .plain { margin-left: -12px; color: var(--link); }
  .colors { display: flex; align-items: center; gap: 12px; margin-top: 8px; }
  h4 { margin: 0; font-size: 14px; font-weight: 680; }
  .colors span { display: flex; gap: 5px; }
  .colors i { width: 16px; height: 16px; border-radius: 50%; }

  /* Too narrow for a column: the tabs run along the top. */
  @media(max-width: 720px) {
    dialog[open] { grid-template: "header" auto "rail" auto "panels" minmax(0, 1fr) "version" auto / minmax(0, 1fr); }
    h1 { display: none; }
    .version { grid-area: version; place-self: center; padding: 8px; }
    .rail { overflow: visible; padding: 0 12px 10px; border-right: 0; border-bottom: 1px solid var(--line); background: none; }
    .tabs { --size: 54px; --gap: 2px; grid-template: var(--size) / repeat(var(--count), minmax(0, 1fr)); grid-auto-flow: column; }
    .tabs button { flex-direction: column; justify-content: center; gap: 4px; padding: 0 2px; font-size: 11.5px; letter-spacing: -.01em; }
    .tabs button span { max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .marker { width: calc((100% - (var(--count) - 1) * var(--gap)) / var(--count)); transform: translateX(calc(var(--at) * (100% + var(--gap)))); }
    header { padding: 14px 12px 10px 22px; }
    .panel { padding: 16px 22px 24px; }
  }
  @media(max-width: 560px) { .tabs button { font-stretch: 84%; } }
</style>
