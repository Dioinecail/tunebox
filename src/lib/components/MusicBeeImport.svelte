<script lang="ts">
  import { onMount } from "svelte";
  import { commands, type MusicBeePlaylist } from "../bindings";
  import { changed, places, say } from "../desk";
  import { songs } from "../play";
  import { loadPlaylists } from "../stores/playlists";
  import Icon from "./Icon.svelte";
  import Sheet from "./Sheet.svelte";

  let { closed }: { closed: () => void } = $props();
  let sheet: Sheet;
  let folder = $state("");
  let lists = $state.raw<MusicBeePlaylist[]>();
  let ticked = $state<string[]>([]);
  let busy = $state(false);
  let error = $state("");
  let failed = $state.raw<string[]>([]);
  let ready = $derived(lists?.filter(l => !l.automatic && l.songs) ?? []);
  let automatic = $derived(lists?.filter(l => l.automatic) ?? []);

  async function load(choose: boolean) {
    error = "";
    try {
      const found = await commands.musicbeePlaylists(choose);
      if (!found) { lists ??= []; return; }
      folder = found.folder;
      lists = found.playlists;
      ticked = found.playlists.filter(l => !l.automatic && l.songs && !l.exists).map(l => l.path);
    } catch { error = "Couldn’t read this folder. Choose the one with MusicBee’s playlists."; lists ??= []; }
  }
  onMount(() => { void load(false); });

  async function run() {
    busy = true;
    error = "";
    try {
      const done = await commands.importPlaylists(ticked);
      await loadPlaylists();
      changed();
      failed = done.failed;
      if (failed.length) { ticked = []; return; }
      sheet.shut();
      const [first] = done.imported;
      say(`${done.imported.length} ${done.imported.length === 1 ? "playlist" : "playlists"} imported`, { label: "Open", run: () => places.playlist(done.imported.length === 1 ? first : 0) });
    } catch (e) {
      error = e === "ScanBusy" ? "Wait for the library update to finish, then try again." : "Couldn’t import the playlists. Try again.";
    } finally { busy = false; }
  }
  const file = (path: string) => path.split(/[\\/]/).pop();
</script>

<Sheet bind:this={sheet} {closed} width={620} locked={busy} title="Import from MusicBee" note="Copies the playlists into Soulgem. MusicBee keeps its own.">
  {#if !lists}<p class="wait">Looking for MusicBee’s playlists…</p>
  {:else}
    <div class="folder"><Icon name="folder" /><span title={folder}>{folder || "MusicBee’s playlist folder wasn’t found"}</span><button disabled={busy} onclick={() => load(true)}>{folder ? "Change…" : "Choose folder…"}</button></div>
    {#if ready.length}
      <div class="all">
        <button onclick={() => ticked = ticked.length === ready.length ? [] : ready.map(l => l.path)}>{ticked.length === ready.length ? "Select none" : "Select all"}</button>
      </div>
      {#each ready as list (list.path)}
        <label>
          <input type="checkbox" disabled={busy} value={list.path} bind:group={ticked} />
          <span>{list.name}{#if list.exists}<em>A playlist with this name is already here, so this adds a second one.</em>{/if}</span>
          <small>{songs(list.songs)}{#if list.found < list.songs}<br />{list.songs - list.found} not found on this computer{/if}</small>
        </label>
      {/each}
    {:else if folder}<p>There are no playlists with songs in this folder.</p>
    {:else}<p>In MusicBee it is usually called Playlists and sits beside the library file, for example in Music\MusicBee.</p>{/if}
    {#if automatic.length}
      <div class="automatic">
        <strong>{automatic.length} automatic {automatic.length === 1 ? "playlist" : "playlists"} can’t be copied</strong>
        <p>{automatic.map(l => l.name).join(", ")}. MusicBee fills {automatic.length === 1 ? "it" : "these"} by rules instead of storing songs. To bring one over, export it in MusicBee as an M3U file and import that.</p>
      </div>
    {/if}
  {/if}
  {#if failed.length}<p class="error" role="alert">The others were imported. These couldn’t be read: {failed.map(file).join(", ")}</p>{/if}
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  {#snippet footer()}
    <button disabled={busy} onclick={() => sheet.shut()}>{failed.length ? "Close" : "Cancel"}</button>
    <button class="primary" disabled={busy || !ticked.length} onclick={run}>{busy ? "Importing…" : ticked.length ? `Import ${ticked.length} ${ticked.length === 1 ? "playlist" : "playlists"}` : "Import"}</button>
  {/snippet}
</Sheet>

<style>
  .folder { display: flex; align-items: center; gap: 10px; padding: 4px 4px 4px 14px; border: 1px solid var(--line); border-radius: 12px; background: var(--field); font-size: 14px; }
  .folder span { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .folder button, .all button { color: var(--link); }
  .all { display: flex; justify-content: end; margin: 6px 0 2px; }
  label { display: flex; align-items: center; gap: 13px; padding: 10px 6px; border-top: 1px solid var(--line); }
  label input { margin: 0; }
  label span { flex: 1; min-width: 0; overflow-wrap: anywhere; font-weight: 560; }
  em { display: block; font-style: normal; font-size: 13px; font-weight: 480; color: var(--warn); }
  small { color: var(--muted); font-size: 13px; text-align: right; }
  .automatic { margin-top: 16px; padding: 14px 18px; border-radius: 14px; background: var(--raised); font-size: 14px; }
  .automatic p { margin: 4px 0 0; }
  p { font-size: 14px; }
  .error { color: var(--warn); }
</style>
