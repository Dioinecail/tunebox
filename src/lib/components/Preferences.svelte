<script lang="ts">
  import { onMount } from "svelte";
  import { commands } from "../bindings";
  import { player } from "../stores/player";

  import { colors, darkPresets, lightPresets, type Theme } from "../theme";

  let { theme = $bindable(), add }: { theme: Theme; add: () => void } = $props();
  let palette = $derived(colors(theme));
  function customize(key: "main" | "accent", value: string) {
    theme = { name: "Custom", custom: { ...palette, [key]: value } };
  }
  let devices = $state<string[]>([]);
  let tray = $state(false);
  let notice = $state("");
  let folders = $state<string[]>([]);
  let preferred = $derived($player?.preferred_device ?? "");
  async function refresh() {
    try { devices = [...new Set(await commands.outputDevices())]; }
    catch { notice = "Couldn’t list audio devices."; }
  }
  onMount(() => {
    void refresh();
    void Promise.all([commands.trayEnabled(), commands.getFolders()]).then(([enabled, roots]) => {
      tray = enabled;
      folders = roots.map(f => f.path);
    }).catch(() => notice = "Couldn’t load settings.");
  });
  async function changeTray(enabled: boolean) {
    try { await commands.setTray(enabled); tray = enabled; }
    catch { notice = "Couldn’t update tray settings."; }
  }
  async function exportLog() {
    try { notice = await commands.exportLog() ? "Log exported." : ""; }
    catch { notice = "Couldn’t export the log. Choose a writable .log file."; }
  }
</script>

<section>
  <label for="output">Audio output</label>
  <button onclick={refresh}>Refresh</button>
  <select id="output" value={preferred} onchange={e => commands.setOutputDevice(e.currentTarget.value || null).catch(() => notice = "Couldn’t save output.")}>
    <option value="">Windows default</option>
    {#if preferred && !devices.includes(preferred)}<option value={preferred}>{preferred} (offline)</option>{/if}
    {#each devices as name}<option value={name}>{name}</option>{/each}
  </select>
  <p>{$player?.active_device ? `Playing through ${$player.active_device} · ${$player.output_rate} Hz` : "Uses the Windows default if your output is unavailable."}</p>
  <label><input type="checkbox" checked={tray} onchange={e => changeTray(e.currentTarget.checked)} /> Close to the notification area</label>
</section>
<section>
  <label for="theme"><strong>Theme</strong></label>
  <select id="theme" bind:value={theme.name}>
    <optgroup label="Dark">
      {#each Object.keys(darkPresets) as name}<option>{name}</option>{/each}
    </optgroup>
    <optgroup label="Light">
      {#each Object.keys(lightPresets) as name}<option>{name}</option>{/each}
    </optgroup>
    <option>Custom</option>
  </select>
  <div class="colors">
    <label>Main color <input type="color" value={palette.main} oninput={e => customize("main", e.currentTarget.value)} /></label>
    <label>Accent color <input type="color" value={palette.accent} oninput={e => customize("accent", e.currentTarget.value)} /></label>
  </div>
  <small>Changing either color saves a Custom theme. Text adjusts for contrast.</small>
</section>
<section>
  <strong>Music folders</strong>
  <button onclick={add}>Add folder</button>
  {#each folders as path}<p>{path}</p>{:else}<p>No folders yet.</p>{/each}
</section>
<section>
  <strong>Keyboard shortcuts</strong>
  <p>Space · Play or pause<br />Ctrl + ← / → · Previous or next<br />Ctrl + , · Settings</p>
  <button onclick={exportLog}>Export diagnostic log</button>
  <small>Review file paths before sharing.</small>
  <div role="status">{notice}</div>
</section>
<style>
  .colors { display: flex; flex-wrap: wrap; gap: 12px; margin-bottom: 8px; }
  .colors label { flex: 1; display: flex; align-items: center; justify-content: space-between; gap: 8px; white-space: nowrap; }
  input[type=color] { cursor: pointer; width: 56px; height: 32px; padding: 2px; border: 1px solid var(--border); border-radius: 6px; background: var(--field); }
  section { border-top: 1px solid var(--border); margin-top: 18px; padding-top: 14px; font-size: 14px; }
  select { display:block; box-sizing:border-box; width:100%; margin:6px 0 12px; background:var(--field); padding:9px; border:1px solid var(--border); border-radius:7px; font: inherit; }
  p { margin: 5px 0 12px; }
  button { color:var(--accent); }
  small { color:var(--muted); }
</style>
