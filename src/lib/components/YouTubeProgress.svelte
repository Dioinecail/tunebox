<script lang="ts">
  import { commands, type YouTubeSetup } from "../bindings";
  import { parts } from "../youtube";

  let { setup, updating = false }: { setup: YouTubeSetup; updating?: boolean } = $props();
</script>

<div class="progress">
  <span role="status">{setup.unpacking ? "Unpacking" : updating ? "Updating" : "Downloading"} {parts[setup.part].name}</span>
  <small>{setup.megabytes} of {setup.of} MB</small>
  <button onclick={() => commands.youtubeStopSetup()}>Cancel</button>
  <span class="track"><i style:transform="scaleX({setup.megabytes / Math.max(1, setup.of)})"></i></span>
</div>

<style>
  .progress { display: grid; grid-template-columns: auto 1fr auto; align-items: center; gap: 4px 12px; font-size: 14px; color: var(--text); font-weight: 600; }
  small { font-size: 13px; font-weight: 500; color: var(--muted); font-variant-numeric: tabular-nums; }
  button { padding: 6px 10px; }
  .track { grid-column: 1 / -1; height: 4px; overflow: hidden; border-radius: 4px; background: var(--raised); }
  i { display: block; height: 100%; border-radius: inherit; background: var(--glow); transform-origin: 0 0; transition: transform .3s linear; }
</style>
