<script lang="ts">
  import { asked, player, seek } from "../stores/player";
  let preview = $state<number | null>(null);
  let duration = $derived($player?.track?.duration_ms ?? 0);
  // Going back to the old place until the player has jumped would look like a hitch.
  let position = $derived(preview ?? $asked ?? $player?.position_ms ?? 0);
  function time(ms: number) {
    const seconds = Math.floor(ms / 1000);
    return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
  }
</script>

<div>
  <span>{time(position)}</span>
  <input class="slider" aria-label="Seek" aria-valuetext={time(position)} type="range" min="0" max={duration || 1}
    step="1" value={position} disabled={!duration || $player?.status === "Stopped"}
    style:--fill="{duration ? Math.min(100, position / duration * 100) : 0}%"
    oninput={e => preview = e.currentTarget.valueAsNumber}
    onpointercancel={() => preview = null}
    onchange={e => { void seek(e.currentTarget.valueAsNumber); preview = null; }} />
  <span>{duration ? time(duration) : "–:––"}</span>
</div>

<style>
  div { display: flex; align-items: center; gap: 10px; flex: 1; min-width: 0; }
  span { flex: none; min-width: 32px; font-size: 12px; font-weight: 560; font-variant-numeric: tabular-nums; color: var(--text); }
  span:last-child { text-align: right; }
</style>
