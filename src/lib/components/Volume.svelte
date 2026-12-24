<script module lang="ts">
  // Unmuting anywhere brings back the volume from before it was muted.
  let remembered = 35;
</script>

<script lang="ts">
  import { commands } from "../bindings";
  import { player, send } from "../stores/player";
  import Icon from "./Icon.svelte";
  let volume = $derived($player?.volume ?? 0);

  function mute() {
    if (volume) remembered = volume;
    void send(commands.setVolume(volume ? 0 : remembered));
  }
</script>

<div class="volume">
  <button aria-label={volume ? "Mute" : "Unmute"} title={volume ? "Mute" : "Unmute"} onclick={mute}><Icon name={volume ? "volume" : "muted"} /></button>
  <input class="slider" type="range" aria-label="Playback volume" min="0" max="100" value={volume} style:--fill="{volume}%"
    aria-valuetext="{volume} percent" title="Volume {volume}%" disabled={!$player}
    oninput={e => send(commands.setVolume(e.currentTarget.valueAsNumber))} />
</div>

<style>
  .volume { display: flex; align-items: center; gap: 4px; width: 112px; flex: none; }
  button { padding: 6px; border-radius: 50%; color: color-mix(in oklab, var(--text) 84%, var(--bg)); }
  /* The narrow player only has room to mute. */
  @container deck (max-width: 660px) {
    .volume { width: auto; }
    input { display: none; }
  }
</style>
