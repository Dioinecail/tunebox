<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { commands, type LyricsMatch_Serialize as Match, type TrackDetail_Serialize as Detail } from "../bindings";
  import { say } from "../desk";
  import { problems, values } from "../edits";
  import { keep, lookup, origins, plain, touched } from "../lyrics";
  import { time } from "../play";
  import Icon from "./Icon.svelte";
  import Sheet from "./Sheet.svelte";
  import SlidingTabs from "./SlidingTabs.svelte";

  let { id, write = false, closed }: { id: number; write?: boolean; closed: () => void } = $props();
  let sheet: Sheet;
  let song = $state.raw<Detail | null>();
  let mode = $state<"search" | "write">(untrack(() => write ? "write" : "search"));
  let title = $state("");
  let artist = $state("");
  let album = $state("");
  let words = $state("");
  let synced = $state(false);
  let close = $state(false);
  let found = $state.raw<Match[]>();
  let chosen = $state<number>();
  let busy = $state(false);
  let error = $state("");
  let text = $state("");
  let before = $state("");
  let origin = $state<keyof typeof origins>();
  let inside = $state(false);

  let length = $derived(song?.track.duration_ms ? song.track.duration_ms / 1000 : undefined);
  const off = (match: Match) => match.duration && length ? match.duration - length : undefined;
  let shown = $derived(found?.filter(m => (!synced || m.synced) && (!close || Math.abs(off(m) ?? 99) <= 3)));
  let picked = $derived(shown?.find(m => m.id === chosen) ?? shown?.[0]);

  onMount(async () => {
    try {
      song = await commands.getTrackDetail(id);
      if (!song) return;
      ({ title, artist } = values(song));
      // Names of editions hide most of the results.
      title = title.replace(/\s*[([][^)\]]*\b(?:mix|remaster(?:ed)?|version|live|edit|mono|stereo|feat|ft)\b[^)\]]*[)\]]/gi, "") || title;
      const current = await commands.getLyrics(id, false);
      text = before = current?.text ?? "";
      origin = current?.origin;
      // Opening the search is asking for one, unless lookups are switched off.
      if (mode === "search" && $lookup === "on") await search();
    } catch { error = "Couldn’t load this song. Close and try again."; }
  });
  async function search(event?: SubmitEvent) {
    event?.preventDefault();
    busy = true;
    error = "";
    chosen = undefined;
    try { found = await commands.searchLyrics(title, artist, album, words); }
    catch { error = "Couldn’t reach LRCLIB. Check your internet connection."; }
    finally { busy = false; }
  }
  async function save(next: string | null) {
    busy = true;
    error = "";
    try {
      await keep(id, next);
      if (next && inside) {
        const problem = await commands.embedLyrics(id, next);
        touched();
        if (problem) { error = `Kept in Soulgem, but not in the song file. ${problems[problem]}`; return; }
      }
      sheet.shut();
      say(next === null ? "Lyrics removed" : "Lyrics saved");
    } catch (e) {
      error = e === "ScanBusy" ? "Wait for the library update to finish, then try again." : "Couldn’t save the lyrics. Try again.";
    } finally { busy = false; }
  }
  function difference(match: Match) {
    const by = off(match);
    if (by === undefined) return "";
    return Math.abs(by) < 1.5 ? "Same length" : `${Math.round(Math.abs(by))} s ${by > 0 ? "longer" : "shorter"}`;
  }
</script>

