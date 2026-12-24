<script lang="ts">
  import { commands } from "../bindings";
  import { player, send, transportError } from "../stores/player";
  import Icon from "./Icon.svelte";
  import Cover from "./Cover.svelte";
  import GroupLink from "./GroupLink.svelte";
  let previewCover: HTMLDialogElement;
  import QueuePanel from "./QueuePanel.svelte";

  let queueOpen = $state(false);
  let count = $derived($player?.queue_len ?? 0);
  let repeat = $derived($player?.repeat ?? "Off");
  let shuffle = $derived($player?.shuffle ?? false);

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
  <dialog bind:this={previewCover} aria-label="Now playing artwork">
    <button aria-label="Close artwork" onclick={() => previewCover.close()}><Cover id={track?.id} size={300} large /></button>
    <h2>{track?.title}</h2>
    {#if track}<small><GroupLink name={track.artist} close={() => { previewCover.close(); queueOpen = false; }} /></small>{/if}
  </dialog>
  {#if queueOpen}
    <QueuePanel close={() => queueOpen = false} />
  {/if}
  {#if error}
    <div class="error" role="alert">
      <span>{error}</span>
      <button aria-label="Dismiss error" onclick={() => send(commands.stop())}><Icon name="close" /></button>
    </div>
  {/if}
  <div class="bar">
    <div class="song">
      <button class="cover" disabled={!track} aria-label="Enlarge artwork" onclick={() => previewCover.showModal()}>
        <Cover id={track?.id} size={48} large />
      </button>
      <div class="metadata">
        <strong title={track?.title}>{track?.title ?? "Nothing playing"}</strong>
        <small>
          {#if track}<GroupLink name={track.artist} close={() => queueOpen = false} />
          {:else}Double-click a song to play{/if}
        </small>
      </div>
    </div>
    <div class="transport">
      <button class:enabled={shuffle} aria-pressed={shuffle} title="Shuffle" aria-label="Shuffle"
        onclick={() => send(commands.setShuffle(!shuffle))}><Icon name="shuffle" /></button>
      <button disabled={!count} aria-label="Previous" title="Previous or restart" onclick={() => send(commands.prev())}><Icon name="prev" /></button>
      <button class="primary" disabled={!count} aria-label={playing ? "Pause" : "Play"}
        onclick={() => send(playing ? commands.pause() : commands.resume())}>
        <Icon name={playing ? "pause" : "play"} />
      </button>
      <button disabled={!count} aria-label="Next" title="Next" onclick={() => send(commands.next())}><Icon name="next" /></button>
      <button disabled={!track || stopped} aria-label="Stop" onclick={() => send(commands.stop())}><Icon name="stop" /></button>
      <button class:enabled={repeat !== "Off"} aria-label="Repeat: {repeat}" title="Repeat: {repeat}"
        onclick={() => send(commands.setRepeat(repeat === "Off" ? "All" : repeat === "All" ? "One" : "Off"))}>
        <Icon name="repeat" />{#if repeat === "One"}<b>1</b>{/if}
      </button>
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
    <button class="queue" class:enabled={queueOpen} aria-label="Queue" title="Queue" aria-expanded={queueOpen}
      onclick={() => queueOpen = !queueOpen}><Icon name="queue" />{count}</button>
  </div>
</footer>

<style>
  footer { position: relative; border-top: 1px solid var(--line); background: var(--panel); }
  .bar {
    display: grid; grid-template-columns: minmax(140px, 1fr) auto minmax(160px, 2fr) minmax(135px, .8fr) auto;
    align-items: center; gap: 14px; padding: 17px 20px;
  }
  .song, .transport, .timeline, .volume, .error { display: flex; align-items: center; gap: 10px; min-width: 0; }
  .cover, dialog button { flex: none; padding: 0; }
  dialog { text-align: center; width: 350px; }
  dialog h2 { margin: 16px 0 4px; }
  dialog small { display: flex; justify-content: center; }
  .metadata { min-width: 0; }
  strong, small { display: block; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  strong { font-size: 14px; font-weight: 600; }
  small { margin-top: 3px; font-size: 12px; color: var(--muted); }
  button { padding: 7px; border-radius: 50%; }
  .transport { gap: 2px; }
  button.enabled { color: var(--accent); background: var(--selected); }
  button.queue { border-radius: 8px; gap: 6px; font-size: 12px; }
  .transport button { position: relative; }
  b { position: absolute; font-size: 10px; background: var(--selected); }
  .transport button.primary { padding: 12px; }
  .timeline, .volume { font-size: 12px; font-variant-numeric: tabular-nums; color: var(--secondary); }
  .volume { gap: 6px; }
  .volume span { width: 34px; text-align: right; flex: none; }
  input { min-width: 0; width: 100%; margin: 0; accent-color: var(--accent); cursor: pointer; }
  input:disabled { opacity: .45; cursor: default; }
  .error { background: color-mix(in srgb, var(--warning) 10%, var(--main)); color: var(--warning); padding: 4px 20px; justify-content: space-between; font-size: 14px; overflow-wrap: anywhere; }
  @media(max-width: 850px) {
    .bar { grid-template-columns: minmax(0,1fr) auto 130px auto; gap: 10px; padding: 12px 16px; }
    .timeline { grid-column: 1/-1; grid-row: 2; }
  }
  @media(max-width: 630px) {
    .bar { grid-template-columns: minmax(0,1fr) 120px auto; padding: 8px 12px; gap: 6px; }
    .transport { grid-row: 3; grid-column: 1/-1; justify-content: center; gap: 8px; }
    .transport button.primary { padding: 8px; }
  }
</style>
