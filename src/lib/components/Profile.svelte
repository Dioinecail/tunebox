<script module lang="ts">
  import type { Stats_Serialize as Stats, Span } from "../bindings";
  // Shown while fresh numbers load, so nothing jumps when changing the time.
  const seen = new Map<Span, Stats>();
</script>

<script lang="ts">
  import { onMount } from "svelte";
  import { flip } from "svelte/animate";
  import { fade, fly, scale } from "svelte/transition";
  import { badges, countBadges, peek, pinned, showing, story } from "../badges";
  import { commands, type Group } from "../bindings";
  import { coverUrl, swatches } from "../covers";
  import { setting } from "../letters";
  import { halo, still } from "../motion";
  import { change, dayName, dyed, inksOf, parts, period, periods, profile, times, usualTiles, type Part, type Tile } from "../profile";
  import { isScene } from "../scenery";
  import { player } from "../stores/player";
  import Badge from "./Badge.svelte";
  import BannerEditor from "./BannerEditor.svelte";
  import BannerScene from "./BannerScene.svelte";
  import Face from "./Face.svelte";
  import Icon from "./Icon.svelte";
  import NameArt from "./NameArt.svelte";
  import NameEditor from "./NameEditor.svelte";
  import PictureEditor from "./PictureEditor.svelte";
  import PictureFrame from "./PictureFrame.svelte";
  import ProfileTile from "./ProfileTile.svelte";
  import SlidingTabs from "./SlidingTabs.svelte";

  let { revision, open }: { revision: number; open: (group: Group) => void } = $props();
  let stats = $state.raw<Stats | undefined>(seen.get($period));
  let failed = $state(false);
  let retry = $state(0);
  // A song counts once enough of it was heard, so the next one brings new numbers.
  let song = $derived($player?.track?.id);
  $effect(() => {
    void revision;
    void retry;
    void song;
    const wanted = $period;
    let live = true;
    stats = seen.get(wanted) ?? stats;
    commands.getStats(wanted).then(found => {
      seen.set(wanted, found);
      if (live) { stats = found; failed = false; }
    }, () => { if (live) failed = true; });
    return () => { live = false; };
  });

  let ever = $derived(stats?.days.reduce((sum, day) => sum + day.plays, 0) ?? 0);
  let since = $derived(stats?.days[0]?.day);
  let facts = $derived(!stats || since === undefined ? [] : [
    `Listening since ${dayName(since, { month: "long", year: "numeric" })}`, `${times(ever)} in all`,
    stats.streak > 1 && `${stats.streak} days in a row`
  ].filter(fact => typeof fact === "string"));

  // The covers up there stay the same while the time changes below.
  let covers = $state.raw<number[]>([]);
  $effect(() => {
    if (covers.length || !stats?.days.length) return;
    const ids = [...stats.top_albums.map(row => row.album.cover_id), ...stats.top_songs.map(song => song.track.id)];
    covers = [...new Set(ids)].slice(0, 16);
  });
  let favorite = $state("");
  let palette = $state.raw<string[]>();
  $effect(() => {
    if (!covers.length) return;
    void coverUrl(covers[0]).then(url => favorite = url);
    void swatches(covers[0]).then(found => palette = found);
  });
  onMount(() => { if (!$badges) void countBadges(); });

  // Each part of the top has a window of its own to change how it looks.
  let menu = $state<"picture" | "name" | "banner" | "">("");
  let naming = $state(false);
  let title = $derived($profile.name.trim() || (naming ? "Your name" : "Your music"));
  // The name is typed where it is shown. The field on top of it has the same
  // letters, but only its cursor can be seen.
  let earlier = "";
  function type(event: Event & { currentTarget: HTMLTextAreaElement }) {
    const field = event.currentTarget;
    const text = field.value.replace(/\s+/g, " ").trimStart();
    if (text !== field.value && !(event instanceof InputEvent && event.isComposing)) {
      const at = Math.max(0, field.selectionStart - field.value.length + text.length);
      field.value = text;
      field.setSelectionRange(at, at);
    }
    change({ name: text });
  }
  let writing = $state(false);
  /** Enter keeps the words, Escape brings the earlier ones back. */
  function finish(event: KeyboardEvent & { currentTarget: HTMLTextAreaElement }, undo: () => void) {
    if (event.isComposing || event.key !== "Enter" && event.key !== "Escape") return;
    event.preventDefault();
    event.stopPropagation();
    if (event.key === "Escape") undo();
    event.currentTarget.blur();
  }

  let editing = $state(false);
  let width = $state(0);
  let columns = $derived(width >= 940 ? 4 : width >= 540 ? 2 : 1);
  let hidden = $derived((Object.keys(parts) as Part[]).filter(id => !$profile.tiles.some(tile => tile.id === id)));
  function move(id: Part, to: number) {
    const tiles = [...$profile.tiles];
    const from = tiles.findIndex(tile => tile.id === id);
    if (to < 0 || to >= tiles.length || from === to) return;
    tiles.splice(to, 0, ...tiles.splice(from, 1));
    change({ tiles });
  }
  const resize = ({ id, width }: Tile) => change({ tiles: $profile.tiles.map(tile => tile.id === id ? { id, width: parts[id].widths.find(other => other !== width)! } : tile) });
  const hide = (id: Part) => change({ tiles: $profile.tiles.filter(tile => tile.id !== id) });
  const show = (id: Part) => change({ tiles: [...$profile.tiles, { id, width: parts[id].widths[0] }] });

  // Dragging. The tile follows the pointer while the others make room. Where
  // they will end up counts, not where they are on their way there.
  let page: HTMLDivElement;
  let grid = $state<HTMLDivElement>();
  let held = $state<{ id: Part; x: number; y: number }>();
  let pointer = { x: 0, y: 0, dx: 0, dy: 0 };
  let over: Part | undefined;
  let frame = 0;
  const slot = (id: Part) => grid?.querySelector<HTMLElement>(`[data-part=${id}]`);
  function lift(event: PointerEvent, id: Part) {
    if (event.button !== 0 || (event.target as Element).closest("button")) return;
    const node = slot(id);
    if (!node) return;
    const box = node.getBoundingClientRect();
    (event.currentTarget as Element).setPointerCapture(event.pointerId);
    pointer = { x: event.clientX, y: event.clientY, dx: event.clientX - box.left, dy: event.clientY - box.top };
    over = id;
    held = { id, x: 0, y: 0 };
    frame = requestAnimationFrame(carry);
  }
  function carry() {
    if (!held || !grid) return;
    frame = requestAnimationFrame(carry);
    const edge = page.getBoundingClientRect();
    const pull = pointer.y < edge.top + 70 ? pointer.y - edge.top - 70 : pointer.y > edge.bottom - 70 ? pointer.y - edge.bottom + 70 : 0;
    if (pull) page.scrollTop += Math.max(-16, Math.min(16, pull / 4));
    const area = grid.getBoundingClientRect();
    const x = pointer.x - area.left, y = pointer.y - area.top;
    const under = $profile.tiles.find(({ id }) => {
      const node = slot(id);
      return node && x >= node.offsetLeft && x < node.offsetLeft + node.offsetWidth && y >= node.offsetTop && y < node.offsetTop + node.offsetHeight;
    })?.id;
    // Moving can put another tile under a pointer at rest. Only a new one counts.
    if (under !== over) {
      over = under;
      if (under && under !== held.id) move(held.id, $profile.tiles.findIndex(tile => tile.id === under));
    }
    const node = slot(held.id);
    if (node) held = { id: held.id, x: x - pointer.dx - node.offsetLeft, y: y - pointer.dy - node.offsetTop };
  }
  function drop() {
    cancelAnimationFrame(frame);
    held = undefined;
  }
  $effect(() => () => cancelAnimationFrame(frame));
  /** Goes straight to typing in a field that was just asked for. */
  const begin = (node: HTMLElement) => { if (writing) node.focus(); };
