<script lang="ts">
  import type { AlbumRow_Serialize as AlbumRow } from "../bindings";
  import { halo } from "../motion";
  import { openMenu } from "../menu";
  import { album, playGroup } from "../play";
  import AlbumDrawer from "./AlbumDrawer.svelte";
  import CollectionTile from "./CollectionTile.svelte";

  // A short list of albums that open in place, like the ones on the wall.
  let { title, albums, revision, page, credits = false }: {
    title: string; albums: AlbumRow[]; revision: number; page: (album: AlbumRow) => void;
    /** Show who made each album instead of its year. */
    credits?: boolean;
  } = $props();
  const GAP = 20;
  let width = $state(0);
  let opened = $state<string>();
  let everything = $state(false);
  let columns = $derived(Math.max(2, Math.floor((width + GAP) / (158 + GAP))));
  let side = $derived((width - GAP * (columns - 1)) / columns);
  let fits = $derived(columns * 2);
  let shown = $derived(everything ? albums : albums.slice(0, fits));
  let index = $derived(opened === undefined ? -1 : shown.findIndex(a => a.name === opened));
  // The drawer goes below the row its album is in.
  let below = $derived(index < 0 ? -1 : Math.min(shown.length - 1, (Math.floor(index / columns) + 1) * columns - 1));
</script>

<svelte:window onkeydown={e => { if (e.key === "Escape" && opened !== undefined && !document.querySelector("dialog[open], :popover-open")) opened = undefined; }} />

<section aria-label={title}>
  <header><h2>{title}</h2>{#if albums.length > fits}<button aria-expanded={everything} onclick={() => { everything = !everything; opened = undefined; }}>{everything ? "Show fewer" : `Show all ${albums.length}`}</button>{/if}</header>
  <div class="grid" bind:clientWidth={width} use:halo style:grid-template-columns="repeat({columns}, minmax(0, 1fr))">
    {#if width}
      {#each shown as row, i (row.name)}
        <CollectionTile name={row.name || "Unknown Album"} artists={credits ? row.artists : undefined} detail={credits ? undefined : [row.year, `${row.songs} ${row.songs === 1 ? "song" : "songs"}`].filter(Boolean).join(" · ")}
          count={row.songs} cover={row.cover_id} kind="Album" expanded={opened === row.name} open={() => opened = opened === row.name ? undefined : row.name}
          play={() => playGroup(album(row.name))} menu={e => openMenu(e, { kind: "group", group: album(row.name, row.artists), cover: row.cover_id, count: row.songs })} />
        {#if i === below}
          {@const row = shown[index]}
          {#key row.name}
            <div class="drawer"><AlbumDrawer {row} {width} notch={(index % columns) * (side + GAP) + side / 2} {revision} close={() => opened = undefined} page={() => page(row)} /></div>
          {/key}
        {/if}
      {/each}
    {/if}
  </div>
</section>

<style>
  header { display: flex; align-items: center; gap: 14px; min-height: 38px; margin-bottom: 14px; }
  header button { padding: 7px 14px; border-radius: 99px; border: 1px solid var(--line); color: var(--text); }
  .grid { display: grid; gap: 24px 20px; min-height: 60px; }
  .drawer { grid-column: 1 / -1; min-width: 0; }
</style>
