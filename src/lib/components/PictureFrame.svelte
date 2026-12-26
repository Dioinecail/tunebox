<script lang="ts">
  import type { Snippet } from "svelte";
  import { still } from "../motion";
  import { around, at, BAT, beating, blocks, bulbs, FACE, facets, HEART, LEAF, leaves, petals, spikes, TONGUE, tongues, web, wire, type Rim } from "../rims";
  import { hear, sample } from "../spectrum";

  // A decoration around a round picture. It reaches over the edge of the box it
  // is in, so that box keeps the size of the picture.
  let { rim, moving = true, children }: { rim: Rim; /** Stands still when false. */ moving?: boolean; children: Snippet } = $props();
  const uid = $props.id();
  let live = $derived(moving && !$still);
  const over = (200 / (FACE * 2) - 1) / 2 * 100;

  const COUNT = 56;
  const bars = around(COUNT, (turn, i) => ({ turn, i }));
  let ring = $state<SVGGElement>();
  // The low notes are at the bottom and rise along both sides.
  $effect(() => {
    const node = ring;
    if (!node || !live) return;
    const stop = hear();
    const sticks = [...node.children] as SVGElement[];
    const reach = new Float32Array(COUNT);
    let frame = 0;
    function draw(now: number) {
      frame = requestAnimationFrame(draw);
      const levels = sample(now);
      for (let i = 0; i < COUNT; i++) {
        const away = Math.abs(i - COUNT / 2) / (COUNT / 2);
        const goal = levels[Math.min(levels.length - 1, Math.floor(away * 26))];
        reach[i] += (goal - reach[i]) * .22;
        const scale = .2 + .8 * reach[i] + .05 * Math.sin(now / 700 + i * .45);
        sticks[i].style.transform = `rotate(${i / COUNT * 360}deg) translateY(-76px) scaleY(${scale.toFixed(3)})`;
      }
    }
    frame = requestAnimationFrame(draw);
    return () => { cancelAnimationFrame(frame); stop(); };
  });
</script>

