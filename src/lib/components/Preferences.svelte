<script lang="ts">
  import { onMount } from "svelte";
  import { commands } from "../bindings";
  import { player } from "../stores/player";

  let { add }: { add: () => void } = $props();
  let devices = $state<string[]>([]);
  let notice = $state("");
  let folders = $state<string[]>([]);
  let preferred = $derived($player?.preferred_device ?? "");
  async function refresh() {
    try { devices = [...new Set(await commands.outputDevices())]; }
    catch { notice = "Couldn’t list audio devices."; }
  }
  onMount(() => {
    void refresh();
    void commands.getFolders().then(roots => folders = roots.map(f => f.path)).catch(() => notice = "Couldn’t load settings.");
  });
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
</section>
<section>
  <strong>Music folders</strong>
  <button onclick={add}>Add folder</button>
  {#each folders as path}<p>{path}</p>{:else}<p>No folders yet.</p>{/each}
</section>
<section>
  <strong>Keyboard shortcuts</strong>
  <p>Space · Play or pause<br />Ctrl + ← / → · Previous or next<br />Ctrl + , · Settings<br />V · Next visualizer<br />C · Visualizer colors<br />F · Visualizer only, in the full window<br />L · Lyrics<br />1–9 on Home · Speed dial</p>
  <button onclick={exportLog}>Export diagnostic log</button>
  <small>Review file paths before sharing.</small>
  <div role="status">{notice}</div>
</section>
<style>
  section { border-top: 1px solid var(--line); margin-top: 26px; padding-top: 18px; font-size: 14px; }
  select { display: block; width: 100%; margin: 6px 0 12px; }
  p { margin: 5px 0 12px; }
  button { color: var(--link); }
  small { color:var(--muted); }
</style>
