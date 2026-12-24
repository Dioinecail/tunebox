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
  import { effects, shapes, type Effect, type Shape } from "../letters";
  import { halo, still } from "../motion";
  import { banners, change, choosePicture, dayName, parts, period, periods, profile, removePicture, times, tints, usualTiles, type Banner, type Part, type Tile } from "../profile";
  import { rims, type Rim } from "../rims";
  import { player } from "../stores/player";
  import Badge from "./Badge.svelte";
  import Cover from "./Cover.svelte";
  import Gem from "./Gem.svelte";
  import Icon from "./Icon.svelte";
  import NameArt from "./NameArt.svelte";
  import PictureCrop from "./PictureCrop.svelte";
  import PictureFrame from "./PictureFrame.svelte";
  import Portrait from "./Portrait.svelte";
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

  onMount(() => { if (!$badges) void countBadges(); });
  let title = $derived($profile.name.trim() || "Your music");
  // One word is enough to show what a style looks like.
  let sample = $derived([...title.split(/\s+/)[0]].slice(0, 12).join(""));
  const letterShapes = (Object.keys(shapes) as Shape[]).map(shape => [shape, shapes[shape][0]] as const);

  // Colors for the name and the frame. The theme's need nothing.
  let dyed = $state.raw<string[]>();
  $effect(() => {
    const { tint, colors } = $profile;
    if (tint !== "cover") { dyed = tint === "own" ? colors : undefined; return; }
    let live = true;
    void swatches(covers[0]).then(found => { if (live) dyed = found; });
    return () => { live = false; };
  });
  let tinted = $derived(dyed ? `--primary:${dyed[0]};--secondary:${dyed[1]};--accent:${dyed[2]}` : undefined);

  let editing = $state(false);
  let cropping = $state(false);
  let trying = $state("");
  /** A new picture is put in place right away. */
  async function takePicture() { if ($profile.picture) cropping = true; else if (await choosePicture(false)) cropping = true; }
  async function changePicture() { if (await choosePicture(false)) cropping = true; }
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

