<script module lang="ts">
  // Shown while a fresh copy loads, so returning to the wall never blanks it.
  let latest: AlbumRow[] | undefined;
  // Where the listener was, for when they come back from an artist or album.
  let left: { scroll: number; opened?: string } | undefined;
</script>

<script lang="ts">
  import { tick, untrack } from "svelte";
  import { commands, type AlbumRow_Serialize as AlbumRow, type Group_Serialize as Group } from "../bindings";
  import { places } from "../desk";
  import { halo, still } from "../motion";
  import { openMenu } from "../menu";
  import { album, playGroup } from "../play";
  import AlbumDrawer, { shape } from "./AlbumDrawer.svelte";
  import CollectionTile from "./CollectionTile.svelte";
  import Icon from "./Icon.svelte";
  import ViewToggle, { type gridPreference } from "./ViewToggle.svelte";

  let { revision, page, layout, reveal, resume = false, scanning }: {
    revision: number; page: (group: Group) => void; layout: ReturnType<typeof gridPreference>;
    /** An album to open straight away, chosen on another screen. */
    reveal?: { name: string }; scanning: boolean;
    /** Carry on where the wall was left. */
    resume?: boolean;
  } = $props();
  const GAP = 20;
  const MOVE = 460;
  const orders = { name: "A–Z", artist: "Artist", newest: "Newest first", year: "Year" };
  type Order = keyof typeof orders;
  const remembered = localStorage.getItem("sort:Wall") as Order;

  let albums = $state.raw<AlbumRow[] | undefined>(latest);
  let search = $state("");
  let query = $state("");
  let order = $state<Order>(remembered in orders ? remembered : "name");
  let failed = $state(false);
  let retry = $state(0);
  let list = $state<HTMLDivElement>();
  let outer = $state(0);
  let height = $state(0);
  let scroll = $state(0);
  let from = untrack(() => resume && !reveal ? left : undefined);
  let opened = $state(from?.opened);
  let settling = $state(false);

  $effect(() => localStorage.setItem("sort:Wall", order));
  $effect(() => {
    const now = { scroll, opened };
    if (from) {
      if (!sorted.length || !width || !height) return;
      const { scroll: top } = from;
      from = undefined;
      void tick().then(() => list?.scrollTo({ top, behavior: "instant" }));
    } else left = now;
  });
  $effect(() => {
    const value = search.trim();
    if (value === query) return;
    const timer = setTimeout(() => query = value, 160);
    return () => clearTimeout(timer);
  });
  $effect(() => {
    void revision;
    void retry;
    let live = true;
    const all = !query;
    commands.getAlbums(query).then(rows => { if (live) { albums = rows; failed = false; if (all) latest = rows; } }, () => { if (live) failed = true; });
    return () => { live = false; };
  });

  const compare = new Intl.Collator(undefined, { sensitivity: "base", numeric: true }).compare;
  let sorted = $derived([...albums ?? []].sort((a, b) => {
    // Untitled albums always go last.
    const named = Number(!a.name) - Number(!b.name);
    const first = order === "artist" ? compare(a.artists.join(), b.artists.join())
      : order === "newest" ? (b.added ?? 0) - (a.added ?? 0)
      : order === "year" ? (b.year ?? 0) - (a.year ?? 0) : 0;
    return named || first || compare(a.name, b.name);
  }));
  let width = $derived(Math.max(0, outer));
  let columns = $derived(Math.max(2, Math.floor((width + GAP) / (150 + GAP))));
  let side = $derived((width - GAP * (columns - 1)) / columns);
  let step = $derived(side + 72);
  let rows = $derived(Math.ceil(sorted.length / columns));

  let index = $derived(opened === undefined ? -1 : sorted.findIndex(a => a.name === opened));
  let split = $derived(index < 0 ? Infinity : Math.floor(index / columns));
  let room = $derived(index < 0 ? 0 : shape(sorted[index].songs, width).height);
  let total = $derived(rows * step + room);

  // Rows leaving because of an open drawer stay mounted while they slide away.
  let range = $derived.by(() => {
    const top = scroll - step;
    const shifted = Math.floor((top - room) / step);
    const plain = Math.floor(top / step);
    const first = Math.max(0, plain <= split ? plain : Math.max(split, shifted));
    const last = Math.min(rows - 1, Math.ceil((scroll + height + step) / step));
    return Array.from({ length: Math.max(0, last - first + 1) }, (_, i) => first + i);
  });

  const initial = (row: AlbumRow) => {
    const letter = (order === "artist" ? row.artists[0] ?? "" : row.name).normalize("NFD").trim()[0]?.toUpperCase() ?? "";
    return /[A-Z]/.test(letter) ? letter : "#";
  };
  let letters = $derived.by(() => {
    const found = new Map<string, number>();
    if (order === "name" || order === "artist") sorted.forEach((row, i) => { if (!found.has(initial(row))) found.set(initial(row), i); });
    return found;
  });
  let here = $derived.by(() => {
    const past = scroll > split * step + room / 2 ? room : 0;
    const row = sorted[Math.min(sorted.length - 1, Math.max(0, Math.round((scroll - past) / step)) * columns)];
    return row && letters.size ? initial(row) : "";
  });

  function toggle(name: string) {
    opened = opened === name ? undefined : name;
    settle();
    if (opened !== undefined) void show();
  }
  function settle() {
    settling = true;
    setTimeout(() => settling = false, MOVE);
  }
  async function show(smooth = true) {
    await tick();
    if (!list || index < 0) return;
    // Bring the whole drawer into view, but keep part of its album in sight.
    const top = split * step;
    const bottom = top + step + room;
    const target = Math.min(top + Math.max(-8, step - height * .32), Math.max(scroll, bottom - height + 12));
    list.scrollTo({ top: Math.max(0, target), behavior: smooth && !$still ? "smooth" : "instant" });
  }
  function jump(letter: string) {
    const at = letters.get(letter);
    if (at === undefined || !list) return;
    opened = undefined;
    settle();
    list.scrollTo({ top: Math.floor(at / columns) * step, behavior: $still ? "instant" : "smooth" });
  }

  let handled: { name: string } | undefined;
  $effect(() => {
    if (!reveal || reveal === handled || !sorted.length || !width || !height) return;
    handled = reveal;
    const target = reveal.name;
    untrack(() => { search = query = ""; opened = target; void show(false); });
  });
