<script lang="ts">
  import { tick, type ComponentProps } from "svelte";
  import { commands } from "../bindings";
  import { changed, dialog, places, say, warn } from "../desk";
  import { menu, menuClosed, songsOf, type Target } from "../menu";
  import { startMix } from "../mix";
  import { album, playGroup, playNow, playSongs, shuffleGroup, songs } from "../play";
  import { send } from "../stores/player";
  import { loadPlaylists, playlists } from "../stores/playlists";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";

  type Item = { icon: ComponentProps<typeof Icon>["name"]; label: string; run?: () => unknown; off?: boolean; lists?: boolean };
  let element: HTMLDivElement;
  let flyout = $state<HTMLDivElement>();
  let target = $state.raw<Target>();
  let left = $state(0);
  let top = $state(0);
  let listing = $state(false);
  let side = $state<"right" | "left" | "over">("right");
  let drop = $state(0);
  let timer = 0;

  $effect(() => {
    const next = $menu;
    if (!next) { element.hidePopover(); return; }
    target = next.target;
    listing = false;
    void tick().then(() => {
      if ($menu !== next) return;
      element.showPopover();
      left = Math.max(8, Math.min(next.x, innerWidth - element.offsetWidth - 8));
      top = Math.max(8, Math.min(next.y, innerHeight - element.offsetHeight - 8));
      element.querySelector<HTMLButtonElement>("button:enabled")?.focus({ preventScroll: true });
    });
  });

  async function ids(use: (ids: number[]) => unknown) {
    const from = target!;
    try {
      const found = await songsOf(from);
      if (found.length) await use(found);
      else warn("There are no songs here right now.");
    } catch { warn("Couldn’t load these songs. Try again."); }
  }
  async function detail(use: (song: NonNullable<Awaited<ReturnType<typeof commands.getTrackDetail>>>) => void) {
    if (target?.kind !== "songs") return;
    try {
      const song = await commands.getTrackDetail(target.ids[0]);
      if (song) use(song);
    } catch { warn("Couldn’t load this song. Try again."); }
  }
  const queue = (next: boolean) => ids(async found => {
    await send(commands.queueAdd(found, next));
    say(`${found.length === 1 ? "Song" : songs(found.length)} ${next ? "will play next" : "added to the queue"}`);
  });
  async function relink(id: number) {
    try { if (await commands.relinkTrack(id)) say("Song relinked"); }
    catch { warn("Couldn’t relink this file. Rescan and try again."); }
  }
  async function portrait(name: string, forget: boolean) {
    try {
      if (forget) await commands.forgetPortrait(name);
      else if (!await commands.pickPortrait(name)) return;
      changed();
    } catch { warn("Couldn’t use this picture. Try another one."); }
  }
  async function exportList(id: number) {
    try { if (await commands.exportPlaylist(id)) say("Playlist exported"); }
    catch { warn("Couldn’t export this playlist. Choose another folder and try again."); }
  }
  async function add(list: { id: number; name: string }) {
    const done = target?.kind === "songs" ? target.done : undefined;
    element.hidePopover();
    await ids(async found => {
      await commands.addTracksToPlaylist(list.id, found);
      await loadPlaylists();
      changed();
      done?.();
      say(`${songs(found.length)} added to ${list.name}`, { label: "Open", run: () => places.playlist(list.id) });
    });
  }

  let groups = $derived.by((): Item[][] => {
    const on = target;
    if (!on) return [];
    const lists: Item = { icon: "playlists", label: "Add to playlist", lists: true };
    const next: Item = { icon: "next", label: "Play next", run: () => queue(true) };
    const mix: Item = { icon: "mix", label: "Start mix", run: () => ids(found => startMix(found, heading(on))) };
    const later: Item = { icon: "add", label: "Add to queue", run: () => queue(false) };
    if (on.kind === "playlist") {
      const empty = !on.count;
      return [
        [{ icon: "play", label: "Play", off: empty, run: () => send(commands.playContext({ Playlist: { id: on.id, entry: null } })) },
          { ...mix, off: empty }, { ...next, off: empty }, { ...later, off: empty }],
        [{ ...lists, label: "Copy into playlist", off: empty },
          { icon: "edit", label: "Rename…", run: () => dialog.set({ at: "rename", id: on.id, name: on.name }) },
          { icon: "tags", label: "Custom tags…", run: () => dialog.set({ at: "tags", target: { Playlist: on.id } }) },
          { icon: "export", label: "Export…", off: empty, run: () => exportList(on.id) }],
        [{ icon: "trash", label: "Delete…", run: () => dialog.set({ at: "delete", id: on.id, name: on.name }) }]
      ];
    }
    const done = on.kind === "songs" ? on.done : undefined;
    const one = on.kind === "songs" && on.ids.length === 1;
    const edits: Item[] = [
      { icon: "edit", label: "Edit file tags…", run: () => ids(found => dialog.set({ at: "edit", ids: found, done })) },
      { icon: "image", label: "Find a cover…", run: () => ids(found => dialog.set({ at: "edit", ids: found, cover: true, done })) },
      { icon: "wand", label: "Auto tag…", run: () => ids(found => dialog.set({ at: "match", ids: found, done })) },
      { icon: "tags", label: "Custom tags…", run: () => ids(found => dialog.set({ at: "tags", target: { Tracks: found }, done })) }
    ];
    if (on.kind === "group") {
      const { group } = on;
      const title = { Album: "album", Artist: "artist", Genre: "genre" }[group.kind];
      // Covers and catalog matches belong to one album at a time.
      return [
        [{ icon: "play", label: `Play ${title}`, run: () => playGroup(group) },
          { icon: "shuffle", label: "Shuffle", run: () => shuffleGroup(group) }, mix, next, later],
        [lists],
        group.kind === "Album" ? edits : edits.filter(i => i.icon === "edit" || i.icon === "tags"),
        on.portrait ? [{ icon: "image", label: "Choose a picture…", run: () => portrait(group.name, false) },
          ...(on.portrait.chosen ? [{ icon: "refresh" as const, label: "Remove your picture", run: () => portrait(group.name, true) }] : [])]
        : [{ icon: group.kind, label: `Go to ${title}`, run: () => places.group(group) },
          ...(group.kind === "Album" && group.artists?.length === 1
            ? [{ icon: "Artist" as const, label: "Go to artist", run: () => places.group({ kind: "Artist", name: group.artists![0], artists: [] }) }] : [])]
      ];
    }
    if (!one) return [
      [{ icon: "play", label: `Play ${songs(on.ids.length)}`, run: () => playSongs(on.ids) }, mix, next, later],
      [lists], edits
    ];
    const off = on.missing;
    const ways: Item[] = [
      { icon: "Album", label: "Go to album", run: () => detail(song => places.group(album(song.track.album ?? ""))) },
      { icon: "Artist", label: "Go to artist", run: () => detail(song => places.group({ kind: "Artist", name: song.track.artist, artists: [] })) }
    ];
    const lyrics: Item = { icon: "lyrics", label: "Find lyrics…", run: () => dialog.set({ at: "lyrics", id: on.ids[0] }) };
    const info: Item = { icon: "info", label: "Song details", run: () => dialog.set({ at: "details", id: on.ids[0] }) };
    if (on.playing) return [ways, [mix, lists], [lyrics, ...edits.slice(0, 2), info]];
    return [
      [{ icon: "play", label: "Play now", off, run: () => on.play ? on.play() : playNow(on.ids[0]) },
        { icon: "Album", label: "Play album", run: () => send(commands.playContext({ Album: on.ids[0] })) }, { ...mix, off }, { ...next, off }, { ...later, off }],
      [lists],
      off ? [{ icon: "folder", label: "Relink file…", run: () => relink(on.ids[0]) }, edits[3]] : edits,
      [lyrics, ...ways, info]
    ];
  });
  const heading = (on: Target) => on.kind === "songs" ? on.title : on.kind === "group" ? on.group.name || `Unknown ${on.group.kind}` : on.name;
  let title = $derived(target ? heading(target) : "");
  let subtitle = $derived(!target ? "" : target.kind === "songs" ? (target.ids.length > 1 ? songs(target.ids.length) : target.subtitle ?? "") : songs(target.count));
  let cover = $derived(!target ? undefined : target.kind === "songs" ? target.ids[0] : target.cover ?? undefined);

  async function list(button: HTMLElement, focus = false) {
    clearTimeout(timer);
    listing = true;
    void loadPlaylists().catch(() => {});
    await tick();
    if (!flyout) return;
    const box = element.getBoundingClientRect();
    const width = flyout.offsetWidth;
    side = box.right + width + 4 < innerWidth ? "right" : box.left - width - 4 > 0 ? "left" : "over";
    const at = button.getBoundingClientRect();
    drop = Math.max(8 - box.top, Math.min(at.top - box.top - 7, innerHeight - 8 - flyout.offsetHeight - box.top));
    if (focus) flyout.querySelector<HTMLButtonElement>("button")?.focus();
  }
  // Leaves time to cross other items on the way to the list.
  function leave() {
    clearTimeout(timer);
    timer = window.setTimeout(() => listing = false, 180);
  }
  function key(event: KeyboardEvent) {
    const button = document.activeElement as HTMLElement;
    const inside = !!flyout?.contains(button);
    const all = [...(inside ? flyout! : element.querySelector(".items")!).querySelectorAll<HTMLButtonElement>("button:enabled")];
    const at = all.indexOf(button as HTMLButtonElement);
    if (event.key === "ArrowDown") all[(at + 1) % all.length]?.focus();
    else if (event.key === "ArrowUp") all[(at - 1 + all.length) % all.length]?.focus();
    else if (event.key === "Home") all[0]?.focus();
    else if (event.key === "End") all.at(-1)?.focus();
    else if (event.key === "ArrowRight" && button.hasAttribute("aria-haspopup")) void list(button, true);
    else if (event.key === "ArrowLeft" && inside) {
      listing = false;
      element.querySelector<HTMLElement>("[aria-haspopup]")?.focus();
    } else if (event.key === "Tab") element.hidePopover();
    else return;
    event.preventDefault();
    event.stopPropagation();
  }
