<script module lang="ts">
  import { chance } from "../rims";
  const STARS = Array.from({ length: 150 }, (_, i) => ({ x: chance(i) * 1000, y: chance(i + 200) ** 1.3 * 320, r: .8 + chance(i + 400) ** 4 * 2.6, group: i % 4 }));
  const DOTS = Array.from({ length: 13 * 44 }, (_, i) => {
    const row = i % 13, column = Math.floor(i / 13);
    const x = column * 23 + (row % 2) * 11.5, y = row * 25;
    // Large at the lower right, and gone before the upper left.
    const r = (x / 1000 * .75 + y / 300 * .5 - .28) * 15;
    return { x, y, r: Math.min(12.5, r) };
  }).filter(dot => dot.r > .7);
  const wave = (y: number, high: number) => `M0 ${y}Q150 ${y - high} 300 ${y}T600 ${y}T900 ${y}T1200 ${y}V300H0Z`;
  const WAVES = [wave(84, 76), wave(122, 60), wave(166, 48), wave(212, 36)];
</script>

<script lang="ts">
  import { fade } from "svelte/transition";
  import { still } from "../motion";
  import type { Banner, Spot } from "../profile";
  import { isScene } from "../scenery";
  import Cover from "./Cover.svelte";
  import Scenery from "./Scenery.svelte";

  // What is behind the listener's name. It fills whatever it is in, from the
  // page itself down to a tile in the editor.
  let { scene, covers, favorite, image = "", spot, small = false, moving = true, shaded = false }: {
    scene: Banner;
    /** Songs whose covers are used, the most played first. */
    covers: number[];
    /** The picture of the most played album. */
    favorite: string; image?: string; spot?: Spot;
    /** Draws fewer things. */
    small?: boolean; moving?: boolean;
    /** Darker, or lighter by day, where a name is written on top. */
    shaded?: boolean;
  } = $props();
  const uid = $props.id();
  let across = $derived(small ? 5 : 9);
  let wall = $derived(covers.length > 3 ? Array.from({ length: across * 3 }, (_, i) => covers[(i + Math.floor(i / across) * 4) % covers.length]) : []);
  // Something else until there is a picture or enough covers.
  let wanted = $derived(scene === "picture" && !image ? "covers" : scene);
  let shown = $derived(wanted === "covers" && !wall.length ? "favorite" : wanted);
  let drawn = $derived(shown === "favorite" && !favorite ? "colors" : shown);
  let place = $derived(spot && `${spot.x * 100}% ${spot.y * 100}%`);
</script>