{#snippet who(size: number)}
  {#if $profile.picture}<Portrait src={$profile.picture} crop={$profile.crop} />{:else if initials}<b>{initials}</b>{:else}<Gem {size} />{/if}
{/snippet}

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
    <div class="face" class:framed={$profile.rim !== "plain"} style={tinted}>
      <PictureFrame rim={$profile.rim}>{@render who(74)}</PictureFrame>
      {#if editing}
        <button class="camera" transition:fade={{ duration: $still ? 0 : 160 }} title={$profile.picture ? "Crop or change the picture" : "Choose a picture"} aria-label={$profile.picture ? "Crop or change your profile picture" : "Choose a profile picture"} onclick={takePicture}><Icon name={$profile.picture ? "crop" : "image"} /></button>
      {/if}
    </div>
    <div class="words">
      <h1><NameArt text={title} effect={$profile.effect} shape={$profile.shape} weight={$profile.weight} cover={covers[0]} inks={dyed} recolor pace={$profile.pace} /></h1>
      {#if $profile.about}<p class="about">{$profile.about}</p>{/if}
      <p class="facts">{#each facts as fact, i}{#if i}<span class="dot">·</span>{/if}<span>{fact}</span>{/each}</p>
      {#if $pinned.length}
        <ul class="gems" aria-label="Badges">
          {#each $pinned as badge (badge.id)}<li><button use:peek={badge} aria-label="{story(badge)} Show all achievements" onclick={() => showing.set({ id: badge.id })}><Badge {badge} size={42} /></button></li>{/each}
        </ul>
      {/if}
    </div>
    <button class="customize" aria-pressed={editing} onclick={() => editing = !editing}><Icon name={editing ? "check" : "edit"} />{editing ? "Done" : "Customize"}</button>
  </header>

  {#if editing}
    <div class="tools" transition:fly={{ y: -10, duration: $still ? 0 : 220 }}>
      <div class="fields">
        <label class="field">Your name<input type="text" placeholder="Your name" maxlength="60" spellcheck="false" value={$profile.name} oninput={e => change({ name: e.currentTarget.value })} /></label>
        <label class="field">A line about you<input type="text" placeholder="A line about you or your music" maxlength="160" value={$profile.about} oninput={e => change({ about: e.currentTarget.value })} /></label>
      </div>
      <div><h3>Letters</h3><SlidingTabs tabs={letterShapes} bind:value={() => $profile.shape, shape => change({ shape })} label="Letter shape" />
        <label class="slide">Weight<input class="slider" type="range" min="300" max="900" step="20" value={$profile.weight} style:--fill="{($profile.weight - 300) / 6}%" oninput={e => change({ weight: Number(e.currentTarget.value) })} /></label>
        <label class="slide">Movement<input class="slider" type="range" min="0" max="2.5" step=".1" disabled={$still || $profile.effect === "plain"} value={$profile.pace} style:--fill="{$profile.pace / 2.5 * 100}%" oninput={e => change({ pace: Number(e.currentTarget.value) })} /></label>
      </div>
      <div><h3>Colors</h3><SlidingTabs tabs={tints} bind:value={() => $profile.tint, tint => change({ tint })} label="Colors of the name and the frame" />
        {#if $profile.tint === "own"}
          <span class="dyes">{#each $profile.colors as color, i}<input type="color" aria-label="Color {i + 1}" value={color} oninput={e => change({ colors: $profile.colors.map((other, at) => at === i ? e.currentTarget.value : other) })} />{/each}</span>
        {/if}
        <small>For your name and the frame around your picture.</small>
      </div>
      <div class="styles" role="group" aria-label="Name effect">
        {#each Object.entries(effects) as [id, { name }] (id)}
          <button class="style" class:chosen={$profile.effect === id} aria-label={name} aria-pressed={$profile.effect === id} onpointerenter={() => trying = id} onpointerleave={() => trying = ""} onfocus={() => trying = id} onblur={() => trying = ""} onclick={() => change({ effect: id as Effect })}>
            <span class="sample" style:font-size="{Math.min(30, 190 / Math.max(5, sample.length) / { wide: .92, normal: .76, tall: .52 }[$profile.shape])}px" aria-hidden="true"><NameArt text={sample} effect={id as Effect} shape={$profile.shape} weight={$profile.weight} cover={covers[0]} inks={dyed} recolor pace={$profile.pace || 1} moving={$profile.effect === id || trying === id} /></span><small>{name}</small>
          </button>
        {/each}
      </div>
      <div><h3>Profile picture</h3>
        {#if $profile.picture}<button onclick={() => cropping = true}><Icon name="crop" />Crop…</button><button onclick={changePicture}>Change…</button><button onclick={() => removePicture(false)}>Remove</button>
        {:else}<button onclick={changePicture}><Icon name="image" />Choose…</button>{/if}
      </div>
      <div class="styles rims" role="group" aria-label="Picture frame" style={tinted}>
        {#each Object.entries(rims) as [id, name] (id)}
          <button class="style" class:chosen={$profile.rim === id} aria-label="{name} frame" aria-pressed={$profile.rim === id} onpointerenter={() => trying = id} onpointerleave={() => trying = ""} onfocus={() => trying = id} onblur={() => trying = ""} onclick={() => change({ rim: id as Rim })}>
            <span class="mini" aria-hidden="true"><PictureFrame rim={id as Rim} moving={trying === id}>{@render who(30)}</PictureFrame></span><small>{name}</small>
          </button>
        {/each}
      </div>
      <div><h3>Behind your name</h3><SlidingTabs tabs={banners} bind:value={() => scene, dress} label="Behind your name" />
        {#if scene === "picture"}<button onclick={() => choosePicture(true)}>Change…</button><button onclick={() => removePicture(true)}>Remove</button>{/if}
      </div>
      <div><h3>Badges</h3><button onclick={() => showing.set({})}><Icon name="trophy" />Choose which to show…</button></div>
      <div><h3>Your page</h3>
        {#each hidden as id (id)}<button class="chip" in:scale={{ start: .8, duration: $still ? 0 : 200 }} onclick={() => show(id)}><Icon name="add" />{parts[id].name}</button>{/each}
        <button onclick={usualTiles}><Icon name="refresh" />Original layout</button>
        <small>Drag a card below to move it. Your changes are saved as you make them.</small>
      </div>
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
{#if cropping && $profile.picture}<PictureCrop closed={() => cropping = false} />{/if}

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

  /* The circle has a size of its own. Pictures fill it and never stretch it. */
  .face { position: relative; flex: none; width: clamp(104px, 15cqi, 156px); height: clamp(104px, 15cqi, 156px); }
  .framed { margin: 0 14px 18px 18px; }
  b { font-size: clamp(38px, 5.6cqi, 58px); font-weight: 860; font-stretch: 116%; letter-spacing: -.05em; }
  .camera { position: absolute; inset: 0; border-radius: 50%; color: #fff; background: #0000008c; opacity: 0; }
  .face:hover .camera, .camera:focus-visible { opacity: 1; }
  .camera:hover:enabled { color: #fff; background: #000000ab; }
  .camera :global(svg) { width: 34px; height: 34px; }

  .words { flex: 1; min-width: 0; padding-bottom: 4px; }
  h1 { font-size: clamp(32px, 6cqi, 68px); font-weight: 860; letter-spacing: -.045em; line-height: 1; }
  .about { margin: 6px 0 0; font-size: 16px; line-height: 1.4; color: var(--text); overflow-wrap: anywhere; }
  .facts { display: flex; flex-wrap: wrap; gap: 0 8px; margin: 7px 0 0; min-height: 22px; font-size: 15px; font-weight: 540; color: color-mix(in srgb, var(--text) 82%, transparent); }
  .gems { display: flex; flex-wrap: wrap; gap: 2px; margin: 10px 0 0 -5px; padding: 0; list-style: none; }
  .gems button { padding: 4px 5px; border-radius: 12px; }
  .gems button:hover:enabled { background: none; transform: translateY(-3px) scale(1.08); }
  .customize { flex: none; margin-bottom: 6px; min-height: 44px; padding: 0 20px 0 16px; border-radius: 99px; font-weight: 700; color: var(--text); background: color-mix(in srgb, var(--text) 15%, transparent); backdrop-filter: blur(14px); }
  .customize:hover:enabled { background: color-mix(in srgb, var(--text) 25%, transparent); }
  .customize[aria-pressed=true], .customize[aria-pressed=true]:hover:enabled { background: var(--accent); color: var(--on-accent); }

  .tools { display: grid; grid-template-columns: minmax(0, 1fr); gap: 14px; margin: 4px var(--gutter) 6px; padding: 20px 20px 18px; border: 1px solid var(--line); border-radius: 18px; background: var(--surface); }
  .tools > div:not(.fields, .styles) { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 10px; min-height: 40px; }
  .fields { display: grid; grid-template-columns: minmax(0, 2fr) minmax(0, 3fr); gap: 14px; }
  .field { font-size: 14px; font-weight: 600; color: var(--text); }
  h3 { width: 132px; font-size: 14px; font-stretch: 100%; font-weight: 640; letter-spacing: 0; }
  .tools button:not(.chip, .style) { padding: 8px 14px; border-radius: 99px; }
  .styles { display: grid; grid-template-columns: repeat(auto-fill, minmax(134px, 1fr)); gap: 8px; margin-bottom: 8px; }
  .rims { grid-template-columns: repeat(auto-fill, minmax(104px, 1fr)); }
  .style { display: grid; grid-template-rows: 1fr auto; justify-items: center; gap: 8px; min-width: 0; height: 88px; padding: 10px 8px 9px; border-radius: 14px; overflow: hidden; background: var(--field); }
  .style small { font-size: 13px; font-weight: 580; }
  .style.chosen { box-shadow: inset 0 0 0 2px var(--text); }
  .style.chosen small { color: var(--text); }
  .sample { display: grid; align-items: center; min-width: 0; max-width: 100%; color: var(--text); font-weight: 860; letter-spacing: -.045em; line-height: 1; white-space: nowrap; }
  .rims .style { height: 128px; }
  .mini { position: relative; align-self: center; width: 58px; height: 58px; margin: 12px; color: var(--text); }
  .mini b { font-size: 22px; }
  .slide { display: flex; align-items: center; gap: 12px; margin-left: 10px; font-size: 14px; color: var(--muted); }
  .slide input { width: 120px; }
  .dyes { display: flex; gap: 6px; }
  .dyes input { width: 44px; height: 36px; padding: 0; border: 0; border-radius: 10px; background: none; cursor: pointer; }
  .dyes input::-webkit-color-swatch-wrapper { padding: 0; }
  .dyes input::-webkit-color-swatch { border: 2px solid var(--line); border-radius: 10px; }
  .chip { gap: 6px; padding: 7px 15px 7px 10px; border-radius: 99px; border: 1px solid color-mix(in srgb, var(--text) 20%, transparent); color: var(--text); }
  .tools :is(.chip, div > button:not(.style)) :global(svg) { width: 16px; height: 16px; }
  .tools > div > small { color: var(--muted); font-size: 13px; }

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
    .framed { margin-top: 14px; }
    .fields { grid-template-columns: minmax(0, 1fr); }
    h3 { width: 100%; }
    .words { flex-basis: 100%; order: 3; }
    .customize { margin-left: auto; }
  }
  @media(prefers-reduced-motion: reduce) { .wall { animation: none; } }
</style>