<Sheet bind:this={sheet} {closed} width={900} title={song ? `Lyrics for ${song.track.title}` : "Lyrics"}>
  <div class="mode">
    <SlidingTabs tabs={[["search", "Search"], ["write", "Write or paste"]]} bind:value={mode} label="Lyrics" />
    <button onclick={() => commands.searchWeb(`${title} ${artist} lyrics`)}><Icon name="web" />Search the web in your browser</button>
  </div>
  {#if mode === "search"}
    <form onsubmit={search}>
      <label class="field">Title<input type="text" bind:value={title} /></label>
      <label class="field">Artist<input type="text" bind:value={artist} /></label>
      <label class="field">Album<input type="text" placeholder="Any" bind:value={album} /></label>
      <label class="field">Any words<input type="text" placeholder="A line you remember, another spelling…" bind:value={words} /></label>
      <button class="primary" disabled={busy || !(title.trim() || words.trim())}><Icon name="search" />{busy ? "Searching…" : "Search"}</button>
    </form>
    <div class="filters">
      <label><input type="checkbox" bind:checked={synced} />Only lyrics that follow the song</label>
      <label><input type="checkbox" disabled={!length} bind:checked={close} />Only the same length{length ? ` (${time(length * 1000)})` : ""}</label>
    </div>
    {#if shown?.length && picked}
      <div class="results">
        <div class="matches" role="listbox" aria-label="Lyrics found">
          {#each shown as match (match.id)}
            <button role="option" aria-selected={match.id === picked.id} onclick={() => chosen = match.id}>
              <strong>{match.title}</strong>
              <small>{[match.artist, match.album].filter(Boolean).join(" · ")}</small>
              <small>{[match.instrumental ? "Instrumental" : match.synced ? "Follows the song" : "Text only", match.duration && time(match.duration * 1000), difference(match)].filter(Boolean).join(" · ")}</small>
            </button>
          {/each}
        </div>
        <pre>{picked.instrumental ? "Marked as instrumental." : plain(picked.text)}</pre>
      </div>
    {:else if found && !busy}
      <p>{found.length ? "None of the results fit these filters." : "Nothing found on LRCLIB. Leave out the album, or try other words."}</p>
    {:else if busy}<p class="wait">Searching LRCLIB…</p>{/if}
  {:else}
    <textarea rows="15" aria-label="Lyrics" placeholder="Type or paste the words here. Lines that start with a time, like [01:23.45], follow the song." bind:value={text}></textarea>
    <p class="hint">{origin && text === before ? `${origins[origin]}. ` : ""}{text.trim() ? "" : "Leave it empty and save to mark the song as instrumental."}</p>
  {/if}
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  {#snippet footer()}
    <label class="inside"><input type="checkbox" disabled={!song || song.track.missing} bind:checked={inside} />Also save in the song file</label>
    {#if origin === "Chosen"}<button disabled={busy} onclick={() => save(null)}>Remove your lyrics</button>{/if}
    <button onclick={() => sheet.shut()}>Cancel</button>
    {#if mode === "search"}<button class="primary" disabled={busy || !picked} onclick={() => save(picked!.instrumental ? "" : picked!.text)}>Use these lyrics</button>
    {:else}<button class="primary" disabled={busy || !song || (text === before && !inside)} onclick={() => save(text)}>Save</button>{/if}
  {/snippet}
</Sheet>

<style>
  .mode { display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 8px; margin-bottom: 18px; }
  .mode > button { color: var(--link); }
  form { display: grid; grid-template-columns: 1fr 1fr 1fr 1.3fr auto; align-items: end; gap: 10px; }
  .filters { display: flex; flex-wrap: wrap; gap: 8px 22px; margin: 14px 0; font-size: 14px; }
  .filters label, .inside { display: flex; align-items: center; gap: 8px; }
  .filters input, .inside input { margin: 0; }
  .inside { margin-right: auto; }
  .results { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1.1fr); gap: 16px; height: 340px; }
  .matches { overflow: auto; }
  .matches button { display: block; width: 100%; padding: 10px 12px; text-align: left; border-radius: 12px; }
  .matches [aria-selected=true] { background: color-mix(in srgb, var(--primary) 16%, transparent); }
  strong, small { display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  strong { color: var(--text); font-weight: 640; }
  small { font-size: 13px; font-weight: 480; color: var(--muted); }
  pre { margin: 0; padding: 16px 18px; overflow: auto; border-radius: 14px; background: var(--field); border: 1px solid var(--line); font: 500 14px/1.7 var(--font); white-space: pre-wrap; overflow-wrap: anywhere; }
  p { font-size: 14px; }
  .hint { margin: 8px 0 0; min-height: 1.5em; }
  .error { color: var(--warn); }
  @media(max-width: 760px) { form { grid-template-columns: 1fr 1fr; } .results { grid-template-columns: 1fr; height: auto; } .matches, pre { max-height: 220px; } }
</style>
