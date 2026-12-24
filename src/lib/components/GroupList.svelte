<script lang="ts">
  import { commands, type Category, type Group, type GroupRow } from "../bindings";
  import Icon from "./Icon.svelte";
  import Cover from "./Cover.svelte";
  import { untrack } from "svelte";
  import ViewToggle, { gridPreference } from "./ViewToggle.svelte";
  import CollectionTile from "./CollectionTile.svelte";
  import { send } from "../stores/player";

  let { kind, revision, choose }: {kind: Category; revision: number; choose: (group: Group) => void} = $props();
  function play(group: Group) {
    void send(commands.playContext({
      View: {
        view: {
          folder: null, subfolder: "", group, query: "",
          sort: group.kind === "Album" ? "Album" : "Title",
          descending: false, tag_ids: [], match_all: false
        },
        start: null
      }
    }));
  }
  let search = $state("");
  const tiles = gridPreference(untrack(() => `groups:${kind}`));
  let query = $state("");
  let offset = $state(0);
  let rows = $state.raw<GroupRow[]>([]);
  let loading = $state(true);
  let failed = $state(false);
  let retry = $state(0);
  let descending = $state(false);
  let list: HTMLDivElement;
  $effect(() => { descending = localStorage.getItem(`groups:${kind}`) === "desc"; });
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
    loading = true;
    commands.getGroups(kind, query, descending, offset).then(page => {
      if (!live) return;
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
<div class="items" class:tiles={$tiles} bind:this={list}>
  {#if failed}
    <p>Couldn’t load this view. <button onclick={() => retry++}>Retry</button></p>
  {:else if loading}
    <p>Loading…</p>
  {:else}
    {#each rows.slice(0,100) as {group, songs, cover_id}}
      {#if $tiles}
        <CollectionTile name={group.name || `Unknown ${kind}`} subtitle={group.artists}
          count={songs} cover={cover_id} {kind} open={() => choose(group)}
          play={kind === "Genre" ? undefined : () => play(group)} />
      {:else}
        <button class="item" onclick={() => choose(group)}>
          {#if kind === "Album"}<Cover id={cover_id} size={46} />{:else}<Icon name={kind} />{/if}
          <span>{group.name || `Unknown ${kind}`}{#if group.artists}<small>{group.artists}</small>{/if}</span>
          <small>{songs} {songs === 1 ? "song" : "songs"}</small>
          <Icon name="right" />
        </button>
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
  input { min-width: 0; width: 270px; padding: 10px 14px; background: var(--field); border: 1px solid var(--border); border-radius: 9px; font: inherit; font-size: 14px; }
  .items { flex: 1; overflow: auto; }
  .tiles { display: grid; align-content: start; grid-template-columns: repeat(auto-fill,minmax(min(158px,100%),1fr)); }
  .tiles p { grid-column: 1/-1; }
  .tools button { flex: none; }
  .item { width: 100%; text-align: left; gap: 16px; padding: 14px; border-bottom: 1px solid var(--line); color: var(--accent); }
  span, small { white-space: nowrap; text-overflow: ellipsis; overflow: hidden; }
  span { flex: 1; color: var(--text); font-size: 16px; }
  small { display: block; color: var(--muted); font-size: 13px; }
  .pages { justify-content: center; font-size: 13px; }
</style>
