<script lang="ts">
  import type { Backdrop } from "../backdrops";
  import { still } from "../motion";
  import { BAT, HEART } from "../rims";

  // Decorations that hang in front of a recap, at the edges of the window.
  let { backdrop, burst = false }: { backdrop: Backdrop; /** Throws confetti. */ burst?: boolean } = $props();
  const chance = (i: number) => { const n = Math.sin(i * 78.233 + 3.7) * 43758.5453; return n - Math.floor(n); };
  const bits = Array.from({ length: 90 }, (_, i) => ({ x: chance(i) * 100, wait: chance(i + 100) * 1.6, fall: 3 + chance(i + 200) * 2.6, drift: (chance(i + 300) - .5) * 26, turn: chance(i + 400) * 4 - 2, i }));
  const bats = [{ y: 17, wait: 0, time: 13, size: 1.5 }, { y: 28, wait: -5, time: 17, size: 1 }, { y: 11, wait: -9, time: 15, size: .8 }, { y: 36, wait: -13, time: 21, size: 1.2 }];
  // Things that come down slowly, mostly at the sides where no words are.
  const LEAF = "M0 11C-1 7-1 5 0 3-3 5-6 6-9 5-8 3-8 2-10 0-7 0-6-1-5-3-7-4-7-6-6-8-3-7-2-6-1-4-1-7-1-9 0-11 1-9 1-7 1-4 2-6 3-7 6-8 7-6 7-4 5-3 6-1 7 0 10 0 8 2 8 3 9 5 6 6 3 5 0 3 1 5 1 7 0 11Z";
  const PETAL = "M0 10C-9 6-10-4-5-9-3-7-1-7 0-6 2-8 4-8 6-9 10-3 8 6 0 10Z";
  const FLAKE = "M-6 0A6 6 0 1 0 6 0 6 6 0 1 0-6 0Z";
  const showers: Partial<Record<Backdrop, { shape: string; count: number; size: number; colors: string[] }>> = {
    patch: { shape: LEAF, count: 14, size: 26, colors: ["#e8590c", "#c92f1c", "#f2a81d", "#8f3b1b"] },
    knit: { shape: FLAKE, count: 26, size: 22, colors: ["#fffaf0"] },
    letter: { shape: PETAL, count: 12, size: 22, colors: ["#c81e4a", "#e8557c", "#8e1034"] }
  };
  let shower = $derived(showers[backdrop]);
  const side = (i: number) => i % 3 === 2 ? 20 + chance(i + 50) * 60 : i % 3 ? 80 + chance(i + 50) * 20 : chance(i + 50) * 20;
  const WAVE = 110;
  const lamps = Array.from({ length: 26 }, (_, i) => i);
  // A cobweb: threads from the corner with rounds that sag between them.
  const threads = [0, 16, 34, 54, 74, 90];
  const spot = (radius: number, turn: number) => `${(Math.cos(turn / 180 * Math.PI) * radius).toFixed(1)} ${(Math.sin(turn / 180 * Math.PI) * radius).toFixed(1)}`;
  const web = threads.map(turn => `M0 0L${spot(220, turn)}`).join("") + [48, 84, 124, 168, 208].map(radius =>
    threads.slice(1).map((turn, i) => `M${spot(radius, threads[i])}Q${spot(radius * .82, (threads[i] + turn) / 2)} ${spot(radius, turn)}`).join("")).join("");
</script>