<span class="frame {rim}" class:live style:--over="{-over}%">
  {#if rim !== "plain"}
    <svg class="behind" viewBox="-100 -100 200 200" aria-hidden="true">
      {#if rim === "record"}
        <circle r="98" fill="#08090d" />
        {#each [76, 78.4, 80.8, 83.2, 87, 89.4, 91.8, 94.2] as r (r)}<circle {r} class="groove" />{/each}
        <circle r="98" fill="none" stroke="#fff" stroke-opacity=".2" stroke-width=".8" />
      {:else if rim === "sound"}
        <g bind:this={ring} class="sticks">{#each bars as { turn, i } (i)}<rect x="-2" y="-22" width="4" height="22" rx="2" style:transform="rotate({turn}deg) translateY(-76px) scaleY({.3 + .16 * Math.sin(i * 1.7) + .14 * Math.sin(i * .6)})" style:--hue={Math.abs(i - COUNT / 2) / (COUNT / 2)} />{/each}</g>
      {:else if rim === "gem"}
        {#each facets as { d, light }, i (i)}<path {d} class="facet" style:--light="{Math.round(light * 100)}%" />{/each}
      {:else if rim === "flower"}
        <g class="spin">
          {#each petals as { turn, size } (turn)}<path class="petal" d="M-17-64C-25-90-10-99 0-99S25-90 17-64Z" transform="rotate({turn}) scale({size})" class:odd={size < 1} />{/each}
        </g>
      {:else if rim === "flame"}
        <defs><linearGradient id="{uid}-fire" x1="0" y1="1" x2="0" y2="0"><stop stop-color="#ffd34d" /><stop offset=".45" stop-color="#ff8a1f" /><stop offset="1" stop-color="#e02b12" /></linearGradient></defs>
        <circle r="77" fill="#ffd34d" />
        {#each tongues as { turn, tall, wait, i } (i)}<g transform="rotate({turn}) translate(0 -75)"><g class="tongue" style:--wait={wait}><path d={TONGUE} transform="scale({1.18} {tall * 1.2})" fill="url(#{uid}-fire)" /></g></g>{/each}
      {:else if rim === "ice"}
        {#each spikes as { left, right, i } (i)}<path d={left} fill="#e9f8ff" /><path d={right} fill="#8fcdf2" />{/each}
        <circle r="76" fill="#f4fcff" />
      {:else if rim === "pixel"}
        {#each blocks as { x, y, i } (i)}<rect {x} {y} width="8.3" height="8.3" class="block" style:--part={i % 3} style:--wait={i / blocks.length} />{/each}
      {:else if rim === "orbit"}
        <circle r="75" class="edge" />
        <g transform="rotate(-24)"><ellipse rx="97" ry="30" class="path" /><circle r="8" fill="var(--accent)" class="moon" /><circle r="5.2" fill="var(--secondary)" class="moon late" /></g>
      {:else if rim === "spooky"}
        <defs><radialGradient id="{uid}-moon"><stop offset=".7" stop-color="#ff7a18" stop-opacity=".75" /><stop offset="1" stop-color="#7b2ff7" stop-opacity="0" /></radialGradient></defs>
        <circle r="99" fill="url(#{uid}-moon)" /><circle r="76" fill="#1a0b24" />
      {:else if rim === "glow"}{:else}
        <circle r="76" class="edge" />
      {/if}
    </svg>
  {/if}
  {#if rim === "glow"}<i class="halo-ring blur"></i><i class="halo-ring"></i>{/if}
  <span class="face">{@render children()}</span>
  {#if rim !== "plain"}
    <svg class="front" viewBox="-100 -100 200 200" aria-hidden="true">
      {#if rim === "record"}
        <circle r="73" fill="none" stroke="#08090d" stroke-width="3" />
        <path class="sheen" d="M{at(98, 18).join(' ')}A98 98 0 0 1 {at(98, 52).join(' ')}L{at(74, 48).join(' ')}A74 74 0 0 0 {at(74, 22).join(' ')}ZM{at(98, 200).join(' ')}A98 98 0 0 1 {at(98, 232).join(' ')}L{at(74, 228).join(' ')}A74 74 0 0 0 {at(74, 204).join(' ')}Z" />
      {:else if rim === "gem"}<circle r="73" fill="none" stroke="#fff" stroke-opacity=".75" stroke-width="1.6" />
      {:else if rim === "laurel"}
        <defs><linearGradient id="{uid}-gold" x1="0" y1="0" x2="1" y2="1"><stop stop-color="#fff0b0" /><stop offset=".5" stop-color="#eeb53a" /><stop offset="1" stop-color="#9a5b0c" /></linearGradient></defs>
        {#each [-1, 1] as side (side)}<path class="stem" d="M{at(84, side * 176).join(' ')}A84 84 0 0 {side > 0 ? 0 : 1} {at(84, side * 34).join(' ')}" />{/each}
        {#each leaves as { turn, radius, lean, size, side }, i (i)}
          {@const [x, y] = at(radius, turn)}
          <g transform="translate({x.toFixed(1)} {y.toFixed(1)}) rotate({turn + (side > 0 ? -90 : 90) + lean})"><path class="leaf" style:--wait={i % 18 / 18} d={LEAF} transform="scale({size * 1.05})" fill="url(#{uid}-gold)" /></g>
        {/each}
        <path d="M0 78 4 87 14 88 6.5 94.5 9 104 0 99-9 104-6.5 94.5-14 88-4 87Z" transform="translate(0 -4) scale(.86)" fill="url(#{uid}-gold)" />
      {:else if rim === "crown"}
        <defs><linearGradient id="{uid}-gold" x1="0" y1="0" x2="0" y2="1"><stop stop-color="#fff0b0" /><stop offset=".55" stop-color="#eeb53a" /><stop offset="1" stop-color="#a5660f" /></linearGradient></defs>
        <g transform="rotate(24) translate(0 -73)"><g class="crown-sway">
          <path d="M-33 6-38-23-19-9 0-32 19-9 38-23 33 6Q0 14-33 6Z" fill="url(#{uid}-gold)" stroke="#7a4604" stroke-width="1.2" stroke-linejoin="round" />
          <path d="M-32.5 2Q0 10 32.5 2L33 6Q0 14-33 6Z" fill="#8a4f08" fill-opacity=".45" />
          <circle cx="-38" cy="-24" r="4" class="jewel one" /><circle cy="-33" r="4.6" class="jewel" /><circle cx="38" cy="-24" r="4" class="jewel one" />
          <path d="M0-12 5-5 0 3-5-5Z" class="jewel two" /><circle cx="-17" cy="-1" r="2.6" class="jewel" /><circle cx="17" cy="-1" r="2.6" class="jewel" />
        </g></g>
      {:else if rim === "flower" || rim === "flame"}<circle r="73.5" fill="none" stroke={rim === "flame" ? "#5a1005" : "var(--accent)"} stroke-width="3" />
      {:else if rim === "ice"}
        {#each [[-62, 1], [38, .8], [128, .62], [205, .72]] as [turn, size] (turn)}
          {@const [x, y] = at(80, turn)}
          <g transform="translate({x} {y}) scale({size})"><path class="flake" d="M0-15V15M-13-7.5 13 7.5M-13 7.5 13-7.5M-4-12 0-8 4-12M-4 12 0 8 4 12M-12.4 2.5-7 4-8.4 9.5M12.4-2.5 7-4 8.4-9.5M-12.4-2.5-7-4-8.4-9.5M12.4 2.5 7 4 8.4 9.5" /></g>
        {/each}
      {:else if rim === "orbit"}
        <!-- What is in front of the picture. The rest is drawn behind it. -->
        <defs><clipPath id="{uid}-near"><rect x="-120" width="240" height="60" /></clipPath></defs>
        <g transform="rotate(-24)"><g clip-path="url(#{uid}-near)"><path class="path near" d="M-97 0A97 30 0 0 0 97 0" /><circle r="8" fill="var(--accent)" class="moon" /><circle r="5.2" fill="var(--secondary)" class="moon late" /></g></g>
      {:else if rim === "hearts"}
        {#each beating as { turn, size, wait, i } (i)}
          {@const [x, y] = at(83, turn)}
          <g transform="translate({x.toFixed(1)} {y.toFixed(1)}) rotate({turn * .16 - 28 + wait * 30}) scale({size * 1.25})"><path class="heart" class:pale={i % 3 === 1} style:--wait={wait} d={HEART} /></g>
        {/each}
      {:else if rim === "spooky"}
        <circle r="73" fill="none" stroke="#ff7a18" stroke-width="2.4" />
        <path d={web} class="web" />
        <g transform="translate(70 -58) rotate(14)"><g class="bat"><path d={BAT} transform="scale(1.25)" /></g></g>
        <g transform="translate(88 -18) rotate(-10)"><g class="bat late"><path d={BAT} transform="scale(.75)" /></g></g>
        <g transform="translate(58 70)">
          <path d="M-2-17C-3-23 0-26 5-27L6-23C3-22 2-20 2.5-17Z" fill="#4f7a2a" />
          <ellipse cx="-11" rx="13" ry="16.5" fill="#e8650f" /><ellipse cx="11" rx="13" ry="16.5" fill="#e8650f" /><ellipse rx="12" ry="18" fill="#ff8426" />
          <path class="grin" d="M-12-3-7-10-2-3ZM12-3 7-10 2-3ZM-14 3-8 5-5 2-1 6 3 2 7 5 14 3C11 12 5 14 0 14S-11 12-14 3Z" />
        </g>
      {:else if rim === "lights"}
        <path d={wire} class="wire" />
        {#each bulbs as { turn, i } (i)}
          {@const [x, y] = at(83, turn)}
          <g transform="translate({x.toFixed(1)} {y.toFixed(1)}) rotate({turn})"><rect x="-2.4" y="1" width="4.8" height="5" rx="1" fill="#2b5a46" /><path class="bulb" d="M0-13C6-7 5.5 1 0 2-5.5 1-6-7 0-13Z" fill={["#ff4d5e", "#ffd15c", "#4fd18b", "#5aa9ff"][i % 4]} style:--wait={i % 4 / 4} /></g>
        {/each}
        <g transform="translate(0 84)"><path d="M-2 0C-10-12-24-12-23-1S-9 9-2 2ZM2 0C10-12 24-12 23-1S9 9 2 2Z" fill="#d5263c" /><path d="M-2 2-10 15-4 14 0 5 4 14 10 15 2 2Z" fill="#a3152b" /><circle r="4.6" fill="#f0485c" cy="1" /></g>
      {/if}
    </svg>
  {/if}
</span>

<style>
  .frame { position: absolute; inset: 0; display: block; }
  .face { position: absolute; inset: 0; container-type: size; display: grid; place-items: center; border-radius: 50%; overflow: hidden; background: linear-gradient(145deg, var(--raised), var(--bg)); }
  .frame::before { content: ""; position: absolute; inset: 2%; border-radius: 50%; box-shadow: 0 18px 44px var(--shadow); }
  .plain .face { box-shadow: 0 0 0 4px color-mix(in srgb, var(--text) 92%, transparent); }
  svg { position: absolute; inset: var(--over); width: auto; height: auto; overflow: visible; pointer-events: none; }
  .edge { fill: color-mix(in srgb, var(--text) 92%, transparent); }

  .halo-ring { position: absolute; inset: -6%; border-radius: 50%; background: conic-gradient(var(--primary), var(--secondary), var(--accent), var(--primary)); }
  .blur { filter: blur(14px); opacity: .8; inset: -8%; }
  .live .halo-ring { animation: turn 9s linear infinite; }

  .groove { fill: none; stroke: #fff; stroke-opacity: .085; stroke-width: .9; }
  .sheen { fill: #fff; fill-opacity: .15; }
  .sticks rect { transform-origin: 0 0; transform-box: view-box; fill: color-mix(in oklab, var(--accent), var(--primary) calc(var(--hue) * 100%)); }
  .facet { fill: color-mix(in oklab, color-mix(in oklab, var(--primary) 34%, #fff) var(--light), color-mix(in oklab, var(--primary) 72%, #000)); stroke: #ffffff4d; stroke-width: .5; stroke-linejoin: round; }
  .petal { fill: var(--secondary); stroke: color-mix(in oklab, var(--secondary) 66%, #000); stroke-width: .8; }
  .petal.odd { fill: color-mix(in oklab, var(--secondary) 62%, #fff); }
  .live .spin { animation: turn 60s linear infinite; }
  .tongue { transform-origin: 0 6px; }
  .live .tongue { animation: lick 1.5s calc(var(--wait) * -1.5s) ease-in-out infinite alternate; }
  .block { fill: color-mix(in oklab, var(--accent), var(--primary) calc(var(--part) * 50%)); }
  .live .block { animation: march 4s calc(var(--wait) * -4s) ease-in-out infinite; }
  .stem { fill: none; stroke: #b9791c; stroke-width: 1.8; stroke-linecap: round; }
  .leaf { stroke: #7a4604; stroke-width: .6; }
  .live .crown-sway { animation: sway 5s ease-in-out infinite alternate; transform-origin: 0 6px; }
  .jewel { fill: var(--secondary); stroke: #fff; stroke-opacity: .7; stroke-width: .8; }
  .jewel.one { fill: var(--primary); }
  .jewel.two { fill: var(--accent); }
  .flake { fill: none; stroke: #fff; stroke-width: 2.4; stroke-linecap: round; stroke-linejoin: round; filter: drop-shadow(0 1px 2px #1f5f90); }
  .path { fill: none; stroke: color-mix(in srgb, var(--primary) 80%, var(--text)); stroke-width: 1.6; stroke-opacity: .6; }
  .path.near { stroke-opacity: 1; }
  .moon { offset-path: path("M97 0A97 30 0 0 1-97 0A97 30 0 0 1 97 0"); offset-rotate: 0deg; offset-distance: 14%; }
  .moon.late { offset-distance: 58%; }
  .live .moon { animation: circle 11s -3s linear infinite; }
  .live .moon.late { animation: circle 17s -11s linear infinite; }
  .heart { fill: #ff4d7e; stroke: #fff; stroke-width: 1.1; }
  .heart.pale { fill: #ffb3c7; }
  .live .heart { animation: beat 2.6s calc(var(--wait) * -2.6s) ease-in-out infinite; }
  .web { fill: none; stroke: #fff; stroke-opacity: .8; stroke-width: 1.1; stroke-linecap: round; }
  .bat { fill: #17091f; stroke: #b06bff; stroke-width: 1; }
  .live .bat { animation: flap 3.4s ease-in-out infinite alternate; }
  .live .bat.late { animation-duration: 2.7s; animation-delay: -1s; }
  .grin { fill: #ffe27a; }
  .live .grin { animation: flicker 3.6s ease-in-out infinite alternate; }
  .wire { fill: none; stroke: #2b5a46; stroke-width: 1.8; }
  .live .bulb { animation: shine 3.2s calc(var(--wait) * -3.2s) ease-in-out infinite alternate; }
  @keyframes turn { to { transform: rotate(1turn); } }
  @keyframes lick { from { transform: scale(1, .84) skewX(-7deg); } to { transform: scale(.94, 1.12) skewX(7deg); } }
  @keyframes march { 50% { opacity: .45; } }
  @keyframes sway { from { transform: rotate(-3deg); } to { transform: rotate(3deg); } }
  @keyframes circle { from { offset-distance: 0%; } to { offset-distance: 100%; } }
  @keyframes beat { 0%, 60%, 100% { transform: scale(1); } 75% { transform: scale(1.2); } }
  @keyframes flap { from { transform: translate(0, 3px) scaleY(.82); } to { transform: translate(-4px, -4px) scaleY(1.1); } }
  @keyframes flicker { from { fill: #ffc23d; } to { fill: #fff2b0; } }
  @keyframes shine { from { filter: brightness(.62); } to { filter: brightness(1.18); } }
</style>
