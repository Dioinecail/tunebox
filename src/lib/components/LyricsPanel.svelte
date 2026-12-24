<script lang="ts">
  import { commands, type Lyrics_Serialize as Lyrics } from "../bindings";
  import { dialog } from "../desk";
  import { lookup, origins, revision } from "../lyrics";
  import { still } from "../motion";
  import { player, send } from "../stores/player";
  import Icon from "./Icon.svelte";

  let { close }: { close: () => void } = $props();
  let id = $derived($player?.track?.id);
  let lyrics = $state.raw<Lyrics | null>();
  let offline = $state(false);
  let retry = $state(0);
  let shown: number | undefined;
  let list = $state<HTMLDivElement>();

  $effect(() => {
    void $revision;
    void retry;
    const song = id;
    const online = $lookup === "on";
    if (song !== shown) { lyrics = undefined; list?.scrollTo(0, 0); }
    shown = song;
    offline = false;
    if (!song) return;
    let live = true;
    let timer = 0;
    commands.getLyrics(song, false).then(found => {
      if (!live) return;
      if (found || !online) { lyrics = found; return; }
      // Don't ask about songs that are only being skipped.
      timer = window.setTimeout(() => commands.getLyrics(song, true).then(
        next => { if (live) lyrics = next; },
        () => { if (live) { lyrics = null; offline = true; } }
      ), 600);
    }, () => { if (live) lyrics = null; });
    return () => { live = false; clearTimeout(timer); };
  });

  // The player reports its position a few times a second. Count on in between.
  let clock = $state(0);
  $effect(() => {
    const from = $player?.position_ms ?? 0;
    clock = from;
    if ($player?.status !== "Playing" || !lyrics?.synced) return;
    const start = performance.now();
    const timer = setInterval(() => clock = from + performance.now() - start, 60);
    return () => clearInterval(timer);
  });
  let active = $derived.by(() => {
    if (!lyrics?.synced) return -1;
    let at = -1;
    // Light a line up just before it is sung.
    lyrics.lines.forEach((line, i) => { if (line.at_ms !== null && line.at_ms <= clock + 180) at = i; });
    return at;
  });

  // Follow the song, unless the listener is reading elsewhere.
  let reading = $state(false);
  let timer = 0;
  function read() {
    reading = true;
    clearTimeout(timer);
    timer = window.setTimeout(() => reading = false, 4000);
  }
  $effect(() => {
    const line = list?.querySelectorAll<HTMLElement>("[data-line]")[active];
    if (!list || reading || !line) return;
    list.scrollTo({ top: line.offsetTop - list.clientHeight * .38 + line.offsetHeight / 2, behavior: $still ? "instant" : "smooth" });
  });
  const find = (write = false) => { if (id) dialog.set({ at: "lyrics", id, write }); };
</script>

<svelte:window onkeydown={event => { if (event.key === "Escape" && !document.querySelector("dialog[open], :popover-open")) close(); }} />
<aside aria-label="Lyrics">
  <header>
    <h2>Lyrics</h2>
    <button title="Find other lyrics" aria-label="Find other lyrics" disabled={!id} onclick={() => find()}><Icon name="search" /></button>
    <button title="Write or edit" aria-label="Write or edit lyrics" disabled={!id} onclick={() => find(true)}><Icon name="edit" /></button>
    <button title="Close" aria-label="Close lyrics" onclick={close}><Icon name="close" /></button>
  </header>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex (Keyboard users need to scroll the lyrics.) -->
  <div class="lines" class:synced={lyrics?.synced} role="region" aria-label="Lyrics of {$player?.track?.title ?? 'the current song'}" tabindex="0" bind:this={list}
    onwheel={read} onpointerdown={read} ontouchmove={read}>
    {#if !id}
      <p>Play a song to see its lyrics.</p>
    {:else if lyrics === undefined}
      <p class="wait">{$lookup === "on" ? "Looking for lyrics…" : "Loading…"}</p>
    {:else if lyrics?.instrumental}
      <p class="big">No words in this one.</p>
      <p>It’s marked as instrumental.</p>
    {:else if lyrics?.synced}
      {#each lyrics.lines as line, i (i)}
        <button data-line class:active={i === active} class:past={i < active} aria-current={i === active ? "true" : undefined} disabled={line.at_ms === null}
          onclick={() => { reading = false; void send(commands.seek(line.at_ms!)); }}>{line.text || "♪"}</button>
      {/each}
    {:else if lyrics}
      <div class="text">{#each lyrics.lines as line}<p>{line.text || " "}</p>{/each}</div>
    {:else}
      <p class="big">{offline ? "Couldn’t reach LRCLIB." : "No lyrics for this song yet."}</p>
      {#if offline}<button class="primary" onclick={() => retry++}>Try again</button>{/if}
      <div class="ways">
        <button onclick={() => find()}><Icon name="search" />Search for them</button>
        <button onclick={() => find(true)}><Icon name="edit" />Write or paste them</button>
      </div>
    {/if}
  </div>
  <footer>
    <label title="Sends the title, artist, album and length of the song to lrclib.net">
      <input type="checkbox" checked={$lookup === "on"} onchange={e => lookup.set(e.currentTarget.checked ? "on" : "off")} />Look online</label>
    {#if lyrics}<span>{origins[lyrics.origin]}</span>{/if}
  </footer>
</aside>

<style>
  aside { flex: 1; min-width: 0; display: flex; flex-direction: column; background: color-mix(in srgb, var(--surface) 90%, transparent); backdrop-filter: blur(24px); border: 1px solid var(--line); border-radius: 22px; box-shadow: 0 24px 70px var(--shadow); overflow: hidden; }
  header { display: flex; align-items: center; padding: 12px 14px 12px 20px; border-bottom: 1px solid var(--line); }
  h2 { font-size: 21px; margin-right: auto; }
  header button { padding: 9px; border-radius: 50%; }
  .lines { position: relative; flex: 1; min-height: 0; overflow: auto; padding: 22px 20px; outline-offset: -4px; }
  .synced { padding-block: 34% 60%; mask: linear-gradient(transparent, #000 34px calc(100% - 60px), transparent); }
  .synced button { display: block; width: 100%; padding: 8px 10px; margin-inline: -10px; text-align: left; border-radius: 12px; font-size: 21px; font-weight: 720; line-height: 1.28; letter-spacing: -.015em; color: var(--muted); overflow-wrap: anywhere; transform-origin: left; transition: color .3s, opacity .3s, transform .45s var(--out); }
  .synced button:disabled { opacity: 1; }
  .synced .past { opacity: .62; }
  .synced .active, .synced .active:hover { color: var(--text); opacity: 1; transform: scale(1.045); }
  .synced button:hover:enabled { color: var(--text); background: color-mix(in srgb, var(--text) 7%, transparent); }
  .text p { margin: 0; min-height: 1.6em; font-size: 16px; line-height: 1.6; color: var(--text); overflow-wrap: anywhere; }
  .big { margin: 0 0 6px; font-size: 21px; font-weight: 720; line-height: 1.28; color: var(--text); }
  .ways { display: grid; justify-items: start; margin: 10px 0 0 -12px; }
  .ways button { color: var(--link); }
  footer { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 11px 20px; border-top: 1px solid var(--line); font-size: 13px; color: var(--muted); }
  footer span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  label { display: flex; align-items: center; gap: 7px; flex: none; }
  label input { margin: 0; }
</style>
