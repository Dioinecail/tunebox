<script lang="ts">
  import { onMount } from "svelte";
  import { commands } from "../bindings";

  let saved = $state<number>();
  let volume = $state(0);
  let busy = $state(true);
  let error = $state("");
  const bars = Array.from({ length: 88 }, (_, i) =>
    8 + 86 * Math.abs(Math.sin(i * 0.19) * Math.cos(i * 0.036)) * (0.5 + 0.5 * Math.abs(Math.sin(i * 7.2)))
  );

  async function syncVolume() {
    busy = true;
    error = "";
    try {
      saved = saved === undefined
        ? await commands.getStartupVolume()
        : await commands.saveStartupVolume(volume);
      volume = saved;
    } catch {
      error = saved === undefined ? "Couldn’t load volume." : "Couldn’t save volume.";
    } finally {
      busy = false;
    }
  }

  onMount(() => { void syncVolume(); });
</script>

<section>
  <div class="heading">
    <h1><label for="volume">Startup volume</label></h1>
    <output for="volume">{saved === undefined ? "—" : `${volume}%`}</output>
  </div>
  <p>Choose the volume Tunebox starts with.</p>
  <div class="wave" aria-hidden="true">
    {#each bars as height, i}
      <span style:height="{height}%" class:active={i < bars.length * volume / 100}></span>
    {/each}
  </div>
  <input id="volume" type="range" min="0" max="100" bind:value={volume}
    disabled={busy || saved === undefined} aria-valuetext="{volume} percent" />
  <div class="scale" aria-hidden="true"><span>Mute</span><span>100%</span></div>
  <footer>
    <div role="status">
      {error || (busy ? "Working…" : saved === volume ? "Saved on this device" : "Unsaved changes")}
    </div>
    <button class="primary" onclick={syncVolume} disabled={busy || saved === volume}>
      {error ? "Retry" : "Save volume"}
    </button>
  </footer>
</section>

<style>
  section { width: min(100%, 540px); }
  .heading, footer, .scale {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  h1, output { margin: 0; font-size: clamp(26px, 4vw, 36px); font-weight: 600; letter-spacing: -1.3px; }
  output { color: var(--accent); font-variant-numeric: tabular-nums; }
  p, footer, .scale { color: var(--muted); }
  p { margin: 6px 0 25px; }
  .wave { height: 114px; display: flex; align-items: center; gap: 3px; }
  .wave span { flex: 1; border-radius: 4px; background: var(--border); }
  .wave .active { background: var(--accent-fill); }
  input { width: 100%; margin: 10px 0; accent-color: var(--accent); cursor: pointer; }
  .scale { font-size: 13px; }
  footer { border-top: 1px solid var(--line); margin-top: 28px; padding-top: 20px; font-size: 14px; }
  button {
    border: none;
    border-radius: 22px;
    padding: 12px 22px;
    font: inherit;
    font-weight: 600;
    color: var(--on-accent);
    background: var(--accent-fill);
    cursor: pointer;
  }
  button:disabled { background: var(--hover); color: var(--secondary); cursor: default; }
  button:enabled:hover { background: var(--accent-hover); }
</style>
