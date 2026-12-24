<script module lang="ts">
  // The first page of each list, shown while a fresh copy loads.
  const latest = new Map<string, GroupRow[]>();
</script>

<script lang="ts">
  import { commands, type Category, type Group, type GroupRow } from "../bindings";
  import Artists from "./Artists.svelte";
  import Icon from "./Icon.svelte";
  import Cover from "./Cover.svelte";
  import { untrack } from "svelte";
  import ViewToggle, { gridPreference } from "./ViewToggle.svelte";
  import CollectionTile from "./CollectionTile.svelte";
  import { openMenu } from "../menu";
  import { halo } from "../motion";
  import { playGroup, songs as amount } from "../play";

  let { kind, revision, choose, layout }: {
    kind: Category; revision: number; choose: (group: Group) => void;
    layout?: ReturnType<typeof gridPreference>;
  } = $props();
  let search = $state("");
  const tiles = untrack(() => layout ?? gridPreference(`groups:${kind}`, kind === "Artist" ? "grid" : "list"));
  let query = $state("");
  let offset = $state(0);
  let descending = $state(untrack(() => localStorage.getItem(`groups:${kind}`) === "desc"));
  const first = untrack(() => latest.get(`${kind}:${descending}`));
  let rows = $state.raw<GroupRow[]>(first ?? []);
  let loading = $state(!first);
  let failed = $state(false);
  let retry = $state(0);
  let list: HTMLDivElement;
  $effect(() => {
    const value = search.trim();
    if (value === query) return;
    const timer = setTimeout(() => { query = value; offset = 0; }, 180);
    return () => clearTimeout(timer);
  });
  $effect(() => {
    void revision;
    void retry;
    let live = true;
    failed = false;
    const key = query || offset ? "" : `${kind}:${descending}`;
    commands.getGroups(kind, query, descending, offset).then(page => {
      if (!live) return;
      if (key) latest.set(key, page);
      rows = page;
      loading = false;
    }).catch(() => { if (live) failed = true; });
    return () => { live = false; };
  });
  $effect(() => { void offset; void descending; void query; list.scrollTop = 0; });
</script>

<div class="tools">
  <input type="search" placeholder="Find {kind.toLowerCase()}s by song or tag" aria-label="Search {kind.toLowerCase()}s" bind:value={search} />
  <button aria-label="Sort {kind.toLowerCase()}s" onclick={() => {
    descending = !descending;
    localStorage.setItem(`groups:${kind}`, descending ? "desc" : "asc");
    offset = 0;
  }}>{descending ? "Z–A" : "A–Z"}<Icon name={descending ? "down" : "up"} /></button>
  <ViewToggle layout={tiles} />
</div>
<div class="items" class:tiles={$tiles} bind:this={list} use:halo>
  {#if failed}
    <p>Couldn’t load this view. <button onclick={() => retry++}>Retry</button></p>
  {:else if loading}
    <p class="wait">Loading…</p>
  {:else}
    {#each rows.slice(0,100) as {group, songs, cover_id}}
      {#if $tiles}
        <CollectionTile name={group.name || `Unknown ${kind}`} artists={group.artists}
          count={songs} cover={cover_id} {kind} open={() => choose(group)}
          play={kind === "Genre" ? undefined : () => playGroup(group)}
          menu={e => openMenu(e, { kind: "group", group, cover: cover_id, count: songs })} />
      {:else}
        <div class="item" role="group" oncontextmenu={e => openMenu(e, { kind: "group", group, cover: cover_id, count: songs })}>
          <button class="open" aria-label="Open {group.name || `Unknown ${kind}`} · {amount(songs)}" onclick={() => choose(group)}></button>
          {#if kind === "Album"}
            <button class="art" aria-label="Play {group.name || "Unknown Album"}" title="Play {group.name || "Unknown Album"}" onclick={() => playGroup(group)}>
              <Cover id={cover_id} size={46} /><i><Icon name="play" /></i>
            </button>
          {:else}<Icon name={kind} />{/if}
          <span>{group.name || `Unknown ${kind}`}{#if group.artists?.length}<small><Artists names={group.artists} /></small>{/if}</span>
          <small>{amount(songs)}</small>
          <button class="more" title="Actions" aria-label="Actions for {group.name || `Unknown ${kind}`}" onclick={e => openMenu(e, { kind: "group", group, cover: cover_id, count: songs })}><Icon name="more" /></button>
        </div>
      {/if}
    {:else}<p>No {kind.toLowerCase()}s found.</p>{/each}
  {/if}
</div>
{#if offset || rows.length > 100}
  <div class="pages">
    <button disabled={!offset || loading} onclick={() => offset -= 100}>Previous page</button>
    {offset / 100 + 1}
    <button disabled={rows.length <= 100 || loading} onclick={() => offset += 100}>Next page</button>
  </div>
{/if}

<style>
  .tools, .pages { display: flex; align-items: center; gap: 12px; margin: 14px 0; }
  input { min-width: 0; width: 300px; margin-right: auto; }
  .items { flex: 1; overflow: auto; }
  .tiles { display: grid; align-content: start; grid-template-columns: repeat(auto-fill,minmax(min(150px,100%),1fr)); gap: 24px 20px; padding-top: 8px; }
  .tiles p { grid-column: 1/-1; }
  .tools button { flex: none; }
  .item { position: relative; display: flex; align-items: center; gap: 16px; padding: 14px; border-bottom: 1px solid var(--line); border-radius: 10px; color: var(--link); transition: background-color .18s; }
  .item:hover { background: var(--raised); }
  .open { position: absolute; inset: 0; padding: 0; }
  .open:hover:enabled { background: none; }
  .more { position: relative; padding: 8px; margin: -8px 0; }
  .open:active:enabled { transform: none; }
  .art { position: relative; padding: 0; }
  .art i { position: absolute; inset: 0; display: grid; place-items: center; border-radius: 18%; background: #05070da6; color: white; opacity: 0; transition: opacity .15s; }
  .item:hover .art i, .art:focus-visible i { opacity: 1; }
  /* The names sit above the button that covers the row and let clicks through. */
  .item > span { position: relative; pointer-events: none; }
  span, small { white-space: nowrap; text-overflow: ellipsis; overflow: hidden; }
  span { flex: 1; color: var(--text); font-size: 16px; }
  small { display: block; color: var(--muted); font-size: 13px; }
  .pages { justify-content: center; font-size: 13px; }
</style>
