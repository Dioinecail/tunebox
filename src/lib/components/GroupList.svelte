<script lang="ts">
  import { commands, type Category, type Group, type GroupRow } from "../bindings";
  import Icon from "./Icon.svelte";
  import Cover from "./Cover.svelte";

  let { kind, revision, choose }: {kind: Category; revision: number; choose: (group: Group) => void} = $props();
  let search = $state("");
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
</div>
<div class="items" bind:this={list}>
  {#if failed}
    <p>Couldn’t load this view. <button onclick={() => retry++}>Retry</button></p>
  {:else if loading}
    <p>Loading…</p>
  {:else}
    {#each rows.slice(0,100) as {group, songs, cover_id}}
      <button class="item" onclick={() => choose(group)}>
        {#if kind === "Album"}<Cover id={cover_id} size={46} />{:else}<Icon name={kind} />{/if}
        <span>{group.name || `Unknown ${kind}`}{#if group.credit}<small>{group.credit}</small>{/if}</span>
        <small>{songs} {songs === 1 ? "song" : "songs"}</small>
        <Icon name="right" />
      </button>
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
  input { min-width: 0; width: 270px; padding: 10px 14px; background: #1c211e; border: 1px solid #323933; border-radius: 9px; font: inherit; font-size: 14px; }
  .items { flex: 1; overflow: auto; }
  .item { width: 100%; text-align: left; gap: 16px; padding: 14px; border-bottom: 1px solid #292e2b; color: var(--accent); }
  span, small { white-space: nowrap; text-overflow: ellipsis; overflow: hidden; }
  span { flex: 1; color: #eef4ee; font-size: 16px; }
  small { display: block; color: #a6b0ac; font-size: 13px; }
  .pages { justify-content: center; font-size: 13px; }
</style>
