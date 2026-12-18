<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { commands, type QueueRow } from "../bindings";
  import { player, send } from "../stores/player";
  import Icon from "./Icon.svelte";
  import Cover from "./Cover.svelte";

  let { close }: { close: () => void } = $props();
  let count = $derived($player?.queue_len ?? 0);
  let cursor = $derived($player?.queue_index ?? 0);
  let revision = $derived($player?.queue_revision);
  let viewport: HTMLDivElement;
  let scroll = $state(0);
  let offset = $state(0);
  let rows = $state.raw<QueueRow[]>([]);
  let failure = $state(false);
  let retry = $state(0);
  const height = 54;
  let start = $derived(Math.max(0, Math.floor(scroll / height / 30) * 30 - 30));

  function locate() {
    viewport.scrollTop = Math.max(0, (cursor - 2) * height);
    scroll = viewport.scrollTop;
  }
  onMount(locate);
  onMount(() => {
    const listener = listen("library://changed", () => retry++);
    return () => { void listener.then(stop => stop()); };
  });

  $effect(() => {
    void revision;
    void retry;
    const from = start;
    let current = true;
    failure = false;
    commands.getQueue(from, 100).then(page => {
      if (!current) return;
      offset = from;
      rows = page;
    }).catch(() => { if (current) failure = true; });
    return () => { current = false; };
  });
</script>

<svelte:window onkeydown={event => { if (event.key === "Escape") close(); }} />
<aside aria-label="Playback queue">
  <header>
    <h2>Queue</h2>
    {#if count}<button title="Show current song" onclick={locate}>{cursor + 1} of {count}</button>{/if}
    <button aria-label="Close queue" onclick={close}><Icon name="close" /></button>
  </header>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex (Keyboard scrolling for the virtual queue.) -->
  <div class="viewport" role="region" aria-label="Queued songs" tabindex="0" bind:this={viewport} onscroll={() => scroll = viewport.scrollTop}>
    {#if !count}
      <p>Play a song or use its ••• menu to add it here.</p>
    {:else if failure}
      <p>Couldn’t load the queue. <button onclick={() => retry++}>Retry</button></p>
    {:else}
      <div class="space" style:height="{count * height}px">
        <div class="rows" style:top="{offset * height}px">
          {#each rows as entry, i (entry.key)}
            {@const index = offset + i}
            <div class="entry" class:active={index === cursor} style:height="{height}px">
              <button class="song" disabled={entry.missing} title={entry.title} onclick={() => send(commands.queuePlay(entry.key))}>
                <span>{index + 1}</span>
                <Cover id={entry.track_id} />
                <span class="text">{entry.title}<small>{entry.missing ? "Unavailable" : entry.artist}</small></span>
              </button>
              <button title="Move up" aria-label="Move {entry.title} up" disabled={!index} onclick={() => send(commands.queueMove(entry.key, index - 1))}><Icon name="up" /></button>
              <button title="Move down" aria-label="Move {entry.title} down" disabled={index === count - 1} onclick={() => send(commands.queueMove(entry.key, index + 1))}><Icon name="down" /></button>
              <button title="Remove" aria-label="Remove {entry.title}" onclick={() => send(commands.queueRemove(entry.key))}><Icon name="close" /></button>
            </div>
          {/each}
        </div>
      </div>
    {/if}
  </div>
</aside>

<style>
  aside { position: absolute; bottom: 100%; right: 0; width: min(410px, 94vw); background: #191e1b; border: 1px solid #384139; border-radius: 15px 0 0; box-shadow: -8px -8px 35px #0005; }
  header, .entry { display: flex; align-items: center; padding: 0 10px; }
  header { padding: 12px 14px 12px 20px; border-bottom: 1px solid #343c37; }
  h2 { font-size: 21px; margin-right: auto; }
  .viewport { max-height: min(55vh, 580px); overflow: auto; }
  .space { position: relative; overflow: hidden; }
  .rows { position: absolute; width: 100%; }
  .active { background: #293722; }
  .active .song { color: var(--accent); }
  button { padding: 7px; }
  .song { flex: 1; text-align: left; justify-content: flex-start; min-width: 0; gap: 14px; }
  .text, small { display: block; white-space: nowrap; text-overflow: ellipsis; overflow: hidden; }
  small { margin-top: 2px; color: #9ba59f; }
  p { margin: 24px; }
</style>
