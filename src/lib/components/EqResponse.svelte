<script lang="ts">
  import type { EqCurve_Serialize as EqCurve } from "../bindings";

  let { curve, rate }: { curve: EqCurve; rate: number } = $props();
  const ticks = [20, 50, 100, 200, 500, 1000, 2000, 5000, 10000, 20000];
  const x = (hz: number) => Math.log10(hz / 20) / 3 * 600;

  function response(settings: EqCurve, sampleRate: number) {
    const angular = 2 * Math.PI / sampleRate;
    const filters = settings.frequencies.map((hz, i) => {
      const w = angular * hz;
      const alpha = Math.sin(w) / (2 * Math.SQRT2);
      const a = 10 ** ((settings.bands[i] ?? 0) / 40);
      return { hz, center: Math.cos(w), numerator: alpha * a, denominator: alpha / a };
    }).filter(f => f.hz < sampleRate / 2);

    // Magnitude of the peaking biquads in eq/dsp.rs. Cascaded gains add in dB.
    function db(hz: number) {
      const cos = Math.cos(angular * hz);
      const sin = Math.sin(angular * hz);
      let gain = settings.preamp ?? 0;
      for (const f of filters) {
        const real = (cos - f.center) ** 2;
        gain += 10 * Math.log10((real + (sin * f.numerator) ** 2) /
          (real + (sin * f.denominator) ** 2));
      }
      return gain;
    }

    const limit = Math.min(20000, sampleRate / 2);
    const points = Array.from({ length: 301 }, (_, i) => 20 * (limit / 20) ** (i / 300));
    const centers = filters.map(f => f.hz);
    const samples = points.concat(centers).sort((a, b) => a - b).map(hz => ({ hz, gain: db(hz) }));
    const peak = Math.max(12, ...samples.map(s => Math.abs(s.gain)));
    const range = Math.ceil((peak - 1e-6) / 6) * 6;
    const y = (gain: number) => 50 - 46 * gain / range;
    const line = samples.map(s => `${x(s.hz).toFixed(2)},${y(s.gain).toFixed(2)}`).join(" ");
    return { range, line, end: x(limit), dots: centers.map(hz => ({ hz, y: y(db(hz)) })) };
  }

  let graph = $derived(response(curve, rate));
</script>

<div class="response" role="img" aria-label="Estimated EQ response including preamp, 20 Hz to 20 kHz"
  title="Estimated response including preamp at {rate.toLocaleString()} Hz sample rate">
  <div class="axis"><span>+{graph.range}</span><span>0</span><span>−{graph.range}</span></div>
  <div class="plot">
    <svg viewBox="0 0 600 100" preserveAspectRatio="none" aria-hidden="true">
      {#each ticks as hz}
        <line x1={x(hz)} x2={x(hz)} y1="4" y2="96" />
      {/each}
      {#each [4,27,50,73,96] as y}
        <line class:zero={y === 50} x1="0" x2="600" y1={y} y2={y} />
      {/each}
      <polygon points="0,50 {graph.line} {graph.end},50" />
      <polyline points={graph.line} />
    </svg>
    {#each graph.dots as dot}
      <i style:left="{x(dot.hz) / 6}%" style:top="{dot.y}%"></i>
    {/each}
    {#each ticks as hz}
      <span style:left="{x(hz) / 6}%">{hz >= 1000 ? `${hz / 1000}k` : hz}</span>
    {/each}
  </div>
  <span>dB</span>
</div>

<style>
  .response { display: grid; grid-template-columns: 30px 1fr 22px; gap: 8px; color: var(--muted); font-size: 12px; text-align: center; padding: 12px 4px 23px; }
  .axis { display: flex; flex-direction: column; justify-content: space-between; text-align: right; }
  .plot { position: relative; height: clamp(76px, 16vh, 148px); }
  .plot span { position: absolute; top: 100%; white-space: nowrap; transform: translateX(-50%); }
  svg { display: block; width: 100%; height: 100%; }
  line { stroke: var(--line); vector-effect: non-scaling-stroke; }
  .zero { stroke: var(--line); }
  polyline { fill: none; stroke: var(--primary); stroke-width: 2; vector-effect: non-scaling-stroke; }
  polygon { fill: var(--primary); opacity: .13; }
  i { position: absolute; width: 6px; height: 6px; transform: translate(-50%,-50%); border-radius: 50%; background: var(--primary); }
</style>