<div class="festoon" class:quiet={$still} aria-hidden="true">
  {#if backdrop === "spooky"}
    <svg class="web" viewBox="0 0 230 230"><path d={web} /></svg>
    <svg class="web right" viewBox="0 0 230 230"><path d={web} /><g class="spider"><path d="M0-90V0" /><circle r="7" cy="6" /><circle r="4.4" cy="-3" /><path d="M-6 2-15-4-18 4M-6 5-17 5-19 14M-6 9-14 15-13 23M6 2 15-4 18 4M6 5 17 5 19 14M6 9 14 15 13 23" /></g></svg>
    {#each bats as { y, wait, time, size }, i (i)}
      <span class="flight" style:top="{y}%" style:--time="{time}s" style:--wait="{wait}s"><svg viewBox="-22 -12 44 24" style:width="{size * 46}px"><path d={BAT} /></svg></span>
    {/each}
  {:else if backdrop === "holidays"}
    <svg class="lamps" viewBox="0 0 {lamps.length * WAVE / 2} 90" preserveAspectRatio="xMinYMin slice" height="90" width={lamps.length * WAVE / 2}>
      <path d="M0 6{lamps.map(() => `q${WAVE / 2} 42 ${WAVE} 0`).join('')}" />
      {#each lamps as i (i)}
        {@const t = (i % 2) * .5 + .25}
        <g transform="translate({(i + .5) * WAVE / 2} {6 + 84 * t * (1 - t)}) rotate({i % 2 ? -8 : 8})"><rect x="-4" y="-1" width="8" height="8" rx="1.5" /><path class="lamp" style:fill={["#ff4d5e", "#ffd15c", "#4fd18b", "#5aa9ff", "#d98bff"][i % 5]} style:--wait={i % 5 / 5} d="M0 30C-10 21-9 7 0 6 9 7 10 21 0 30Z" /></g>
      {/each}
    </svg>
  {:else if backdrop === "valentine"}
    {#each Array.from({ length: 9 }) as _, i (i)}<span class="up" style:left="{i < 5 ? 2 + i * 5 : 78 + (i - 5) * 6}%" style:--time="{9 + chance(i) * 7}s" style:--wait="{-chance(i + 9) * 14}s" style:--drift="{(chance(i + 20) - .5) * 60}px"><svg viewBox="-11 -11 22 22" style:width="{20 + chance(i + 5) * 26}px"><path d={HEART} /></svg></span>{/each}
  {:else if backdrop === "tape"}
    <span class="deck">PLAY <svg viewBox="0 0 10 12"><path d="M0 0 10 6 0 12Z" /></svg></span>
  {:else if shower}
    {#each Array.from({ length: shower.count }) as _, i (i)}<span class="down" style:left="{side(i)}%" style:--time="{11 + chance(i) * 9}s" style:--wait="{-chance(i + 9) * 20}s" style:--drift="{(chance(i + 20) - .5) * 130}px" style:--turn="{(chance(i + 40) - .5) * 2}turn" style:--rest="{chance(i + 70) * 90}%"><svg viewBox="-12 -12 24 24" style:width="{shower.size * (.6 + chance(i + 5) * .8)}px"><path d={shower.shape} fill={shower.colors[i % shower.colors.length]} /></svg></span>{/each}
  {/if}
  {#if burst && !$still}
    {#each bits as { x, wait, fall, drift, turn, i } (i)}<i style:left="{x}%" style:--wait="{wait}s" style:--fall="{fall}s" style:--drift="{drift}vw" style:--turn="{turn}turn" style:background={["var(--primary)", "var(--accent)", "var(--text)"][i % 3]} class:thin={i % 2}></i>{/each}
  {/if}
</div>

<style>
  .festoon { position: absolute; inset: 0; overflow: hidden; pointer-events: none; }
  .web { position: absolute; top: 0; left: 0; width: clamp(110px, 21vmin, 220px); opacity: .5; }
  .web.right { left: auto; right: 0; width: clamp(90px, 17vmin, 180px); transform: scaleX(-1); overflow: visible; }
  .web path { fill: none; stroke: var(--text); stroke-width: 1.4; }
  .spider { transform: translate(120px, 190px); animation: dangle 7s ease-in-out infinite alternate; }
  .spider circle { fill: var(--text); }
  @keyframes dangle { from { transform: translate(120px, 150px); } to { transform: translate(120px, 236px); } }
  .flight { position: absolute; left: 0; animation: cross var(--time) var(--wait) linear infinite; }
  .flight svg { display: block; animation: flutter .5s ease-in-out infinite alternate; }
  .flight path { fill: #0b0412; stroke: color-mix(in srgb, var(--accent) 70%, transparent); stroke-width: .8; }
  @keyframes cross { 0% { transform: translate(-12vw, 0); } 25% { transform: translate(24vw, 5vh); } 50% { transform: translate(52vw, -4vh); } 75% { transform: translate(80vw, 4vh); } 100% { transform: translate(112vw, -5vh); } }
  @keyframes flutter { from { transform: scaleY(.62); } to { transform: scaleY(1.08); } }
  .lamps { position: absolute; top: 0; left: 0; overflow: visible; }
  .lamps > path { fill: none; stroke: #133b2d; stroke-width: 2.4; }
  .lamps rect { fill: #133b2d; }
  .lamp { filter: brightness(.7); animation: glow 3.4s calc(var(--wait) * -3.4s) ease-in-out infinite alternate; }
  @keyframes glow { to { filter: brightness(1.15) drop-shadow(0 0 7px currentColor); } }
  .up { position: absolute; bottom: -60px; animation: rise var(--time) var(--wait) linear infinite; }
  .up svg { display: block; }
  .up path { fill: var(--primary); stroke: #fff; stroke-width: .8; }
  @keyframes rise { from { transform: translate(0, 0) rotate(-12deg); } 50% { transform: translate(var(--drift), -55vh) rotate(12deg); } to { transform: translate(0, -112vh) rotate(-10deg); } }
  .down { position: absolute; top: -50px; animation: settle var(--time) var(--wait) linear infinite; }
  .down svg { display: block; }
  @keyframes settle { from { transform: translate(0, 0) rotate(0); } 25% { transform: translate(var(--drift), 28vh) rotate(calc(var(--turn) * .3)); } 50% { transform: translate(0, 56vh) rotate(calc(var(--turn) * .4)); } 75% { transform: translate(var(--drift), 84vh) rotate(calc(var(--turn) * .8)); } to { transform: translate(0, calc(100vh + 100px)) rotate(var(--turn)); } }
  .deck { position: absolute; bottom: 20px; left: 26px; display: flex; align-items: center; gap: 9px; font: 700 21px/1 Consolas, monospace; letter-spacing: .06em; color: #fff; text-shadow: 2px 0 color-mix(in srgb, var(--primary) 80%, transparent), -2px 0 color-mix(in srgb, var(--accent) 70%, transparent); animation: blink 2.4s steps(1) infinite; }
  .deck svg { width: 14px; fill: currentColor; }
  @keyframes blink { 70% { opacity: 0; } }
  i { position: absolute; top: -24px; width: 11px; height: 15px; border-radius: 2px; animation: fall var(--fall) var(--wait) cubic-bezier(.3, .2, .6, 1) both; }
  .thin { width: 6px; height: 20px; }
  @keyframes fall { from { transform: translate(0, 0) rotate(0) rotateX(0); } to { transform: translate(var(--drift), 112vh) rotate(var(--turn)) rotateX(3turn); } }
  /* Without motion the decorations simply hang there. */
  .quiet .flight { left: 12%; }
  .quiet .flight:nth-of-type(even) { left: 80%; }
  .quiet .up { bottom: 12%; }
  .quiet .down { top: var(--rest); }
</style>
