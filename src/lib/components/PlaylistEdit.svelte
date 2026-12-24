<script lang="ts">
  import { untrack } from "svelte";
  import { commands } from "../bindings";
  import { changed, places } from "../desk";
  import { loadPlaylists, openPlaylist } from "../stores/playlists";
  import Sheet from "./Sheet.svelte";

  let { mode, id, name, closed }: { mode: "rename" | "delete"; id: number; name: string; closed: () => void } = $props();
  let sheet: Sheet;
  let next = $state(untrack(() => name));
  let busy = $state(false);
  let error = $state("");

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    busy = true;
    try {
      if (mode === "delete") await commands.deletePlaylist(id);
      else await commands.renamePlaylist(id, next);
      if (mode === "delete" && $openPlaylist === id) openPlaylist.set(0);
      await loadPlaylists();
      changed();
      sheet.shut();
    } catch (e) {
      error = e === "PlaylistName" ? "Choose a different name." : "Couldn’t change the playlist. Try again.";
    } finally { busy = false; }
  }
</script>

<Sheet bind:this={sheet} {closed} title={mode === "delete" ? `Delete “${name}”?` : "Rename playlist"}>
  <form id="playlist-edit" onsubmit={submit}>
    {#if mode === "delete"}<p>The audio files stay on disk.</p>
    {:else}
      <!-- svelte-ignore a11y_autofocus (The dialog was opened to type a name.) -->
      <input type="text" autofocus aria-label="Playlist name" maxlength="100" bind:value={next} onfocus={e => e.currentTarget.select()} />
    {/if}
    {#if error}<p class="error" role="alert">{error}</p>{/if}
  </form>
  {#snippet footer()}
    <button onclick={() => sheet.shut()}>Cancel</button>
    <button class="primary" form="playlist-edit" disabled={busy || (mode === "rename" && !next.trim())}>{mode === "delete" ? "Delete" : "Rename"}</button>
  {/snippet}
</Sheet>

<style>
  input { width: 100%; }
  p { margin: 0; }
  .error { margin-top: 10px; color: var(--warn); }
</style>
