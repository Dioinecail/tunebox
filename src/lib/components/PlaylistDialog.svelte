<script lang="ts">
  import { commands, type Playlist } from "../bindings";
  import Icon from "./Icon.svelte";

  let { saved }: { saved: (id: number, name: string) => void } = $props();
  let dialog: HTMLDialogElement;
  let tracks = $state.raw<number[]>([]);
  let lists = $state.raw<Playlist[]>([]);
  let name = $state("");
  let busy = $state(false);
  let error = $state("");

  export async function open(ids: number[]) {
    tracks = ids;
    name = error = "";
    lists = [];
    dialog.showModal();
    if (ids.length) {
      try { lists = await commands.getPlaylists(); }
      catch { error = "Couldn’t load playlists."; }
    }
  }

  async function save(list?: Playlist) {
    if (busy) return;
    busy = true;
    try {
      if (list) await commands.addTracksToPlaylist(list.id, tracks);
      const id = list?.id ?? await commands.createPlaylist(name, tracks);
      dialog.close();
      saved(id, list?.name ?? name.trim());
    } catch (e) {
      error = e === "PlaylistName" ? "Choose a different playlist name." : "Couldn’t save the playlist.";
    } finally { busy = false; }
  }
</script>

<dialog bind:this={dialog} aria-label="Playlist destination">
  <button class="close" aria-label="Cancel" onclick={() => dialog.close()}><Icon name="close" /></button>
  <h2>{tracks.length ? `Add ${tracks.length} ${tracks.length === 1 ? "song" : "songs"} to playlist` : "New playlist"}</h2>
  <form onsubmit={e => { e.preventDefault(); void save(); }}>
    <input placeholder="New playlist name" aria-label="New playlist name" maxlength="100" bind:value={name} />
    <button class="primary" disabled={busy || !name.trim()}>{tracks.length ? "Create and add" : "Create"}</button>
  </form>
  {#if error}<p role="alert">{error}</p>{/if}
  {#each lists as list (list.id)}
    <button class="destination" disabled={busy} onclick={() => save(list)}>
      <Icon name="playlists" />{list.name}<small>{list.count}</small>
    </button>
  {/each}
</dialog>

<style>
  form { display: flex; gap: 10px; margin: 20px 0; flex-wrap: wrap; }
  input { flex: 1; min-width: 120px; color: inherit; font: inherit; background: var(--main); border: 1px solid var(--border); border-radius: 8px; padding: 10px; }
  .destination { width: 100%; justify-content: start; text-align: left; }
  small { margin-left: auto; }
  p { color: var(--error); }
</style>
