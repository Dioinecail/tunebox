<script module lang="ts">
  import type { Stats_Serialize as Stats, Span } from "../bindings";
  // Shown while fresh numbers load, so nothing jumps when changing the time.
  const seen = new Map<Span, Stats>();
</script>

<script lang="ts">
  import { flip } from "svelte/animate";
  import { fade, fly, scale } from "svelte/transition";
  import { commands, type Group } from "../bindings";
  import { coverUrl } from "../covers";
  import { halo, still } from "../motion";
  import { banners, change, choosePicture, dayName, parts, period, periods, profile, removePicture, times, usualTiles, type Banner, type Part, type Tile } from "../profile";
  import { player } from "../stores/player";
  import Cover from "./Cover.svelte";
  import Gem from "./Gem.svelte";
  import Icon from "./Icon.svelte";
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
  let initials = $derived($profile.name.split(/\s+/).filter(Boolean).slice(0, 2).map(word => [...word][0]).join("").toUpperCase());

  // The covers up there stay the same while the time changes below.
  let covers = $state.raw<number[]>([]);
  $effect(() => {
    if (covers.length || !stats?.days.length) return;
    const ids = [...stats.top_albums.map(row => row.album.cover_id), ...stats.top_songs.map(song => song.track.id)];
    covers = [...new Set(ids)].slice(0, 16);
  });
  let wall = $derived(covers.length > 3 ? Array.from({ length: 27 }, (_, i) => covers[(i + Math.floor(i / 9) * 4) % covers.length]) : []);
  let favorite = $state("");
  $effect(() => { if ($profile.banner === "favorite" || !wall.length) void coverUrl(covers[0]).then(url => favorite = url); });
  let scene = $derived<Banner>($profile.banner === "picture" && !$profile.image ? "covers" : $profile.banner);

  let editing = $state(false);
  let width = $state(0);
  let columns = $derived(width >= 940 ? 4 : width >= 540 ? 2 : 1);
  let hidden = $derived((Object.keys(parts) as Part[]).filter(id => !$profile.tiles.some(tile => tile.id === id)));
  function dress(banner: Banner) {
    if (banner === "picture" && !$profile.image) void choosePicture(true);
    else change({ banner });
  }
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
</script>