</script>

<svelte:window onresize={() => element.hidePopover()} />
<div class="menu" popover="auto" bind:this={element} role="menu" tabindex="-1" aria-label="Actions for {title}" style:left="{left}px" style:top="{top}px"
  ontoggle={event => { if (event.newState === "closed" && $menu) menuClosed(); }} onkeydown={key} oncontextmenu={e => e.preventDefault()}>
  <div class="items">
    <div class="head"><Cover id={cover} size={36} fallback={target?.kind === "group" ? target.group.kind : target?.kind === "playlist" ? "playlists" : "music"} /><div><strong>{title}</strong>{#if subtitle}<small>{subtitle}</small>{/if}</div></div>
    {#each groups as group}
      <hr />
      {#each group as item (item.label)}
        {#if item.lists}
          <button role="menuitem" aria-haspopup="menu" aria-expanded={listing} class:open={listing} disabled={item.off}
            onpointerenter={e => list(e.currentTarget)} onclick={e => list(e.currentTarget, true)}><Icon name={item.icon} />{item.label}<i><Icon name="right" /></i></button>
        {:else}
          <button role="menuitem" disabled={item.off} onpointerenter={leave} onclick={() => { element.hidePopover(); void item.run?.(); }}><Icon name={item.icon} />{item.label}</button>
        {/if}
      {/each}
    {/each}
  </div>
  {#if listing}
    <div class="lists {side}" role="menu" tabindex="-1" aria-label="Playlists" bind:this={flyout} style:top="{drop}px" onpointerenter={() => clearTimeout(timer)}>
      <button role="menuitem" class="new" onclick={() => {
        const done = target?.kind === "songs" ? target.done : undefined;
        element.hidePopover();
        void ids(found => dialog.set({ at: "playlist", ids: found, done }));
      }}><Icon name="add" />New playlist…</button>
      {#each $playlists.filter(p => target?.kind !== "playlist" || p.id !== target.id) as playlist (playlist.id)}
        <button role="menuitem" title={playlist.name} onclick={() => add(playlist)}><Cover id={playlist.cover_id ?? undefined} size={22} fallback="playlists" /><span>{playlist.name}</span></button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .menu { position: fixed; inset: auto; margin: 0; padding: 0; overflow: visible; border: 0; background: none; color: inherit; outline: none; }
  .menu:popover-open { animation: open .16s var(--out); }
  @keyframes open { from { opacity: 0; transform: translateY(-6px) scale(.98); } }
  .items, .lists { box-sizing: border-box; padding: 6px; border: 1px solid var(--line); border-radius: 16px; background: var(--surface); box-shadow: 0 20px 54px var(--shadow); overflow: hidden auto; outline: none; }
  .items { width: 232px; max-height: calc(100vh - 16px); }
  .head { display: flex; align-items: center; gap: 11px; padding: 6px 8px 8px; min-width: 0; }
  .head div { min-width: 0; }
  strong, small, span { display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  strong { font-size: 14px; font-weight: 680; }
  small { color: var(--muted); font-size: 13px; }
  hr { height: 1px; margin: 5px 8px; border: 0; background: var(--line); }
  button { width: 100%; justify-content: start; gap: 12px; padding: 8px 10px; border-radius: 10px; color: var(--text); font-weight: 520; transition: none; }
  button > :global(svg) { color: var(--muted); }
  button:is(:hover, :focus-visible, .open):enabled { background: var(--raised); }
  button:is(:hover, :focus-visible, .open):enabled > :global(svg) { color: var(--link); }
  button:focus-visible { outline: none; }
  button:active:enabled { transform: none; }
  i { display: flex; margin-left: auto; color: var(--muted); }
  i :global(svg) { width: 14px; height: 14px; }
  .lists { position: absolute; width: 226px; max-height: min(420px, calc(100vh - 16px)); }
  .right { left: calc(100% + 4px); }
  .left { right: calc(100% + 4px); }
  .over { left: 18px; }
  .new { color: var(--link); }
</style>
