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
    <h2><label for="volume">Startup volume</label></h2>
    <output for="volume">{saved === undefined ? "—" : `${volume}%`}</output>
  </div>
  <p>Choose the volume Soulgem starts with.</p>
  <div class="wave" aria-hidden="true">
    {#each bars as height, i}
      <span style:height="{height}%" class:active={i < bars.length * volume / 100}></span>
    {/each}
  </div>
  <input id="volume" class="slider" style:--fill="{volume}%" type="range" min="0" max="100" bind:value={volume}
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
  section { border-top: 1px solid var(--line); margin-top: 26px; padding-top: 22px; }
  .heading, footer, .scale {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  output { font-size: 21px; }
  output { font-weight: 760; font-stretch: 116%; letter-spacing: -.02em; }
  output { color: var(--link); font-variant-numeric: tabular-nums; }
  p, footer, .scale { color: var(--muted); }
  p { margin: 4px 0 16px; font-size: 14px; }
  .wave { height: 64px; display: flex; align-items: center; gap: 3px; }
  .wave span { flex: 1; border-radius: 4px; background: var(--line); }
  .wave .active { background: var(--primary); }
  input { margin: 12px 0; }
  .scale { font-size: 13px; }
  footer { border-top: 1px solid var(--line); margin-top: 18px; padding-top: 16px; font-size: 14px; }
</style>
