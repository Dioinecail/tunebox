<script lang="ts">
  import { commands } from "../bindings";
  import { player, send, transportError } from "../stores/player";
  import Icon from "./Icon.svelte";

  let track = $derived($player?.track);
  let playing = $derived($player?.status === "Playing");
  let stopped = $derived($player?.status === "Stopped");
  let duration = $derived(track?.duration_ms ?? 0);
  let preview = $state<number | null>(null);
  let position = $derived(preview ?? $player?.position_ms ?? 0);
  let volume = $derived($player?.volume ?? 0);
  let remembered = $state(35);
  let error = $derived($transportError || $player?.error);

  function time(ms: number) {
    const seconds = Math.floor(ms / 1000);
    return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
  }

  function mute() {
    if (volume) remembered = volume;
    void send(commands.setVolume(volume ? 0 : remembered));
  }
</script>

<footer aria-label="Now playing">
  {#if error}
    <div class="error" role="alert">
      <span>{error}</span>
      <button aria-label="Dismiss error" onclick={() => send(commands.stop())}><Icon name="close" /></button>
    </div>
  {/if}
  <div class="bar">
    <div class="song">
      <div class="cover" class:playing><Icon name="music" /></div>
      <div class="metadata">
        <strong title={track?.title}>{track?.title ?? "Nothing playing"}</strong>
        <small>{track?.artist ?? "Double-click a song to play"}</small>
      </div>
    </div>
    <div class="transport">
      <button class="primary" disabled={!track} aria-label={playing ? "Pause" : "Play"}
        onclick={() => send(playing ? commands.pause() : commands.resume())}>
        <Icon name={playing ? "pause" : "play"} />
      </button>
      <button disabled={!track || stopped} aria-label="Stop" onclick={() => send(commands.stop())}><Icon name="stop" /></button>
    </div>
    <div class="timeline">
      <span>{time(position)}</span>
      <input aria-label="Seek" aria-valuetext={time(position)} type="range" min="0" max={duration || 1}
        step="1" value={position} disabled={!duration || stopped}
        oninput={e => preview = e.currentTarget.valueAsNumber}
        onpointercancel={() => preview = null}
        onchange={e => { void send(commands.seek(e.currentTarget.valueAsNumber)); preview = null; }} />
      <span>{duration ? time(duration) : "–:––"}</span>
    </div>
    <div class="volume">
      <button aria-label={volume ? "Mute" : "Unmute"} onclick={mute}><Icon name={volume ? "volume" : "muted"} /></button>
      <input type="range" aria-label="Playback volume" min="0" max="100" value={volume}
        aria-valuetext="{volume} percent" disabled={!$player}
        oninput={e => send(commands.setVolume(e.currentTarget.valueAsNumber))} />
      <span>{volume}%</span>
    </div>
  </div>
</footer>

<style>
  footer { border-top: 1px solid #303732; background: #191e1b; }
  .bar {
    display: grid; grid-template-columns: minmax(140px, 1fr) auto minmax(160px, 2fr) minmax(135px, .8fr);
    align-items: center; gap: 20px; padding: 17px 24px;
  }
  .song, .transport, .timeline, .volume, .error { display: flex; align-items: center; gap: 10px; min-width: 0; }
  .cover { flex: none; display: grid; place-items: center; background: #2a332e; color: #a5b1aa; border-radius: 9px; width: 44px; height: 44px; }
  .cover.playing { color: var(--accent); background: #34462b; }
  .metadata { min-width: 0; }
  strong, small { display: block; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  strong { font-size: 14px; font-weight: 600; }
  small { margin-top: 3px; font-size: 12px; color: #a6b0ac; }
  button { padding: 7px; border-radius: 50%; }
  .transport button.primary { padding: 12px; }
  .timeline, .volume { font-size: 12px; font-variant-numeric: tabular-nums; color: #b8c1bc; }
  .volume { gap: 6px; }
  .volume span { width: 34px; text-align: right; flex: none; }
  input { min-width: 0; width: 100%; margin: 0; accent-color: var(--accent); cursor: pointer; }
  input:disabled { opacity: .45; cursor: default; }
  .error { background: #36281c; color: #ffcb90; padding: 4px 20px; justify-content: space-between; font-size: 14px; overflow-wrap: anywhere; }
  @media(max-width: 770px) {
    .bar { grid-template-columns: minmax(0,1fr) auto 130px; gap: 10px; padding: 12px 16px; }
    .timeline { grid-column: 1/-1; grid-row: 2; }
  }
</style>
