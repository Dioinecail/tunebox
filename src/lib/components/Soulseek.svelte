<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { commands } from "../bindings";
  import { time } from "../play";
  import { download, fits, plain, qualities, search, size, sound, soulseek, title, wish, type Folder, type Quality } from "../soulseek";
  import { saved } from "../theme";
  import Icon from "./Icon.svelte";
  import SlidingTabs from "./SlidingTabs.svelte";
  import SoulseekDownloads from "./SoulseekDownloads.svelte";
  import SoulseekFolder from "./SoulseekFolder.svelte";
  import SoulseekOptions from "./SoulseekOptions.svelte";
  import SoulseekSignIn from "./SoulseekSignIn.svelte";

  const shapes = [["albums", "Albums"], ["songs", "Songs"]] as const;
  const quality = saved<Quality>("soulseek-quality", qualities.map(([key]) => key));
  const STEP = 100;
  let shape = $state<"albums" | "songs">("albums");
  let ready = $state(false);
  let text = $state("");
  let folders = $state.raw<Folder[]>([]);
  // Answers that came while the listener was reading. The list stays put until they ask.
  let fresh = $state.raw<Folder[]>();
  let opened = $state<string>();
  let reading = $state(false);
  let shown = $state(STEP);
  let options = $state(false);
  let ideas = $state<string[]>([]);
  let list = $state<HTMLElement>();

  let link = $derived($soulseek?.connection);
  let current = $derived($soulseek?.search);
  // Losing the connection keeps the page, so that nothing on it is lost.
  let inside = $derived(link === "Online" || link === "Reconnecting" || link === "Elsewhere");
  const key = (folder: Folder) => `${folder.user}\n${folder.path}`;
  let taken = $derived(new Map(($soulseek?.downloads ?? []).map(d => [`${d.user}\n${d.path}`, d])));
  const keep = (all: Folder[]) => all.flatMap(folder => {
    if (ready && !folder.free) return [];
    if ($quality === "any") return [folder];
    const files = folder.files.filter(f => fits(f, $quality));
    return files.length ? [files.length === folder.files.length ? folder : { ...folder, files }] : [];
  });
  let albums = $derived(keep(folders));
  let tracks = $derived(shape === "songs" ? albums.flatMap(folder => folder.files.map(file => ({ folder, file }))) : []);
  let count = $derived(shape === "songs" ? tracks.length : albums.length);
  let more = $derived(fresh ? keep(fresh).length - albums.length : 0);

  async function load() {
    const next = await commands.soulseekResults();
    if (folders.length && (reading || opened)) fresh = next;
    else { folders = next; fresh = undefined; }
  }
  function show() {
    if (fresh) folders = fresh;
    fresh = undefined;
    opened = undefined;
    list?.scrollTo(0, 0);
  }
  function look(words = text) {
    text = words;
    if (!words.trim() || link !== "Online") return;
    folders = [];
    fresh = undefined;
    opened = undefined;
    shown = STEP;
    reading = false;
    void search(words);
  }
  $effect(() => {
    if (!$wish) return;
    text = $wish;
    if (link !== "Online") return;
    $wish = "";
    look();
  });

  onMount(() => {
    void commands.soulseekOpen();
    if (current) text = current.text;
    void load();
    const results = listen("soulseek://results", load);
    const day = Math.floor((Date.now() - new Date().getTimezoneOffset() * 60_000) / 86_400_000);
    commands.getHome(day, 0).then(home => {
      ideas = [...new Set(home.speed_dial.map(t => t.artist).filter(Boolean))].slice(0, 9);
    }, () => { /* Ideas are a bonus. */ });
    return () => void results.then(stop => stop());
  });
</script>