</script>

<svelte:window onkeydown={e => { if (e.key === "Escape" && opened !== undefined && !document.querySelector("dialog[open], :popover-open")) { opened = undefined; settle(); } }} />

<div class="tools">
  <input type="search" placeholder="Find an album, artist or tag" aria-label="Search albums" bind:value={search} />
  <select aria-label="Sort albums by" bind:value={order}>
    {#each Object.entries(orders) as [key, name]}<option value={key}>{name}</option>{/each}
  </select>
  {#if albums}<span>{sorted.length.toLocaleString()} {sorted.length === 1 ? "album" : "albums"}</span>{/if}
  <ViewToggle {layout} />
</div>
{#if letters.size > 1 || (!albums && (order === "name" || order === "artist"))}
  <nav aria-label="Jump to a letter">
    {#each "#ABCDEFGHIJKLMNOPQRSTUVWXYZ" as letter}
      <button disabled={!letters.has(letter)} class:here={here === letter} aria-label={letter === "#" ? "Numbers and symbols" : letter} onclick={() => jump(letter)}>{letter}</button>
    {/each}
  </nav>
{/if}
<!-- svelte-ignore a11y_no_noninteractive_tabindex (Keyboard users need to scroll the virtual wall.) -->
<div class="wall" role="region" aria-label="Albums" tabindex="0" bind:this={list} bind:clientHeight={height} onscroll={() => scroll = list!.scrollTop} use:halo>
  <div bind:clientWidth={outer}>
    {#if failed}
      <p>Couldn’t load your albums. <button onclick={() => retry++}>Retry</button></p>
    {:else if albums && !sorted.length}
      <p>{#if query}No albums match this search. <button onclick={() => places.find(query)}>Look on Soulseek</button>{:else}{scanning ? "Looking for music…" : "No albums yet. Add music to your folders and rescan."}{/if}</p>
    {:else if width}
      <div class="space" class:settling style:height="{total}px" style:--move="{MOVE}ms">
        {#each range as row (row)}
          <div class="row" style:transform="translateY({row * step + (row > split ? room : 0)}px)" style:gap="{GAP}px" style:grid-template-columns="repeat({columns}, minmax(0, 1fr))">
            {#each sorted.slice(row * columns, (row + 1) * columns) as entry (entry.name)}
              <CollectionTile name={entry.name || "Unknown Album"} artists={entry.artists} count={entry.songs} cover={entry.cover_id} kind="Album"
                expanded={opened === entry.name} open={() => toggle(entry.name)} play={() => playGroup(album(entry.name))}
                menu={e => openMenu(e, { kind: "group", group: album(entry.name, entry.artists), cover: entry.cover_id, count: entry.songs })} />
            {/each}
          </div>
        {/each}
        {#each index < 0 ? [] : [sorted[index]] as entry (entry.name)}
          <div class="drawer" style:top="{(split + 1) * step - 12}px">
            <AlbumDrawer row={entry} {width} {revision} notch={(index % columns) * (side + GAP) + side / 2}
              close={() => toggle(entry.name)} page={() => page({ kind: "Album", name: entry.name, artists: entry.artists })} />
          </div>
        {/each}
      </div>
    {/if}
  </div>
</div>

<style>
  .tools { display: flex; align-items: center; gap: 10px; margin: 16px 0 10px; }
  .tools input { flex: 0 1 300px; min-width: 90px; }
  .tools span { color: var(--muted); font-size: 14px; margin-right: auto; white-space: nowrap; }
  nav { display: flex; justify-content: space-between; margin: 0 -4px 6px; flex: none; }
  nav button { flex: 1; min-width: 0; padding: 5px 0; border-radius: 8px; font-size: 13px; font-weight: 640; color: var(--text); }
  nav button:disabled { opacity: .24; }
  nav button:hover:enabled { transform: scale(1.35); background: none; color: var(--live); }
  nav button.here { background: var(--accent); color: var(--on-accent); }
  nav button.here:hover:enabled { color: var(--on-accent); background: var(--accent); }
  .wall { flex: 1; min-height: 0; overflow-y: auto; overflow-anchor: none; scrollbar-gutter: stable; margin: 0 calc(-1 * var(--gutter)); padding: 8px var(--gutter) 0; outline-offset: -3px; }
  .space { position: relative; }
  .row { position: absolute; inset: 0 0 auto; display: grid; z-index: 1; pointer-events: none; }
  .row > :global(*) { pointer-events: auto; }
  .settling .row { transition: transform var(--move) cubic-bezier(.16, .84, .3, 1); }
  .drawer { position: absolute; inset-inline: 0; z-index: 2; }
  @media(max-width: 720px) {
    .tools { flex-wrap: wrap; justify-content: space-between; }
    .tools input { flex: 1 0 100%; }
    .tools span { display: none; }
  }
  /* The smallest window has no height to spare for the letters. */
  @media(max-width: 720px) and (max-height: 640px) { nav { display: none; } }
</style>
