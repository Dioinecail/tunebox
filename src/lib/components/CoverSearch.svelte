<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { commands, type CoverPreview, type Release_Serialize as Release } from "../bindings";
  import { catalogs, preview } from "../previews";
  import Icon from "./Icon.svelte";
  import RemoteCover from "./RemoteCover.svelte";

  let { album, artist, count, choose }: { album: string; artist: string; count: number; choose: (cover: CoverPreview) => void } = $props();
  let name = $state(untrack(() => album));
  let by = $state(untrack(() => artist));
  let releases = $state.raw<Release[]>();
  let failed = $state.raw<string[]>([]);
  let gone = $state<string[]>([]);
  let busy = $state(false);
  let getting = $state("");
  let error = $state("");
  const key = (r: Release) => `${r.source}:${r.id}`;
  let shown = $derived(releases?.filter(r => r.cover && r.thumb && !gone.includes(key(r))));

  async function search(event?: SubmitEvent) {
    event?.preventDefault();
    if (!name.trim() && !by.trim()) return;
    busy = true;
    error = "";
    gone = [];
    try {
      const found = await commands.findReleases(name, by, count);
      releases = found.releases;
      failed = found.failed.map(s => catalogs[s]);
    } catch { error = "Couldn’t search. Check your internet connection."; }
    finally { busy = false; }
  }
  onMount(() => { void search(); });

  async function pick(release: Release) {
    getting = key(release);
    error = "";
    try { choose(await preview(release.cover)); }
    catch { error = "Couldn’t download this cover. Try another one."; }
    finally { getting = ""; }
  }
</script>

<form onsubmit={search}>
  <label class="field">Album<input type="text" bind:value={name} /></label>
  <label class="field">Artist<input type="text" bind:value={by} /></label>
  <button class="primary" disabled={busy || !(name.trim() || by.trim())}><Icon name="search" />{busy ? "Searching…" : "Search"}</button>
</form>
{#if error}<p class="error" role="alert">{error}</p>{/if}
{#if shown?.length}
  <div class="results">
    {#each shown as release (key(release))}
      <button disabled={!!getting} class:getting={getting === key(release)} title="Use this cover" onclick={() => pick(release)}>
        <RemoteCover url={release.thumb} missing={() => gone.push(key(release))} />
        <strong>{release.title}</strong>
        <small>{[release.year, catalogs[release.source]].filter(Boolean).join(" · ")}</small>
      </button>
    {/each}
  </div>
{:else if releases && !busy}
  <p>{failed.length === 3 ? "None of the music catalogs answered. Check your internet connection." : "No covers found. Try fewer words, or leave out the artist."}</p>
{:else if busy}<p class="wait">Looking through MusicBrainz, iTunes and Deezer…</p>{/if}
<button class="web" onclick={() => commands.searchWeb(`${name} ${by} album cover`.trim())}><Icon name="web" />Search the web in your browser</button>

<style>
  form { display: grid; grid-template-columns: 1fr 1fr auto; align-items: end; gap: 10px; }
  .results { display: grid; grid-template-columns: repeat(auto-fill, minmax(112px, 1fr)); gap: 14px 12px; margin: 18px 0 10px; }
  .results button { display: block; padding: 0; text-align: left; border-radius: 12px; }
  .results button:hover:enabled { background: none; }
  .results button > :global(span) { transition: transform .4s var(--spring); }
  .results button:hover:enabled > :global(span) { transform: scale(1.04); }
  .getting { opacity: 1 !important; animation: pulse .7s ease-in-out infinite alternate; }
  strong, small { display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  strong { margin-top: 7px; color: var(--text); font-size: 13px; font-weight: 620; }
  small { font-size: 12px; font-weight: 480; }
  p { font-size: 14px; }
  .error { color: var(--warn); }
  .web { margin-left: -12px; color: var(--link); }
  @keyframes pulse { to { opacity: .55; } }
  @media(max-width: 640px) { form { grid-template-columns: 1fr; } }
</style>
