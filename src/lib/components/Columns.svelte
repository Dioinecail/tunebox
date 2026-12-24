<script lang="ts">
  import { lengthText, times, type Bar } from "../profile";

  // Columns for plays over time. Only the highest carries its number. The others
  // show theirs under the pointer or with the arrow keys.
  let { bars, label, time = false, small = false }: { bars: Bar[]; /** Compares listening time instead of plays. */ time?: boolean; /** What the columns are, for screen readers. */ label: string; /** Without words, as part of a tile. */ small?: boolean } = $props();
  const size = (bar: Bar) => time ? bar.ms : bar.value;
  const say = $derived(time ? lengthText : times);
  let peak = $derived(Math.max(1, ...bars.map(size)));
  let top = $derived(bars.findIndex(bar => size(bar) === peak));
  let at = $state<number>();
  let shown = $derived(at === undefined ? undefined : bars[at]);
  function step(event: KeyboardEvent) {
    const by = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
    if (!by) return;
    event.preventDefault();
    event.stopPropagation();
    at = Math.min(bars.length - 1, Math.max(0, (at ?? (by > 0 ? -1 : bars.length)) + by));
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (The arrow keys walk along the columns.) -->
<div class="chart" class:small role="group" tabindex="0" aria-label="{label}. Highest: {say(peak)}, {bars[top]?.label ?? ''}." onkeydown={step} onblur={() => at = undefined} onpointerleave={() => at = undefined}>
  <div class="plot">
    {#each bars as bar, i (i)}
      <div class="slot" class:on={at === i} class:peak={i === top && size(bar) > 0} style:--i={i / bars.length} role="presentation" onpointerenter={() => at = i}>
        <span style:height="{size(bar) ? Math.max(3, size(bar) / peak * 100) : 0}%">
          {#if !small && i === top && size(bar) && at === undefined}<b>{time ? lengthText(bar.ms) : bar.value.toLocaleString()}</b>{/if}
        </span>
      </div>
    {/each}
  </div>
  {#if !small}<div class="ticks" aria-hidden="true">{#each bars as bar, i (i)}<span>{#if bar.tick}<i class:first={i === 0 && bars.length > 14} class:last={i === bars.length - 1 && bars.length > 14}>{bar.tick}</i>{/if}</span>{/each}</div>{/if}
  {#if shown}
    <div class="tip" role="status" style:left="clamp(62px, {((at ?? 0) + .5) / bars.length * 100}%, calc(100% - 62px))"><b>{say(size(shown))}</b>{#if shown.ms}<span>{time ? times(shown.value) : lengthText(shown.ms)}</span>{/if}<span>{shown.label}</span></div>
  {/if}
</div>

<style>
  .chart { position: relative; flex: 1; min-height: 0; display: flex; flex-direction: column; border-radius: 8px; outline-offset: 4px; }
  .plot { flex: 1; min-height: 0; display: flex; margin-top: 22px; border-bottom: 1px solid var(--line); }
  .slot { flex: 1; min-width: 0; display: flex; align-items: end; justify-content: center; padding-inline: 1px; }
  .slot > span { position: relative; width: 100%; max-width: 24px; border-radius: 4px 4px 0 0; background: color-mix(in oklab, var(--primary) 72%, var(--bg)); transform-origin: bottom; transition: height .6s var(--slide), background-color .16s; animation: grow .7s calc(var(--i) * .25s) var(--slide) backwards; }
  @keyframes grow { from { transform: scaleY(0); } }
  .peak > span { background: var(--live); }
  .on > span { background: var(--text); }
  .slot b { position: absolute; left: 50%; bottom: calc(100% + 3px); translate: -50%; font-size: 13px; font-weight: 740; color: var(--text); white-space: nowrap; }
  .ticks { display: flex; height: 20px; align-items: end; font-size: 12px; font-weight: 540; color: var(--muted); }
  .ticks span { flex: 1; min-width: 0; display: flex; justify-content: center; }
  i { font-style: normal; white-space: nowrap; }
  .ticks span:has(.first) { justify-content: start; }
  .ticks span:has(.last) { justify-content: end; }
  .small .plot { margin: 0; border: 0; }
  .tip { position: absolute; z-index: 3; bottom: calc(100% - 16px); translate: -50%; display: grid; justify-items: center; padding: 7px 12px; border-radius: 11px; background: var(--text); color: var(--bg); font-size: 12px; font-weight: 560; line-height: 1.35; white-space: nowrap; pointer-events: none; box-shadow: 0 10px 26px var(--shadow); }
  .tip b { font-size: 14px; font-weight: 780; }
  .small .tip { bottom: calc(100% + 6px); }
  @media(prefers-reduced-motion: reduce) { .slot > span { animation: none; transition: none; } }
</style>
