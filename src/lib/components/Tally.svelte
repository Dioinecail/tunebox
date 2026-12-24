<script lang="ts">
  import { still } from "../motion";
  // A number that counts up when it comes into view.
  let { value, delay = 0, seconds = 1.6 }: { value: number; delay?: number; seconds?: number } = $props();
  let shown = $state(0);
  $effect(() => {
    const goal = value;
    if ($still) { shown = goal; return; }
    const start = performance.now() + delay;
    let frame = 0;
    function draw(now: number) {
      const t = Math.min(1, Math.max(0, (now - start) / (seconds * 1000)));
      shown = goal * (1 - (1 - t) ** 4);
      if (t < 1) frame = requestAnimationFrame(draw);
    }
    frame = requestAnimationFrame(draw);
    return () => cancelAnimationFrame(frame);
  });
</script>

<!-- The final number holds the place, so nothing moves while it counts. -->
<span class="tally"><span class="end">{Math.round(value).toLocaleString()}</span><span class="now" aria-hidden="true">{Math.round(shown).toLocaleString()}</span></span>

<style>
  .tally { position: relative; display: inline-block; font-variant-numeric: tabular-nums; }
  .end { color: transparent; }
  .now { position: absolute; inset: 0; text-align: center; }
</style>