<div class="profile" bind:this={page}>
  <header class:editing>
    <div class="banner" aria-hidden="true">
      {#key scene}
        <div class="scene" in:fade={{ duration: $still ? 0 : 600 }} out:fade={{ duration: $still ? 0 : 300 }}>
          {#if scene === "picture"}<img src={$profile.image} alt="" />
          {:else if scene === "covers" && wall.length}<div class="wall">{#each wall as id, i (i)}<span><Cover {id} fill large /></span>{/each}</div>
          {:else if scene !== "colors" && favorite}<img class="soft" src={favorite} alt="" />
          {:else}<div class="glow"></div>{/if}
        </div>
      {/key}
    </div>
    <div class="face">
      {#if $profile.picture}<img src={$profile.picture} alt="" />{:else if initials}<b>{initials}</b>{:else}<Gem size={74} />{/if}
      {#if editing}
        <button class="camera" transition:fade={{ duration: $still ? 0 : 160 }} title="Choose a picture" aria-label="Choose a profile picture" onclick={() => choosePicture(false)}><Icon name="image" /></button>
      {/if}
    </div>
    <div class="words">
      {#if editing}
        <input type="text" class="name" aria-label="Your name" placeholder="Your name" maxlength="60" spellcheck="false" value={$profile.name} oninput={e => change({ name: e.currentTarget.value })} />
        <input type="text" aria-label="A line about you" placeholder="A line about you or your music" maxlength="160" value={$profile.about} oninput={e => change({ about: e.currentTarget.value })} />
      {:else}
        <h1>{$profile.name || "Your music"}</h1>
        {#if $profile.about}<p class="about">{$profile.about}</p>{/if}
        <p class="facts">{#each facts as fact, i}{#if i}<span class="dot">·</span>{/if}<span>{fact}</span>{/each}</p>
      {/if}
    </div>
    <button class="customize" aria-pressed={editing} onclick={() => editing = !editing}><Icon name={editing ? "check" : "edit"} />{editing ? "Done" : "Customize"}</button>
  </header>

  {#if editing}
    <div class="tools" transition:fly={{ y: -10, duration: $still ? 0 : 220 }}>
      <div><span>Behind your name</span><SlidingTabs tabs={banners} bind:value={() => scene, dress} label="Behind your name" />
        {#if scene === "picture"}<button onclick={() => choosePicture(true)}>Change…</button><button onclick={() => removePicture(true)}>Remove</button>{/if}
        {#if $profile.picture}<button onclick={() => removePicture(false)}>Remove profile picture</button>{/if}
        <button class="reset" onclick={usualTiles}><Icon name="refresh" />Original layout</button>
      </div>
      {#if hidden.length}<div><span>Add to your page</span>
        {#each hidden as id (id)}<button class="chip" in:scale={{ start: .8, duration: $still ? 0 : 200 }} onclick={() => show(id)}><Icon name="add" />{parts[id].name}</button>{/each}
      </div>{/if}
      <small>Drag a card to move it. Your changes are saved as you make them.</small>
    </div>
  {/if}

  <div class="bar"><SlidingTabs tabs={periods} bind:value={$period} label="How far back" /></div>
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
      {:else}<p class="note">Your page is empty. Choose Customize to add something.</p>{/each}
    </div>
  {/if}
</div>

<style>
  .profile { position: relative; isolation: isolate; height: 100%; overflow: hidden auto; container-type: inline-size; scrollbar-gutter: stable; box-sizing: border-box; padding-bottom: 40px; }
  header { position: relative; display: flex; align-items: end; gap: 26px; min-height: clamp(250px, 30cqi, 350px); box-sizing: border-box; padding: 60px var(--gutter) 22px; }
  .banner { position: absolute; inset: 0 0 -46px; z-index: -1; overflow: hidden; mask: linear-gradient(#000 46%, transparent); }
  .scene { position: absolute; inset: 0; }
  .scene > img { width: 100%; height: 100%; object-fit: cover; object-position: 50% 40%; }
  .scene > .soft { scale: 1.25; filter: blur(34px) saturate(1.3) brightness(.8); }
  .banner::after { content: ""; position: absolute; inset: 0; background: linear-gradient(78deg, color-mix(in srgb, var(--bg) 88%, transparent) 6%, color-mix(in srgb, var(--bg) 34%, transparent) 70%), linear-gradient(transparent 20%, color-mix(in srgb, var(--bg) 82%, transparent) 88%); }
  .glow { height: 100%; background: radial-gradient(60% 120% at 82% 0, color-mix(in oklab, var(--primary) 78%, var(--bg)), transparent), radial-gradient(50% 110% at 46% 10%, color-mix(in oklab, var(--secondary) 62%, var(--bg)), transparent), radial-gradient(44% 100% at 100% 90%, color-mix(in oklab, var(--accent) 46%, var(--bg)), transparent); }
  /* A slanted wall of covers that slowly passes by. */
  .wall { position: absolute; top: 50%; left: 50%; width: max(150cqi, 1300px); display: grid; grid-template-columns: repeat(9, 1fr); gap: 14px; translate: -50% -50%; rotate: -9deg; animation: pass 90s ease-in-out infinite alternate; }
  .wall span { position: relative; aspect-ratio: 1; border-radius: 12px; overflow: hidden; }
  .wall span :global(span) { width: 100%; height: 100%; border-radius: 0; }
  @keyframes pass { from { transform: translateX(5%); } to { transform: translateX(-5%); } }
  @supports (animation-timeline: scroll()) {
    @media(prefers-reduced-motion: no-preference) {
      .scene { animation: sink linear both; animation-timeline: scroll(nearest); animation-range: 0 460px; }
      @keyframes sink { to { transform: translateY(90px); } }
    }
  }

  .face { position: relative; flex: none; width: clamp(104px, 15cqi, 156px); aspect-ratio: 1; display: grid; place-items: center; border-radius: 50%; background: linear-gradient(145deg, var(--raised), var(--bg)); box-shadow: 0 0 0 4px color-mix(in srgb, var(--text) 92%, transparent), 0 18px 44px var(--shadow); }
  .face img { width: 100%; height: 100%; object-fit: cover; border-radius: 50%; }
  .face b { font-size: clamp(38px, 5.6cqi, 58px); font-weight: 860; font-stretch: 116%; letter-spacing: -.05em; }
  .camera { position: absolute; inset: 0; border-radius: 50%; color: #fff; background: #0009; }
  .camera:hover:enabled { background: #000b; }
  .camera :global(svg) { width: 34px; height: 34px; }

  .words { flex: 1; min-width: 0; padding-bottom: 4px; }
  h1 { font-size: clamp(32px, 6cqi, 68px); font-weight: 860; font-stretch: 122%; letter-spacing: -.045em; line-height: 1; padding-bottom: .1em; overflow-wrap: anywhere; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .about { margin: 6px 0 0; font-size: 16px; line-height: 1.4; overflow-wrap: anywhere; }
  .facts { display: flex; flex-wrap: wrap; gap: 0 8px; margin: 7px 0 0; min-height: 22px; font-size: 15px; font-weight: 540; color: color-mix(in srgb, var(--text) 82%, transparent); }
  input { display: block; width: 100%; max-width: 560px; box-sizing: border-box; }
  .words input + input { margin-top: 10px; }
  .words .name { font-size: clamp(24px, 3.6cqi, 38px); font-weight: 820; font-stretch: 116%; letter-spacing: -.035em; padding-block: 8px; }
  .customize { flex: none; margin-bottom: 6px; min-height: 44px; padding: 0 20px 0 16px; border-radius: 99px; font-weight: 700; color: var(--text); background: color-mix(in srgb, var(--text) 15%, transparent); backdrop-filter: blur(14px); }
  .customize:hover:enabled { background: color-mix(in srgb, var(--text) 25%, transparent); }
  .customize[aria-pressed=true], .customize[aria-pressed=true]:hover:enabled { background: var(--accent); color: var(--on-accent); }

  .tools { display: grid; gap: 12px; margin: 4px var(--gutter) 6px; padding: 16px 18px; border: 1px solid var(--line); border-radius: 18px; background: var(--surface); }
  .tools > div { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 10px; min-height: 40px; }
  .tools span { font-size: 14px; font-weight: 600; margin-right: 4px; }
  .tools button:not(.chip) { padding: 8px 14px; border-radius: 99px; }
  .tools .reset { margin-left: auto; }
  .chip { gap: 6px; padding: 7px 15px 7px 10px; border-radius: 99px; border: 1px solid color-mix(in srgb, var(--text) 20%, transparent); color: var(--text); }
  .chip :global(svg) { width: 16px; height: 16px; }
  .tools small { color: var(--muted); }

  .bar { padding: 12px var(--gutter) 18px; }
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
    .words { flex-basis: 100%; order: 3; }
    .customize { margin-left: auto; }
  }
  @media(prefers-reduced-motion: reduce) { .wall { animation: none; } }
</style>
