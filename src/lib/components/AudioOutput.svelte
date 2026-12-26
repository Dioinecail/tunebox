<script lang="ts">
  import { onMount } from "svelte";
  import { commands } from "../bindings";
  import { player } from "../stores/player";
  import Icon from "./Icon.svelte";

  let devices = $state<string[]>([]);
  let error = $state("");
  let preferred = $derived($player?.preferred_device ?? "");
  async function refresh() {
    error = "";
    try { devices = [...new Set(await commands.outputDevices())]; }
    catch { error = "Couldn’t list audio devices."; }
  }
  onMount(() => { void refresh(); });
  async function choose(name: string) {
    error = "";
    try { await commands.setOutputDevice(name || null); }
    catch { error = "Couldn’t save output."; }
  }
</script>

<section>
  <h3><label for="output">Audio output</label></h3>
  <div class="row">
    <select id="output" value={preferred} onchange={e => void choose(e.currentTarget.value)}>
      <option value="">Windows default</option>
      {#if preferred && !devices.includes(preferred)}<option value={preferred}>{preferred} (offline)</option>{/if}
      {#each devices as name}<option value={name}>{name}</option>{/each}
    </select>
    <button onclick={refresh}><Icon name="refresh" />Refresh</button>
  </div>
  <p>{$player?.active_device ? `Playing through ${$player.active_device} · ${$player.output_rate} Hz` : "Uses the Windows default if your output is unavailable."}</p>
  <div class="error" role="status">{error}</div>
</section>

<style>
  .row { display: flex; align-items: center; gap: 6px; }
  select { flex: 1; width: 0; text-overflow: ellipsis; }
  button { flex: none; color: var(--link); }
  .error { color: var(--warn); }
  .error:empty { display: none; }
</style>
