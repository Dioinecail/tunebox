<script lang="ts">
  import { commands } from "../bindings";
  import { player, send } from "../stores/player";
  import Icon from "./Icon.svelte";
  let { large = false, brief = false }: { large?: boolean; /** Leaves out what the miniplayer has no room for. */ brief?: boolean } = $props();
  let count = $derived($player?.queue_len ?? 0);
  let repeat = $derived($player?.repeat ?? "Off");
  let shuffle = $derived($player?.shuffle ?? false);
  let playing = $derived($player?.status === "Playing");
  let stopped = $derived($player?.status === "Stopped");
</script>

<div class="transport" class:large class:brief>
  <button class:enabled={shuffle} aria-pressed={shuffle} title="Shuffle" aria-label="Shuffle"
    onclick={() => send(commands.setShuffle(!shuffle))}><Icon name="shuffle" /></button>
  <button disabled={!count} aria-label="Previous" title="Previous or restart" onclick={() => send(commands.prev())}><Icon name="prev" /></button>
  <button class="primary" class:playing disabled={!count} aria-label={playing ? "Pause" : "Play"} title={playing ? "Pause" : "Play"}
    onclick={() => send(playing ? commands.pause() : commands.resume())}>
    <Icon name={playing ? "pause" : "play"} />
  </button>
  <button disabled={!count} aria-label="Next" title="Next" onclick={() => send(commands.next())}><Icon name="next" /></button>
  {#if !brief}<button disabled={!$player?.track || stopped} aria-label="Stop" title="Stop" onclick={() => send(commands.stop())}><Icon name="stop" /></button>{/if}
  <button class:enabled={repeat !== "Off"} aria-label="Repeat: {repeat}" title="Repeat: {repeat}"
    onclick={() => send(commands.setRepeat(repeat === "Off" ? "All" : repeat === "All" ? "One" : "Off"))}>
    <Icon name="repeat" />{#if repeat === "One"}<b>1</b>{/if}
  </button>
</div>

<style>
  .transport { display: flex; align-items: center; gap: 2px; }
  button { position: relative; padding: 9px; border-radius: 50%; color: var(--text); }
  button:hover:enabled { background: color-mix(in srgb, var(--text) 12%, transparent); }
  button.enabled { color: var(--live); }
  button.enabled::after { content: ""; position: absolute; bottom: 2px; width: 4px; height: 4px; border-radius: 50%; background: currentColor; }
  button.primary { padding: 13px; margin-inline: 4px; background: var(--text); color: var(--bg); border-radius: 50%; transition: background-color .3s, border-radius .4s var(--spring), transform .35s var(--spring), box-shadow .3s; }
  button.primary.playing { background: var(--accent); color: var(--on-accent); border-radius: 34%; }
  button.primary:hover:enabled { background: var(--accent); transform: scale(1.07); box-shadow: 0 6px 26px -6px var(--accent); }
  button.primary:active:enabled { transform: scale(.94); }
  b { position: absolute; top: 3px; right: 3px; display: grid; place-items: center; width: 13px; height: 13px; border-radius: 50%; background: var(--accent); color: var(--on-accent); font-size: 9px; font-weight: 800; }
  .brief button.primary { padding: 9px; }
  .large { gap: 10px; }
  .large button { padding: 12px; }
  .large button.primary { padding: 21px; }
  .large button.primary :global(svg) { width: 24px; height: 24px; }
</style>