</script>

<div class="profile" bind:this={page}>
  <header>
    <div class="banner" class:clear={$profile.banner === "records" || isScene($profile.banner)} aria-hidden="true"><div class="sinks"><BannerScene scene={$profile.banner} {covers} {favorite} image={$profile.image} spot={$profile.spot} shaded /></div></div>
    <button class="pencil behind" title="Change the banner" aria-label="Change the banner" onclick={() => menu = "banner"}><Icon name="edit" /></button>
    <div class="face" class:framed={$profile.rim !== "plain"} style={dyed(inksOf($profile.rimTint, $profile.rimColors, palette))}>
      <PictureFrame rim={$profile.rim}><Face size={74} /></PictureFrame>
      <button class="over" title="Change your picture" aria-label="Change your profile picture and its frame" onclick={() => menu = "picture"}><Icon name="edit" /></button>
    </div>
    <div class="words">
      <div class="title" class:unnamed={naming && !$profile.name.trim()}>
        <h1><NameArt text={title} effect={$profile.effect} shape={$profile.shape} weight={$profile.weight} cover={covers[0]} inks={inksOf($profile.tint, $profile.colors, palette)} recolor pace={$profile.pace} /></h1>
        <span class="typing" style={setting($profile.shape, $profile.weight)}><textarea rows="1" maxlength="60" spellcheck="false" autocomplete="off" title={naming ? undefined : "Click to change your name"} aria-label="Your name" placeholder={title} value={$profile.name} oninput={type}
          onfocus={() => { earlier = $profile.name; naming = true; }} onblur={() => { naming = false; if ($profile.name !== $profile.name.trim()) change({ name: $profile.name.trim() }); }} onkeydown={e => finish(e, () => change({ name: earlier }))}></textarea></span>
        <button class="pencil" title="Change the style of your name" aria-label="Change the style of your name" onclick={() => menu = "name"}><Icon name="edit" /></button>
      </div>
      {#if $profile.about || writing}
        <textarea class="about" rows="1" maxlength="160" title={writing ? undefined : "Click to change this line"} aria-label="A line about you" placeholder="A line about you or your music" value={$profile.about} use:begin
          oninput={e => change({ about: e.currentTarget.value.replace(/\n/g, " ") })} onfocus={() => { earlier = $profile.about; writing = true; }} onblur={() => { writing = false; if ($profile.about !== $profile.about.trim()) change({ about: $profile.about.trim() }); }} onkeydown={e => finish(e, () => change({ about: earlier }))}></textarea>
      {/if}
      <p class="facts">{#each facts as fact, i}{#if i}<span class="dot">·</span>{/if}<span>{fact}</span>{/each}{#if !$profile.about && !writing}<span class="later"><button class="add" onclick={() => writing = true}><Icon name="add" />Add a line about you</button></span>{/if}</p>
      {#if $pinned.length}
        <ul class="gems" aria-label="Badges">
          {#each $pinned as badge (badge.id)}<li><button use:peek={badge} aria-label="{story(badge)} Show all achievements" onclick={() => showing.set({ id: badge.id })}><Badge {badge} size={42} /></button></li>{/each}
        </ul>
      {/if}
    </div>
  </header>

  <div class="bar">
    <SlidingTabs tabs={periods} bind:value={$period} label="How far back" />
    <button class="arrange" aria-pressed={editing} aria-label={editing ? "Done arranging" : "Arrange page"} title={editing ? undefined : "Arrange page"} onclick={() => editing = !editing}><Icon name={editing ? "check" : "grid"} /><span>{editing ? "Done" : "Arrange page"}</span></button>
  </div>
  {#if editing}
    <div class="tools" transition:fly={{ y: -10, duration: $still ? 0 : 220 }}>
      <div><h3>Cards</h3>
        {#each hidden as id (id)}<button class="chip" in:scale={{ start: .8, duration: $still ? 0 : 200 }} onclick={() => show(id)}><Icon name="add" />{parts[id].name}</button>{/each}
        <button onclick={usualTiles}><Icon name="refresh" />Original layout</button>
        <small>Drag a card below to move it. Your changes are saved as you make them.</small>
      </div>
      <div><h3>Badges</h3><button onclick={() => showing.set({})}><Icon name="trophy" />Choose which to show…</button></div>
    </div>
  {/if}
  {#if failed && !stats}
    <p class="note" role="alert">Couldn’t load your stats. <button onclick={() => retry++}>Retry</button></p>
  {:else if stats}
    {#if !ever}<p class="note">Your numbers start with the first song you listen to. Put something on and come back.</p>{/if}
    <div class="grid" class:editing bind:this={grid} bind:clientWidth={width} style:--columns={columns} use:halo>
      {#each $profile.tiles as tile, i (tile.id)}
        {@const across = Math.min(tile.width, columns)}
        <div class="slot" class:held={held?.id === tile.id} data-part={tile.id} style:grid-column="span {across}" style:grid-row="span {parts[tile.id].rows}"
          animate:flip={{ duration: $still || held?.id === tile.id ? 0 : 320 }} in:scale={{ start: .94, duration: $still ? 0 : 320, delay: $still ? 0 : i * 28 }}>
          <div class="card halo" style:transform={held?.id === tile.id ? `translate(${held.x}px, ${held.y}px) scale(1.03)` : undefined}>
            <div class="inside" inert={editing}><ProfileTile id={tile.id} width={across} {stats} {open} /></div>
            {#if editing}
              <div class="cover" role="group" aria-label={parts[tile.id].name} onpointerdown={e => lift(e, tile.id)} onpointermove={e => { pointer.x = e.clientX; pointer.y = e.clientY; }} onpointerup={drop} onpointercancel={drop} onlostpointercapture={drop}>
                <div class="controls">
                  <button title="Move earlier" aria-label="Move {parts[tile.id].name} earlier" disabled={!i} onclick={() => move(tile.id, i - 1)}><Icon name="left" /></button>
                  <button title="Move later" aria-label="Move {parts[tile.id].name} later" disabled={i === $profile.tiles.length - 1} onclick={() => move(tile.id, i + 1)}><Icon name="right" /></button>
                  {#if columns > Math.min(...parts[tile.id].widths)}
                    {@const larger = tile.width === Math.min(...parts[tile.id].widths)}
                    <button title={larger ? "Make wider" : "Make narrower"} aria-label="Make {parts[tile.id].name} {larger ? 'wider' : 'narrower'}" onclick={() => resize(tile)}><Icon name={larger ? "wider" : "narrower"} /></button>
                  {/if}
                  <button title="Hide" aria-label="Hide {parts[tile.id].name}" onclick={() => hide(tile.id)}><Icon name="close" /></button>
                </div>
              </div>
            {/if}
          </div>
        </div>
      {:else}<p class="note">Your page is empty. Choose Arrange page to add something.</p>{/each}
    </div>
  {/if}
</div>
{#if menu === "picture"}<PictureEditor cover={palette} closed={() => menu = ""} />
{:else if menu === "name"}<NameEditor {title} {covers} {favorite} cover={palette} closed={() => menu = ""} />
{:else if menu === "banner"}<BannerEditor {title} {covers} {favorite} cover={palette} closed={() => menu = ""} />{/if}

<style>
  .profile { position: relative; isolation: isolate; height: 100%; overflow: hidden auto; container-type: inline-size; scrollbar-gutter: stable; box-sizing: border-box; padding-bottom: 40px; }
  header { position: relative; display: flex; align-items: end; gap: 26px; min-height: clamp(250px, 30cqi, 350px); box-sizing: border-box; padding: 60px var(--gutter) 22px; }
  .banner { position: absolute; inset: 0 0 -46px; z-index: -1; overflow: hidden; mask: linear-gradient(#000 46%, transparent); }
  .clear { mask: linear-gradient(#000 68%, transparent); }
  .sinks { position: absolute; inset: 0; }
  @supports (animation-timeline: scroll()) {
    @media(prefers-reduced-motion: no-preference) {
      .sinks { animation: sink linear both; animation-timeline: scroll(nearest); animation-range: 0 460px; }
      @keyframes sink { to { transform: translateY(90px); } }
    }
  }

  /* The circle has a size of its own. Pictures fill it and never stretch it. */
  .face { position: relative; flex: none; width: clamp(104px, 15cqi, 156px); height: clamp(104px, 15cqi, 156px); }
  .framed { margin: 0 14px 18px 18px; }
  /* Pencils stay out of sight until the pointer or the keyboard gets there. */
  .over, .pencil { opacity: 0; transition: opacity .18s, background-color .18s, transform .35s var(--spring); }
  .over { position: absolute; inset: 0; border-radius: 50%; }
  .over, .over:hover:enabled { color: #fff; background: #0000008c; }
  .over :global(svg) { width: 32px; height: 32px; }
  .pencil { display: grid; place-items: center; flex: none; width: 40px; height: 40px; padding: 0; border-radius: 50%; backdrop-filter: blur(14px); }
  .pencil, .pencil:hover:enabled { color: var(--text); background: color-mix(in srgb, var(--bg) 72%, transparent); box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--text) 26%, transparent); }
  .pencil:hover:enabled { background: var(--text); color: var(--bg); }
  .behind { position: absolute; top: 20px; right: var(--gutter); width: 46px; height: 46px; }
  .face:hover .over, .title:hover .pencil, header:hover:not(:has(:is(.face, .words):hover)) .behind, :is(.over, .pencil):focus-visible { opacity: 1; }
  @media(hover: none) { .pencil { opacity: 1; } }

  .words { flex: 1; min-width: 0; padding-bottom: 4px; }
  .title { --end: 54px; position: relative; display: flex; align-items: center; gap: 14px; font-size: clamp(32px, 6cqi, 68px); font-weight: 860; letter-spacing: -.045em; line-height: 1; }
  h1 { flex: 0 1 auto; min-width: 0; max-width: calc(100% - var(--end)); font: inherit; letter-spacing: inherit; }
  .unnamed h1 { opacity: .45; }
  .typing { position: absolute; inset: 0 var(--end) 0 0; display: flex; align-items: center; pointer-events: none; }
  /* Exactly over the letters that are drawn. */
  .typing textarea { flex: 0 1 auto; field-sizing: content; width: auto; min-width: 1em; max-width: 100%; max-height: 100%; box-sizing: content-box; padding: 0 0 .1em; border: 0; border-radius: 6px; resize: none; overflow: hidden; pointer-events: auto; cursor: text;
    background: none; color: transparent; caret-color: var(--text); font: inherit; font-stretch: inherit; letter-spacing: inherit; overflow-wrap: anywhere; transition: background-color .18s, box-shadow .18s; }
  .typing textarea::placeholder { color: transparent; }
  .typing textarea::selection { color: transparent; background: color-mix(in srgb, var(--primary) 46%, transparent); }
  .typing textarea:is(:hover, :focus) { background: color-mix(in srgb, var(--text) 8%, transparent); box-shadow: 0 0 0 8px color-mix(in srgb, var(--text) 8%, transparent); }
  .typing textarea:focus { outline: none; box-shadow: 0 0 0 8px color-mix(in srgb, var(--text) 8%, transparent), 0 0 0 9.5px color-mix(in srgb, var(--text) 62%, transparent); }
  .about { display: block; field-sizing: content; width: auto; min-width: 12em; max-width: 100%; margin: 6px 0 0; padding: 0; border: 0; border-radius: 4px; resize: none; overflow: hidden; background: none; font-size: 16px; font-weight: 500; line-height: 1.4; color: var(--text); overflow-wrap: anywhere; cursor: text; }
  .about:is(:hover, :focus) { background: color-mix(in srgb, var(--text) 8%, transparent); box-shadow: 0 0 0 5px color-mix(in srgb, var(--text) 8%, transparent); }
  .about:focus { outline: none; box-shadow: 0 0 0 5px color-mix(in srgb, var(--text) 8%, transparent), 0 0 0 6.5px color-mix(in srgb, var(--text) 62%, transparent); }
  /* Takes no room, so nothing makes way for a button that is out of sight. */
  .later { display: flex; width: 0; white-space: nowrap; }
  .add { position: relative; z-index: 1; flex: none; gap: 5px; margin: -4px 0; padding: 4px 12px 4px 8px; border-radius: 99px; color: var(--text); opacity: 0; }
  .add :global(svg) { width: 16px; height: 16px; }
  .words:hover .add, .add:focus-visible { opacity: 1; }
  .add:hover:enabled { background: color-mix(in srgb, var(--text) 18%, transparent); }
  .facts { display: flex; flex-wrap: wrap; gap: 0 8px; margin: 7px 0 0; min-height: 22px; font-size: 15px; font-weight: 540; color: color-mix(in srgb, var(--text) 82%, transparent); }
  .gems { display: flex; flex-wrap: wrap; gap: 2px; margin: 10px 0 0 -5px; padding: 0; list-style: none; }
  .gems button { padding: 4px 5px; border-radius: 12px; }
  .gems button:hover:enabled { background: none; transform: translateY(-3px) scale(1.08); }
  .tools { display: grid; grid-template-columns: minmax(0, 1fr); gap: 14px; margin: 0 var(--gutter) 18px; padding: 20px 20px 18px; border: 1px solid var(--line); border-radius: 18px; background: var(--surface); }
  .tools > div { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 10px; min-height: 40px; }
  h3 { width: 76px; font-size: 14px; font-stretch: 100%; font-weight: 640; letter-spacing: 0; }
  .tools button:not(.chip) { padding: 8px 14px; border-radius: 99px; }
  .chip { gap: 6px; padding: 7px 15px 7px 10px; border-radius: 99px; border: 1px solid color-mix(in srgb, var(--text) 20%, transparent); color: var(--text); }
  .tools button :global(svg) { width: 16px; height: 16px; }
  .tools > div > small { color: var(--muted); font-size: 13px; }

  .bar { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px 16px; padding: 12px var(--gutter) 18px; }
  .arrange { flex: none; min-height: 44px; padding: 0 20px 0 16px; border-radius: 99px; font-weight: 640; color: var(--text); background: var(--field); }
  .arrange:hover:enabled { background: var(--raised); }
  .arrange[aria-pressed=true], .arrange[aria-pressed=true]:hover:enabled { background: var(--accent); color: var(--on-accent); }
  .note { margin: 0 var(--gutter) 18px; color: var(--muted); }
  .grid { position: relative; display: grid; grid-template-columns: repeat(var(--columns), minmax(0, 1fr)); grid-auto-rows: 34px; grid-auto-flow: dense; gap: 16px; margin: 0 var(--gutter); }
  .grid .note { grid-column: 1 / -1; margin: 0; }
  .slot { position: relative; min-width: 0; }
  .held { z-index: 5; }
  .card { position: relative; height: 100%; border-radius: 20px; background: linear-gradient(160deg, var(--surface), color-mix(in oklab, var(--surface) 55%, var(--bg))); box-shadow: inset 0 0 0 1px var(--line); transition: box-shadow .25s; }
  .inside { height: 100%; border-radius: inherit; transition: opacity .2s; }
  .editing .inside { opacity: .46; }
  .editing .card { box-shadow: inset 0 0 0 1.5px color-mix(in srgb, var(--text) 20%, transparent); }
  .cover { position: absolute; inset: 0; border-radius: inherit; cursor: grab; touch-action: none; }
  .cover:hover { background: color-mix(in srgb, var(--text) 5%, transparent); }
  .held .card { z-index: 5; box-shadow: inset 0 0 0 2px var(--primary), 0 26px 60px var(--shadow); }
  .held .cover { cursor: grabbing; }
  .controls { position: absolute; top: 10px; right: 10px; display: flex; gap: 2px; padding: 3px; border-radius: 99px; background: var(--raised); box-shadow: 0 6px 18px var(--shadow); }
  .controls button { padding: 7px; border-radius: 50%; color: var(--text); }
  .controls button :global(svg) { width: 16px; height: 16px; }
  @container (max-width: 560px) {
    header { flex-wrap: wrap; gap: 16px 18px; padding-top: 34px; }
    .framed { margin-top: 14px; }
    h3 { width: 100%; }
    .words { flex-basis: 100%; order: 3; }
    .later { width: auto; }
    .arrange { padding: 0 13px; }
    .arrange span { display: none; }
  }
</style>
