<script lang="ts">
  import type { Day } from "../bindings";
  import { dayDate, dayName, lengthText, times } from "../profile";

  // One square for every day, a column for every week. Shows as many weeks as
  // fit, up to a whole year.
  let { days, today }: { days: Day[]; today: number } = $props();
  let width = $state(0);
  let at = $state<number>();
  const GAP = 3;
  const weekday = (day: number) => (day + 4) % 7;
  let weeks = $derived(Math.min(53, Math.max(8, Math.floor((width - 34 + GAP) / (13 + GAP)))));
  let size = $derived(Math.min(18, Math.max(9, Math.floor((width - 34 + GAP) / weeks) - GAP)));
  let known = $derived(new Map(days.map(day => [day.day, day])));
  let start = $derived(today - weekday(today) - (weeks - 1) * 7);
  // Very long days would make all the others look the same, so the darkest
  // step begins where only a tenth of the days are.
  let high = $derived.by(() => {
    const counts = days.filter(day => day.day >= start).map(day => day.plays).sort((a, b) => a - b);
    return Math.max(4, counts[Math.floor(counts.length * .9)] ?? 4);
  });
  const level = (plays: number) => plays ? Math.min(4, Math.max(1, Math.ceil(plays / high * 4))) : 0;
  let months = $derived(Array.from({ length: weeks }, (_, week) => {
    const first = dayDate(start + week * 7);
    return first.getUTCDate() <= 7 && week < weeks - 1 ? { week, name: dayName(start + week * 7, { month: "short" }) } : undefined;
  }).filter(month => !!month));
  let shown = $derived(at === undefined ? undefined : known.get(at) ?? { day: at, plays: 0, heard_ms: 0 });
  let place = $derived(at === undefined ? [0, 0] : [Math.floor((at - start) / 7), weekday(at)]);
  let active = $derived(days.filter(day => day.day >= start).length);

  function find(event: PointerEvent) {
    const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
    const week = Math.floor((event.clientX - box.left) / (size + GAP));
    const row = Math.floor((event.clientY - box.top) / (size + GAP));
    const day = start + week * 7 + row;
    at = week >= 0 && week < weeks && row >= 0 && row < 7 && day <= today ? day : undefined;
  }
  function step(event: KeyboardEvent) {
    const by = { ArrowLeft: -7, ArrowRight: 7, ArrowUp: -1, ArrowDown: 1 }[event.key];
    if (!by) return;
    event.preventDefault();
    at = Math.min(today, Math.max(start, (at ?? today - by) + by));
  }
</script>

<div class="map" bind:clientWidth={width} style:--size="{size}px" style:--gap="{GAP}px">
  <div class="months" aria-hidden="true">{#each months as { week, name } (week)}<span style:left="{week * (size + GAP)}px">{name}</span>{/each}</div>
  <div class="body">
    <div class="names" aria-hidden="true"><span></span><span>Mon</span><span></span><span>Wed</span><span></span><span>Fri</span><span></span></div>
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (The arrow keys walk through the days.) -->
    <div class="days" role="group" tabindex="0" aria-label="Music on {active} days since {dayName(start, { month: 'long', day: 'numeric', year: 'numeric' })}" onpointermove={find} onpointerleave={() => at = undefined} onblur={() => at = undefined} onkeydown={step}>
      {#each { length: weeks * 7 } as _, i (i)}
        {#if start + i <= today}<i class="l{level(known.get(start + i)?.plays ?? 0)}" class:on={at === start + i}></i>{/if}
      {/each}
      {#if shown}
        <div class="tip" role="status" style:left="clamp(74px, {(place[0] + .5) * (size + GAP)}px, calc(100% - 74px))" style:top="{place[1] * (size + GAP) - 6}px"><b>{times(shown.plays)}</b>{#if shown.heard_ms}<span>{lengthText(shown.heard_ms)}</span>{/if}<span>{dayName(shown.day, { weekday: "short", month: "short", day: "numeric", year: "numeric" })}</span></div>
      {/if}
    </div>
  </div>
  <div class="scale" aria-hidden="true">Less<i class="l0"></i><i class="l1"></i><i class="l2"></i><i class="l3"></i><i class="l4"></i>More</div>
</div>

<style>
  .map { display: grid; align-content: center; flex: 1; min-width: 0; font-size: 12px; font-weight: 540; color: var(--muted); }
  .months { position: relative; height: 18px; margin-left: 34px; }
  .months span { position: absolute; }
  .body { display: flex; }
  .names { flex: none; width: 34px; display: grid; grid-auto-rows: var(--size); gap: var(--gap); align-items: center; line-height: 1; }
  .days { position: relative; display: grid; grid-auto-flow: column; grid-template-rows: repeat(7, var(--size)); grid-auto-columns: var(--size); gap: var(--gap); border-radius: 6px; outline-offset: 4px; }
  i { border-radius: 4px; background: var(--step); transition: background-color .3s; }
  .l0 { --step: color-mix(in oklab, var(--text) 8%, transparent); }
  .l1 { --step: color-mix(in oklab, var(--primary) 32%, var(--bg)); }
  .l2 { --step: color-mix(in oklab, var(--primary) 56%, var(--bg)); }
  .l3 { --step: color-mix(in oklab, var(--primary) 80%, var(--bg)); }
  .l4 { --step: color-mix(in oklab, var(--primary) 84%, var(--text)); }
  .on { outline: 2px solid var(--text); outline-offset: 0; }
  .scale { display: flex; align-items: center; justify-content: end; gap: 4px; margin-top: 10px; }
  .scale i { width: 12px; height: 12px; }
  .scale i:first-of-type { margin-left: 4px; }
  .scale i:last-of-type { margin-right: 4px; }
  .tip { position: absolute; z-index: 3; translate: -50% -100%; display: grid; justify-items: center; padding: 7px 12px; border-radius: 11px; background: var(--text); color: var(--bg); font-size: 12px; font-weight: 560; line-height: 1.35; white-space: nowrap; pointer-events: none; box-shadow: 0 10px 26px var(--shadow); }
  .tip b { font-size: 14px; font-weight: 780; }
</style>
