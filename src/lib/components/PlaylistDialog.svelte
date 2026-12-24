<script lang="ts">
  import { onMount } from "svelte";
  import { commands, type Playlist } from "../bindings";
  import { changed, places, say } from "../desk";
  import { songs } from "../play";
  import { loadPlaylists, playlists } from "../stores/playlists";
  import Cover from "./Cover.svelte";
  import Sheet from "./Sheet.svelte";

  let { ids, done, closed }: { ids: number[]; done?: () => void; closed: () => void } = $props();
  let sheet: Sheet;
  let name = $state("");
  let busy = $state(false);
  let error = $state("");
  onMount(() => { loadPlaylists().catch(() => error = "Couldn’t load playlists."); });

  async function save(list?: Playlist) {
    if (busy) return;
    busy = true;
    try {
      if (list) await commands.addTracksToPlaylist(list.id, ids);
      const id = list?.id ?? await commands.createPlaylist(name, ids);
      sheet.shut();
      await loadPlaylists();
      changed();
      done?.();
      if (!ids.length) places.playlist(id);
      else say(`${songs(ids.length)} added to ${list?.name ?? name.trim()}`, { label: "Open", run: () => places.playlist(id) });
    } catch (e) {
      error = e === "PlaylistName" ? "Choose a different playlist name." : "Couldn’t save the playlist.";
    } finally { busy = false; }
  }
</script>

<Sheet bind:this={sheet} {closed} title={ids.length ? `Add ${songs(ids.length)} to a playlist` : "New playlist"}>
  <form onsubmit={e => { e.preventDefault(); void save(); }}>
    <!-- svelte-ignore a11y_autofocus (The dialog was opened to type a name.) -->
    <input type="text" autofocus placeholder="New playlist name" aria-label="New playlist name" maxlength="100" bind:value={name} />
    <button class="primary" disabled={busy || !name.trim()}>{ids.length ? "Create and add" : "Create"}</button>
  </form>
  {#if error}<p role="alert">{error}</p>{/if}
  {#if ids.length}
    {#each $playlists as list (list.id)}
      <button class="destination" disabled={busy} onclick={() => save(list)}>
        <Cover id={list.cover_id ?? undefined} size={34} fallback="playlists" /><span>{list.name}</span><small>{songs(list.count)}</small>
      </button>
    {/each}
  {/if}
</Sheet>

<style>
  form { display: flex; gap: 10px; margin: 4px 0 16px; flex-wrap: wrap; }
  input { flex: 1; min-width: 120px; }
  .destination { width: 100%; justify-content: start; gap: 12px; padding: 7px 10px; color: var(--text); }
  span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  small { margin-left: auto; flex: none; color: var(--muted); }
  p { color: var(--warn); }
</style>