{#if !$soulseek}<p class="wait">Loading…</p>
{:else if !inside}<SoulseekSignIn />
{:else}
  {#if link === "Reconnecting"}<p class="banner" role="status">The connection to Soulseek was lost. Trying again…</p>
  {:else if link === "Elsewhere"}<p class="banner" role="status">Your account was signed in somewhere else, for example in SoulseekQt. <button onclick={() => commands.soulseekOpen()}>Sign in here</button></p>{/if}
  <form onsubmit={e => { e.preventDefault(); look(); }}>
    <div class="ask"><Icon name="search" /><input type="search" bind:value={text} placeholder="Artist, album or song" aria-label="Search Soulseek" maxlength="200" spellcheck="false" />
      {#if current && !current.done}<button type="button" onclick={() => commands.soulseekStopSearch()}>Stop</button>{:else}<button class="primary" disabled={!text.trim() || link !== "Online"}>Search</button>{/if}
    </div>
    <button type="button" class="gear" title="Soulseek settings" aria-label="Soulseek settings" onclick={() => options = true}><Icon name="settings" /></button>
  </form>

  {#if current || folders.length}
    <div class="tools">
      <SlidingTabs tabs={shapes} bind:value={shape} label="Show results as" />
      <select bind:value={$quality} aria-label="Quality">{#each qualities as [key, name]}<option value={key}>{name}</option>{/each}</select>
      <label><input type="checkbox" bind:checked={ready} />Ready to send</label>
      <small role="status">{#if current && !current.done}<span class="dot"></span>{/if}{count.toLocaleString()} {shape === "songs" ? count === 1 ? "song" : "songs" : count === 1 ? "folder" : "folders"}{current && !current.done ? " so far" : ""}</small>
    </div>
    <!-- svelte-ignore a11y_no_noninteractive_tabindex (Keyboard users need to scroll the results.) -->
    <div class="results" role="region" aria-label="Results" tabindex="0" bind:this={list} onpointermove={() => reading = true} onpointerleave={() => { reading = false; if (fresh && !opened && !list?.scrollTop) show(); }}>
      {#if more > 0}<button class="fresh" onclick={show}><Icon name="up" />Show {more.toLocaleString()} more</button>{/if}
      {#if !count}
        <p>{current && !current.done ? "Asking around…" : folders.length ? "Nothing fits these filters." : "Nobody who is online shares this. Try fewer words, or only the artist."}</p>
      {:else if shape === "albums"}
        {#each albums.slice(0, shown) as folder (key(folder))}
          <SoulseekFolder {folder} {taken} open={opened === key(folder)} toggle={() => opened = opened === key(folder) ? undefined : key(folder)} />
        {/each}
      {:else}
        {#each tracks.slice(0, shown) as { folder, file } (key(folder) + file.name)}
          {@const now = taken.get(key(folder) + file.name)?.state}
          <div class="song">
            <span><strong title={file.name}>{plain(file.name)}</strong><small>{[folder.parent, title(folder.name)].filter(Boolean).join(" · ")}</small></span>
            <small class="sound" class:best={file.lossless}>{sound([file])}</small>
            <small class="time">{file.seconds ? time(file.seconds * 1000) : ""}</small>
            <small class="size">{size(file.size)}</small>
            <button disabled={!!now && now !== "Failed"} title={now && now !== "Failed" ? "Already in your downloads" : `Download from ${folder.user}`} aria-label="Download {plain(file.name)}" onclick={() => download(folder, [file])}><Icon name={now && now !== "Failed" ? "check" : "import"} /></button>
          </div>
        {/each}
      {/if}
      {#if count > shown}<button class="rest" onclick={() => shown += STEP}>Show more</button>{/if}
    </div>
  {:else}
    <div class="start">
      <h2>What are you missing?</h2>
      <p>Search for an artist, an album or a song. What you download lands in your library by itself. Only download music you’re allowed to have.</p>
      {#if ideas.length}
        <h3>More from artists you play</h3>
        <div class="ideas">{#each ideas as name (name)}<button disabled={link !== "Online"} onclick={() => look(name)}>{name}</button>{/each}</div>
      {/if}
    </div>
  {/if}
  <SoulseekDownloads />
{/if}
{#if options}<SoulseekOptions closed={() => options = false} />{/if}

<style>
  p { margin: 0; }
  form { display: flex; align-items: center; gap: 8px; margin-top: 18px; }
  .ask { position: relative; display: flex; align-items: center; flex: 1; min-width: 0; }
  .ask > :global(svg) { position: absolute; left: 17px; color: var(--muted); pointer-events: none; }
  .ask input { width: 100%; padding: 15px 112px 15px 46px; border-radius: 99px; font-size: 16px; }
  .ask input::-webkit-search-cancel-button { display: none; }
  .ask button { position: absolute; right: 6px; }
  .ask button:not(.primary) { border-radius: 99px; padding: 11px 20px; background: var(--raised); color: var(--text); }
  .gear { padding: 13px; border-radius: 50%; }
  .tools { display: flex; align-items: center; flex-wrap: wrap; gap: 8px 14px; margin: 14px 0 8px; }
  .tools label { display: flex; align-items: center; gap: 8px; font-size: 14px; color: var(--muted); }
  .tools label input { margin: 0; }
  .tools small { display: flex; align-items: center; gap: 9px; margin-left: auto; }
  small { font-size: 13px; color: var(--muted); font-variant-numeric: tabular-nums; }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: var(--live); animation: dot 1s ease-in-out infinite alternate; }
  @keyframes dot { to { opacity: .25; } }
  @media(prefers-reduced-motion: reduce) { .dot { animation: none; } }
  .results { flex: 1; min-height: 0; overflow: auto; margin: 0 -8px; padding: 0 8px 16px; container-type: inline-size; }
  .results > p { padding: 14px 4px; }
  .fresh { position: sticky; top: 6px; z-index: 2; display: flex; margin: 0 auto -38px; border-radius: 99px; padding: 9px 16px; background: var(--text); color: var(--bg); box-shadow: 0 8px 24px var(--shadow); }
  .fresh:hover:enabled { background: color-mix(in oklab, var(--text) 86%, var(--bg)); color: var(--bg); }
  .song { display: grid; grid-template-columns: minmax(0, 1fr) auto 48px 62px auto; align-items: center; gap: 14px; padding: 6px 6px 6px 12px; border-bottom: 1px solid var(--line); border-radius: 10px; }
  .song:hover { background: color-mix(in oklab, var(--raised) 55%, transparent); }
  .song span { min-width: 0; }
  .song strong, .song span small { display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .song strong { font-weight: 600; }
  .song button { padding: 10px; border-radius: 50%; color: var(--text); }
  .sound { font-weight: 640; }
  .best { color: var(--live); }
  .time, .size { text-align: right; }
  .rest { display: flex; margin: 12px auto 0; color: var(--link); }
  .start { flex: 1; min-height: 0; overflow: auto; padding: 44px 4px 24px; }
  .start p { margin: 10px 0 0; max-width: 560px; }
  .start h3 { margin: 34px 0 12px; font-size: 16px; }
  .ideas { display: flex; flex-wrap: wrap; gap: 8px; max-width: 760px; }
  .ideas button { padding: 11px 18px; border-radius: 99px; border: 1px solid var(--line); background: linear-gradient(var(--panel)); color: var(--text); font-weight: 600; }
  .ideas button:hover:enabled { background: var(--raised); border-color: var(--muted); }
  .banner { display: flex; align-items: center; flex-wrap: wrap; gap: 4px 8px; margin: 14px 0 -4px; font-size: 14px; color: var(--warn); }
  .banner button { color: var(--link); padding: 4px 8px; }
  @container (max-width: 620px) { .song { grid-template-columns: minmax(0, 1fr) auto auto; gap: 8px; } .time, .size { display: none; } }
</style>
