<script lang="ts">
  import type { Badge } from "../bindings";
  import { abouts, stones } from "../badges";
  import { cut, cuts } from "../cuts";
  import Icon from "./Icon.svelte";

  // A cut stone seen from above, each in a shape of its own. Higher levels are
  // rarer stones in a finer setting.
  let { badge, size = 64 }: { badge: Badge; size?: number } = $props();
  const id = $props.id();
  let about = $derived(abouts[badge.id]);
  let level = $derived(badge.earned.length);
  let colors = $derived(about.colors ?? stones[Math.max(0, level - 1)].colors);
  let shape = $derived(cuts[badge.id]);
  let stone = $derived(cut(shape));
  let goal = $derived(String(badge.goals[Math.max(0, level - 1)]));
</script>

<span class="badge" class:locked={!level} data-level={about.colors ? 0 : level} style:width="{size}px" style:--light={colors[0]} style:--deep={colors[1]} aria-hidden="true">
  <svg viewBox="-3 -3 106 106">
    <defs>
      <linearGradient id="{id}-setting" x1="0" y1="0" x2="1" y2="1"><stop class="a" /><stop class="b" offset=".34" /><stop class="c" offset=".62" /><stop class="d" offset="1" /></linearGradient>
      <linearGradient id="{id}-table" x1="0" y1="0" x2=".7" y2="1"><stop class="e" /><stop class="f" offset="1" /></linearGradient>
    </defs>
    {#each shape.behind ?? [] as [kind, d], i (i)}<path class={kind} {d} />{/each}
    <polygon class="setting" points={stone.rim} stroke="url(#{id}-setting)" />
    {#each stone.facets as { d, light }, i (i)}<polygon class="facet" points={d} style:fill={level ? `color-mix(in oklab, var(--light) ${Math.round(light * 100)}%, var(--deep))` : undefined} />{/each}
    <polygon class="table" points={stone.table} fill="url(#{id}-table)" />
    {#each shape.marks ?? [] as [kind, d], i (i)}<path class={kind} {d} />{/each}
    {#if shape.text}<text x={shape.text[0]} y={shape.text[1]} style:font-size="{shape.text[2] * (goal.length > 2 ? .76 : 1)}px">{goal}</text>{/if}
  </svg>
  {#if shape.icon}<i style:left="{(shape.icon[0] + 3) / 1.06}%" style:top="{(shape.icon[1] + 3) / 1.06}%" style:width="{shape.icon[2] / 1.06}%"><Icon name={about.icon} /></i>{/if}
</span>

<style>
  .badge { position: relative; flex: none; display: block; aspect-ratio: 1; filter: drop-shadow(0 4px 8px color-mix(in srgb, var(--deep) 46%, transparent)); }
  .badge > svg { position: absolute; inset: 0; width: 100%; height: 100%; overflow: visible; }
  .setting { fill: var(--deep); stroke-width: 5; stroke-linejoin: round; }
  .facet { stroke: color-mix(in srgb, #fff 22%, transparent); stroke-width: .45; stroke-linejoin: round; }
  .table { stroke: color-mix(in srgb, #fff 50%, transparent); stroke-width: .9; stroke-linejoin: round; }
  .e { stop-color: color-mix(in oklab, var(--deep) 88%, #000); } .f { stop-color: color-mix(in oklab, var(--deep) 58%, #000); }
  /* The setting: the stone's own color, then silver, gold and mother of pearl. */
  .a, .c { stop-color: color-mix(in oklab, var(--light) 74%, #fff); } .b, .d { stop-color: color-mix(in oklab, var(--deep) 80%, #000); }
  [data-level="2"] .a, [data-level="2"] .c { stop-color: #f4f7ff; } [data-level="2"] .b, [data-level="2"] .d { stop-color: #7d889f; }
  [data-level="3"] .a, [data-level="3"] .c { stop-color: #ffe9a8; } [data-level="3"] .b, [data-level="3"] .d { stop-color: #a8690f; }
  [data-level="4"] .a { stop-color: #d4ff4f; } [data-level="4"] .b { stop-color: #6ee7ff; } [data-level="4"] .c { stop-color: #c79bff; } [data-level="4"] .d { stop-color: #ff4d7a; }
  .fill { fill: color-mix(in oklab, var(--light) 88%, #fff); }
  .white { fill: #fff; }
  .dark { fill: color-mix(in oklab, var(--deep) 40%, #000); }
  .line, .thin { fill: none; stroke: #fff; stroke-width: 3; stroke-linecap: round; stroke-linejoin: round; }
  .thin { stroke: color-mix(in srgb, #fff 34%, transparent); stroke-width: 1.4; }
  text { fill: #fff; font-family: inherit; font-weight: 800; text-anchor: middle; dominant-baseline: central; letter-spacing: -.03em; }
  i { position: absolute; display: grid; aspect-ratio: 1; color: #fff; transform: translate(-50%, -50%); }
  i :global(svg) { width: 100%; height: 100%; }
  .locked { --quiet: color-mix(in oklab, var(--text) 42%, var(--surface)); filter: none; }
  .locked .setting { fill: color-mix(in oklab, var(--text) 7%, var(--surface)); stroke: color-mix(in srgb, var(--text) 22%, transparent); stroke-width: 2; }
  .locked .facet { fill: none; stroke: color-mix(in srgb, var(--text) 11%, transparent); }
  .locked .table { fill: none; stroke: color-mix(in srgb, var(--text) 16%, transparent); }
  .locked :is(.fill, .white), .locked text { fill: var(--quiet); }
  .locked .dark { fill: var(--surface); }
  .locked .line { stroke: var(--quiet); }
  .locked .thin { stroke: color-mix(in srgb, var(--text) 18%, transparent); }
  .locked i { color: var(--quiet); }
</style>
