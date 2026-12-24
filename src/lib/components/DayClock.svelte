<script lang="ts">
  import { times } from "../profile";

  // The day as a clock face with midnight at the top. Every hour reaches out as
  // far as it was listened to.
  let { hours }: { hours: number[] } = $props();
  let peak = $derived(Math.max(1, ...hours));
  let top = $derived(hours.indexOf(peak));
  let at = $state<number>();
  let shown = $derived(at ?? top);
  const name = (hour: number) => `${hour % 12 || 12} ${hour < 12 ? "AM" : "PM"}`;
  const INNER = 38;
  const OUTER = 88;
  function wedge(hour: number, reach: number) {
    const far = INNER + (OUTER - INNER) * reach;
    const spread = Math.PI / 24;
    const middle = hour / 24 * Math.PI * 2 - Math.PI / 2;
    // The gap to the next hour is as wide at the rim as it is inside.
    const point = (radius: number, side: number) => {
      const turn = middle + side * (spread - 1.1 / radius);
      return `${(Math.cos(turn) * radius).toFixed(2)} ${(Math.sin(turn) * radius).toFixed(2)}`;
    };
    return `M${point(INNER, -1)}L${point(far, -1)}A${far} ${far} 0 0 1 ${point(far, 1)}L${point(INNER, 1)}A${INNER} ${INNER} 0 0 0 ${point(INNER, -1)}Z`;
  }
  function step(event: KeyboardEvent) {
    const by = { ArrowLeft: 23, ArrowRight: 1, ArrowUp: 23, ArrowDown: 1 }[event.key];
    if (!by) return;
    event.preventDefault();
    at = (shown + by) % 24;
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (The arrow keys walk around the clock.) -->
<div role="group" tabindex="0" aria-label="Plays by the hour. Most at {name(top)}: {times(peak)}." onkeydown={step} onblur={() => at = undefined} onpointerleave={() => at = undefined}>
  <svg viewBox="-100 -100 200 200" aria-hidden="true">
    <circle r={OUTER} /><circle r={(INNER + OUTER) / 2} />
    {#each hours as plays, hour (hour)}
      <g class:on={at === hour} class:peak={hour === top} role="presentation" onpointerenter={() => at = hour}>
        <path class="hit" d={wedge(hour, 1)} />
        {#if plays}<path style:--i={hour} d={wedge(hour, Math.max(.05, plays / peak))} />{/if}
      </g>
    {/each}
    {#each [0, 6, 12, 18] as hour (hour)}
      <text x={Math.sin(hour / 12 * Math.PI) * 95} y={-Math.cos(hour / 12 * Math.PI) * 95}>{hour % 12 || 12}</text>
    {/each}
  </svg>
  <span role="status"><b>{name(shown)}</b><small>{times(hours[shown])}</small></span>
</div>

<style>
  div { position: relative; flex: 1; min-height: 0; display: grid; place-items: center; border-radius: 14px; outline-offset: 4px; }
  svg { width: 100%; height: 100%; min-height: 0; overflow: visible; position: absolute; }
  circle { fill: none; stroke: var(--line); stroke-width: .8; }
  path { fill: color-mix(in oklab, var(--primary) 72%, var(--bg)); transition: fill .16s; animation: open .6s calc(var(--i) * 14ms) var(--slide) backwards; }
  @keyframes open { from { transform: scale(.45); opacity: 0; } }
  .hit { fill: transparent; animation: none; }
  .peak path:not(.hit) { fill: var(--live); }
  .on path:not(.hit) { fill: var(--text); }
  text { font-size: 9px; font-weight: 620; fill: var(--muted); text-anchor: middle; dominant-baseline: central; }
  span { position: relative; display: grid; justify-items: center; pointer-events: none; }
  b { font-size: 18px; font-weight: 800; font-stretch: 112%; letter-spacing: -.02em; line-height: 1.15; }
  small { font-size: 12px; font-weight: 540; color: var(--muted); }
  @media(prefers-reduced-motion: reduce) { path { animation: none; } }
</style>