<div class="scenes" class:live={moving && !$still} class:small>
  {#key drawn}
    <div class="scene {isScene(drawn) ? "" : drawn}" in:fade={{ duration: $still || small ? 0 : 600 }} out:fade={{ duration: $still || small ? 0 : 300 }}>
      {#if drawn === "picture"}<img src={image} alt="" draggable="false" style:object-position={place} style:transform-origin={place} style:transform={spot && `scale(${spot.zoom})`} />
      {:else if drawn === "covers"}<div class="wall" style:--across={across}>{#each wall as id, i (i)}<span><Cover {id} fill large={!small} /></span>{/each}</div>
      {:else if drawn === "favorite"}<img class="soft" src={favorite} alt="" draggable="false" />
      {:else if isScene(drawn)}<Scenery id={drawn} {small} moving={moving && !$still} />
      {:else if drawn === "waves"}
        {#each WAVES as d, i (i)}<svg class="wave" viewBox="0 0 1200 300" preserveAspectRatio="none" style:--i={i}><path {d} /></svg>{/each}
      {:else if drawn === "records"}
        {#each Array.from({ length: small ? 4 : 10 }) as _, i (i)}
          <span class="record" style:--i={i}><i>{#if covers.length}<Cover id={covers[i % covers.length]} fill large={!small} />{/if}</i></span>
        {/each}
      {:else if drawn === "stars"}
        <svg viewBox="0 0 1000 320" preserveAspectRatio="xMaxYMid slice">
          <defs><mask id="{uid}-moon"><circle cx="820" cy="92" r="40" fill="#fff" /><circle cx="802" cy="80" r="35" /></mask></defs>
          {#each [0, 1, 2, 3] as group (group)}<g style:--i={group}>{#each STARS as star}{#if star.group === group}<circle cx={star.x} cy={star.y} r={star.r} />{/if}{/each}</g>{/each}
          <circle cx="820" cy="92" r="40" mask="url(#{uid}-moon)" fill="#fff6dc" />
        </svg>
      {:else if drawn === "sunset"}<div class="sun"></div><div class="ground"><i></i></div>
      {:else if drawn === "dots"}
        <svg viewBox="0 0 1000 300" preserveAspectRatio="xMaxYMax slice">
          <defs><linearGradient id="{uid}-dots" x2="1000" gradientUnits="userSpaceOnUse"><stop stop-color="var(--secondary)" /><stop offset=".9" stop-color="var(--accent)" /></linearGradient></defs>
          <g fill="url(#{uid}-dots)">{#each DOTS as dot}<circle cx={dot.x} cy={dot.y} r={dot.r} />{/each}</g>
        </svg>
      {/if}
    </div>
  {/key}
  {#if shaded}<div class="shade" class:records-shade={drawn === "records"} class:painted-shade={isScene(drawn)}></div>{/if}
</div>

<style>
  .scenes, .scene, .scene > svg { position: absolute; inset: 0; }
  .scenes { isolation: isolate; overflow: hidden; container-type: size; }
  .scene > svg { width: 100%; height: 100%; }
  img { width: 100%; height: 100%; object-fit: cover; object-position: 50% 40%; }
  .soft { scale: 1.3; filter: blur(clamp(8px, 3cqw, 34px)) saturate(1.3) brightness(.8); }
  .shade { position: absolute; inset: 0; z-index: 20; transition: opacity .2s;
    background: linear-gradient(78deg, color-mix(in srgb, var(--bg) 88%, transparent) 6%, color-mix(in srgb, var(--bg) 34%, transparent) 70%), linear-gradient(transparent 20%, color-mix(in srgb, var(--bg) 82%, transparent) 88%); }
  /* Records are dark already, so they can shine. Dark letters still need the wash. */
  .records-shade { --near: light-dark(color-mix(in srgb, var(--bg) 92%, transparent), color-mix(in srgb, var(--bg) 66%, transparent)); --mid: light-dark(color-mix(in srgb, var(--bg) 84%, transparent), color-mix(in srgb, var(--bg) 58%, transparent));
    background: linear-gradient(90deg, var(--near), var(--mid) min(60%, 560px), transparent min(86%, 860px)), linear-gradient(transparent 52%, color-mix(in srgb, var(--bg) 70%, transparent)); }
  /* The painted ones have dark places of their own. */
  .painted-shade { --near: light-dark(color-mix(in srgb, var(--bg) 90%, transparent), color-mix(in srgb, var(--bg) 62%, transparent)); --mid: light-dark(color-mix(in srgb, var(--bg) 74%, transparent), color-mix(in srgb, var(--bg) 38%, transparent));
    background: linear-gradient(90deg, var(--near), var(--mid) min(46%, 460px), transparent min(76%, 760px)), linear-gradient(transparent 52%, color-mix(in srgb, var(--bg) 66%, transparent)); }
  /* In a narrow window the words reach all the way across. */
  @container (max-width: 560px) { .painted-shade { background: linear-gradient(transparent 6%, var(--mid) 46%, var(--near) 64%); } }
  .colors { background: radial-gradient(60% 120% at 82% 0, color-mix(in oklab, var(--primary) 78%, var(--bg)), transparent), radial-gradient(50% 110% at 46% 10%, color-mix(in oklab, var(--secondary) 62%, var(--bg)), transparent), radial-gradient(44% 100% at 100% 90%, color-mix(in oklab, var(--accent) 46%, var(--bg)), transparent); }

  /* A slanted wall of covers that slowly passes by. */
  .wall { position: absolute; top: 50%; left: 50%; width: max(150cqw, 1300px); display: grid; grid-template-columns: repeat(var(--across), 1fr); gap: 14px; translate: -50% -50%; rotate: -9deg; }
  .small .wall { width: 150cqw; gap: 3cqw; }
  .live .wall { animation: pass 90s ease-in-out infinite alternate; }
  .wall span { position: relative; aspect-ratio: 1; border-radius: 12px; overflow: hidden; }
  .small .wall span { border-radius: 2cqw; }
  .wall span :global(span), .record :global(span) { width: 100%; height: 100%; border-radius: 0; }
  @keyframes pass { from { transform: translateX(5%); } to { transform: translateX(-5%); } }

  .waves { background: linear-gradient(120deg, color-mix(in oklab, var(--primary) 26%, var(--bg)), color-mix(in oklab, var(--secondary) 34%, var(--bg))); }
  .scene > .wave { width: 200%; }
  .wave { fill: color-mix(in oklab, color-mix(in oklab, var(--primary), var(--secondary) calc(var(--i) * 33%)) calc(72% + var(--i) * 9%), var(--bg)); }
  .live .wave { animation: roll calc(34s - var(--i) * 6s) linear infinite; }
  .live .wave:nth-child(even) { animation-direction: reverse; }
  @keyframes roll { to { transform: translateX(-50%); } }

  .records { background: linear-gradient(100deg, var(--bg), color-mix(in oklab, var(--primary) 40%, var(--bg)) 60%, color-mix(in oklab, var(--secondary) 46%, var(--bg))); }
  .record { position: absolute; top: -12cqh; right: calc(-34cqh + var(--i) * 74cqh); z-index: calc(10 - var(--i)); display: grid; place-items: center; height: 124cqh; aspect-ratio: 1; border-radius: 50%; box-shadow: 0 0 5cqh #0009;
    background: conic-gradient(from 20deg, #fff0 8%, #ffffff2b 14%, #fff0 20% 58%, #ffffff2b 64%, #fff0 70%), repeating-radial-gradient(#101013 0 .9cqh, #1e1e23 1.2cqh 1.8cqh); }
  .record i { position: relative; width: 40%; aspect-ratio: 1; border-radius: 50%; overflow: hidden; background: linear-gradient(135deg, var(--primary), var(--secondary)); }
  .live .record i { animation: spin 40s linear infinite; }
  @keyframes spin { to { rotate: 1turn; } }

  .stars { background: radial-gradient(70% 90% at 78% 110%, color-mix(in oklab, var(--primary) 52%, #0b1026), transparent), radial-gradient(60% 80% at 20% 115%, color-mix(in oklab, var(--secondary) 40%, #0b1026), transparent), linear-gradient(#05060f, #10132c); }
  .stars g { fill: #fff; }
  .live.scenes .stars g { animation: twinkle 5.5s calc(var(--i) * -1.7s) ease-in-out infinite alternate; }
  @keyframes twinkle { from { opacity: 1; } to { opacity: .34; } }

  .sunset { background: linear-gradient(color-mix(in oklab, var(--primary) 30%, #0a0716), color-mix(in oklab, var(--secondary) 62%, #160a22) 52%); }
  .sun { position: absolute; left: 72%; bottom: 46%; height: 60cqh; aspect-ratio: 1; translate: -50% 26%; border-radius: 50%; background: linear-gradient(var(--accent), var(--secondary) 84%);
    mask: linear-gradient(#000 48%, transparent 48% 51%, #000 51% 60%, transparent 60% 64.5%, #000 64.5% 72%, transparent 72% 78%, #000 78%); }
  .ground { position: absolute; inset: 54% 0 0; overflow: hidden; perspective: 40cqh; perspective-origin: 50% 0; border-top: 1px solid color-mix(in oklab, var(--accent) 60%, var(--secondary)); background: color-mix(in oklab, var(--primary) 16%, #0a0716); }
  .ground i { --cell: 7cqh; position: absolute; inset: calc(var(--cell) * -1) -60% -70%; transform-origin: 50% 0; transform: rotateX(58deg); opacity: .75;
    background: repeating-linear-gradient(var(--primary) 0 1.5px, transparent 1.5px var(--cell)), repeating-linear-gradient(90deg, var(--primary) 0 1.5px, transparent 1.5px var(--cell)); }
  .live .ground i { animation: drive 2.6s linear infinite; }
  @keyframes drive { from { transform: rotateX(58deg); } to { transform: rotateX(58deg) translateY(var(--cell)); } }

  .dots { background: linear-gradient(115deg, color-mix(in oklab, var(--primary) 26%, var(--bg)), color-mix(in oklab, var(--primary) 72%, var(--bg))); }
</style>
