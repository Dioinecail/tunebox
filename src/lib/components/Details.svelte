<script lang="ts">
  import { commands, type TrackDetail_Serialize as Detail } from "../bindings";
  import { dialog } from "../desk";
  import { time } from "../play";
  import GroupLink from "./GroupLink.svelte";
  import Icon from "./Icon.svelte";
  import Sheet from "./Sheet.svelte";

  let { id, closed }: { id: number; closed: () => void } = $props();
  let sheet: Sheet;
  let detail = $state.raw<Detail | null>();
  $effect(() => { commands.getTrackDetail(id).then(found => detail = found, () => detail = null); });
  const day = (seconds: number | null) => new Date((seconds ?? 0) * 1000).toLocaleString();
</script>

<Sheet bind:this={sheet} {closed} title={detail?.track.title ?? "Song details"}>
  {#if detail}
    {@const { track } = detail}
    {#if track.missing}<p class="warn">This file is missing.</p>{/if}
    {#if track.tag_error}<p class="warn">Couldn’t read tags: {track.tag_error}</p>{/if}
    <dl>
      <dt>Artist</dt><dd><GroupLink name={track.artist} close={() => sheet.shut()} /></dd>
      <dt>Album</dt><dd>{#if track.album}<GroupLink name={track.album} kind="Album" close={() => sheet.shut()} />{:else}—{/if}</dd>
      <dt>Album artist</dt><dd>{detail.album_artist || "—"}</dd>
      <dt>Track / disc</dt><dd>{detail.track_no ?? "—"} / {detail.disc_no ?? "—"}</dd>
      <dt>Genre</dt><dd>{detail.genre || "—"}</dd>
      <dt>Release year</dt><dd>{detail.year ?? "—"}</dd>
      <dt>Custom tags</dt><dd>{track.custom_tags.split("\n").join(" · ") || "—"}</dd>
      <dt>Duration</dt><dd>{time(track.duration_ms)}</dd>
      <dt>Added</dt><dd>{day(detail.date_added)}</dd>
      <dt>Modified</dt><dd>{day(detail.modified)}</dd>
      <dt>Size</dt><dd>{detail.size?.toLocaleString()} bytes</dd>
      <dt>File</dt><dd>{detail.path}</dd>
    </dl>
  {:else}
    <p>{detail === null ? "Couldn’t load this song." : "Loading…"}</p>
  {/if}
  {#snippet footer()}
    <button disabled={!detail || detail.track.missing} onclick={() => dialog.set({ at: "edit", ids: [id] })}><Icon name="edit" />Edit file tags</button>
  {/snippet}
</Sheet>

<style>
  dl { display: grid; grid-template-columns: 105px minmax(0,1fr); gap: 12px; margin: 0; font-size: 14px; }
  dt { color: var(--muted); }
  dd { margin: 0; }
  .warn { color: var(--warn); margin-top: 0; }
</style>
