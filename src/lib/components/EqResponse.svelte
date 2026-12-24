<script module lang="ts">
  export const DEFAULT_Q = 0.5;
  export function bandColor(index: number) {
    const hue = (index * 137 + 28) % 360;
    // Equal lightness keeps every hue readable on each theme.
    return `light-dark(oklch(.46 .14 ${hue}), oklch(.82 .12 ${hue}))`;
  }
</script>

<script lang="ts">
  import type { EqCurve_Serialize as EqCurve } from "../bindings";

  let { curve, rate, change, disabled, showBands }: {
    curve: EqCurve; rate: number; change: (next: EqCurve) => void; disabled: boolean; showBands: boolean
  } = $props();
  let plot: HTMLDivElement;
  let drag = $state.raw<{
    pointer: number; index: number; x: number; y: number;
    hz: number; gain: number; range: number;
  } | null>(null);
  const ticks = [20, 50, 100, 200, 500, 1000, 2000, 5000, 10000, 20000];
  const x = (hz: number) => Math.log10(hz / 20) / 3 * 600;
  const passKey = (i: number) => i === 10 ? "highpass" : i === 11 ? "lowpass" : null;
  function frequency(i: number) {
    const key = passKey(i);
    return key ? curve[key].frequency : curve.frequencies[i];
  }
  function quality(i: number) {
    const key = passKey(i);
    return (key ? curve[key].q : curve.q[i]) ?? DEFAULT_Q;
  }

  function response(settings: EqCurve, sampleRate: number, individual: boolean) {
    const angular = 2 * Math.PI / sampleRate;
    const filters = settings.frequencies.map((hz, i) => {
      const w = angular * hz;
      const alpha = Math.sin(w) / (2 * (settings.q[i] ?? DEFAULT_Q));
      const a = 10 ** ((settings.bands[i] ?? 0) / 40);
      return { index: i, hz, center: Math.cos(w), numerator: alpha * a, denominator: alpha / a };
    }).filter(f => f.hz < sampleRate / 2);

    const passes = [settings.highpass, settings.lowpass].map((filter, i) => {
      const hz = filter.frequency;
      const center = Math.cos(angular * hz);
      const sign = i === 0 ? -1 : 1;
      const alpha = Math.sin(angular * hz) / (2 * 10 ** ((filter.q ?? DEFAULT_Q) / 20));
      return { index: 10 + i, hz, center, sign, alpha, enabled: filter.enabled };
    }).filter(f => f.enabled && f.hz < sampleRate / 2);
    const active = [...filters, ...passes];
    // Magnitude of the biquads in eq/dsp.rs. Cascaded gains add in dB.
    function db(hz: number, parts?: number[]) {
      const cos = Math.cos(angular * hz);
      const sin = Math.sin(angular * hz);
      let gain = settings.preamp ?? 0;
      for (const f of filters) {
        const real = (cos - f.center) ** 2;
        const contribution = 10 * Math.log10((real + (sin * f.numerator) ** 2) /
          (real + (sin * f.denominator) ** 2));
        gain += contribution;
        if (parts) parts[f.index] = contribution;
      }
      const beforeCuts = gain;
      for (const f of passes) {
        const numerator = (1 - f.sign * f.center) * (cos + f.sign) / 2;
        const denominator = Math.hypot(cos - f.center, f.alpha * sin);
        const contribution = 20 * Math.log10(Math.max(1e-12, Math.abs(numerator) / denominator));
        gain += contribution;
        if (parts) parts[f.index] = contribution;
      }
      // Deep stopbands run off the bottom instead of shrinking the useful scale.
      return { gain, peak: Math.max(Math.abs(beforeCuts), gain) };
    }

    const limit = Math.min(20000, sampleRate / 2);
    const points = Array.from({ length: 301 }, (_, i) => 20 * (limit / 20) ** (i / 300));
    const centers = active.map(f => f.hz);
    const samples = points.concat(centers).sort((a, b) => a - b).map(hz => {
      const parts: number[] | undefined = individual ? [] : undefined;
      return { x: x(hz).toFixed(2), ...db(hz, parts), parts };
    });
    const peak = Math.max(12, ...samples.map(s => s.peak));
    const range = Math.ceil((peak - 1e-6) / 6) * 6;
    const y = (gain: number) => 50 - 46 * gain / range;
    const line = samples.map(s => `${s.x},${y(s.gain).toFixed(2)}`).join(" ");
    const bands = individual ? active.filter(f => passKey(f.index) || settings.bands[f.index]).map(({ index }) => ({
      index, points: samples.map(s => `${s.x},${y(s.parts![index]).toFixed(2)}`).join(" ")
    })) : [];
    const dots = active.map(({ index, hz }) => ({ index, hz, y: Math.min(96, y(db(hz).gain)) }));
    return { range, line, bands, end: x(limit), dots };
  }

  let graph = $derived(response(curve, rate, showBands));

  function move(index: number, hz: number, gain: number) {
    // Keep the handle below Nyquist so it remains available for dragging.
    const next = Math.max(20, Math.min(20000, Math.ceil(rate / 2) - 1, Math.round(hz)));
    const key = passKey(index);
    if (key) {
      if (next !== curve[key].frequency) change({ ...curve, [key]: { ...curve[key], frequency: next } });
      return;
    }
    const frequencies: EqCurve["frequencies"] = [...curve.frequencies];
    const bands: EqCurve["bands"] = [...curve.bands];
    frequencies[index] = next;
    bands[index] = Math.max(-12, Math.min(12, Math.round(gain * 2) / 2));
    if (frequencies[index] !== curve.frequencies[index] || bands[index] !== curve.bands[index]) {
      change({ ...curve, frequencies, bands });
    }
  }

  function start(event: PointerEvent & { currentTarget: HTMLButtonElement }, index: number) {
    if (disabled || drag || event.button !== 0) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    drag = {
      pointer: event.pointerId, index, x: event.clientX, y: event.clientY,
      hz: frequency(index), gain: curve.bands[index] ?? 0, range: graph.range
    };
  }

  function slide(event: PointerEvent) {
    if (disabled || !drag || event.pointerId !== drag.pointer) return;
    const { width, height } = plot.getBoundingClientRect();
    // The graph includes preamp and neighboring bands. Apply deltas to this
    // band's own gain, using the scale at pointer-down even if the plot rescales.
    move(drag.index, drag.hz * 1000 ** ((event.clientX - drag.x) / width),
      drag.gain + (drag.y - event.clientY) * drag.range / (0.46 * height));
  }

  function stop(event: PointerEvent) {
    if (drag?.pointer === event.pointerId) drag = null;
  }

  function adjustQ(index: number, delta: number) {
    const next = Math.max(0.1, Math.min(10, Math.round((quality(index) + delta) * 100) / 100));
    if (next === quality(index)) return;
    const key = passKey(index);
    if (key) {
      change({ ...curve, [key]: { ...curve[key], q: next } });
      return;
    }
    const q: EqCurve["q"] = [...curve.q];
    q[index] = next;
    change({ ...curve, q });
  }

  function wheel(event: WheelEvent, index: number) {
    const delta = event.deltaY || (event.shiftKey ? event.deltaX : 0);
    if (disabled || !delta || event.ctrlKey || (drag && drag.index !== index)) return;
    event.preventDefault();
    adjustQ(index, -Math.sign(delta) * (event.shiftKey ? 0.01 : 0.1));
  }

  function key(event: KeyboardEvent, index: number) {
    const hz = frequency(index);
    const gain = curve.bands[index] ?? 0;
    switch (event.key) {
      case "ArrowLeft": move(index, hz - 1, gain); break;
      case "ArrowRight": move(index, hz + 1, gain); break;
      case "ArrowUp": if (passKey(index)) adjustQ(index, 0.1); else move(index, hz, gain + 0.5); break;
      case "ArrowDown": if (passKey(index)) adjustQ(index, -0.1); else move(index, hz, gain - 0.5); break;
      case "PageUp": adjustQ(index, 0.1); break;
      case "PageDown": adjustQ(index, -0.1); break;
      default: return;
    }
    event.preventDefault();
  }
</script>

<div class="response" role="group" aria-label="Estimated EQ response including preamp, 20 Hz to 20 kHz">
  <div class="axis"><span>+{graph.range}</span><span>0</span><span>−{graph.range}</span></div>
  <div class="plot" bind:this={plot}>
    <span hidden id="eq-point-help">Left and right change frequency, up and down change gain, Page Up and Page Down change Q.</span>
    <span hidden id="eq-pass-help">Left and right change cutoff, up and down change resonance.</span>
    <svg viewBox="0 0 600 100" preserveAspectRatio="none" aria-hidden="true">
      {#each ticks as hz}
        <line x1={x(hz)} x2={x(hz)} y1="4" y2="96" />
      {/each}
      {#each [4,27,50,73,96] as y}
        <line class:zero={y === 50} x1="0" x2="600" y1={y} y2={y} />
      {/each}
      <polygon points="0,50 {graph.line} {graph.end},50" />
      <polyline points={graph.line} />
      {#each graph.bands as band (band.index)}
        <polyline class="individual" style:stroke={bandColor(band.index)} points={band.points} />
      {/each}
    </svg>
    {#each graph.dots as dot (dot.index)}
      {@const i = dot.index}
      {@const pass = passKey(i)}
      {@const label = pass ? `${pass === "highpass" ? "High-pass" : "Low-pass"} · ${dot.hz} Hz · Q ${quality(i).toFixed(2)}`
        : `Band ${i+1} · ${dot.hz} Hz · ${curve.bands[i]} dB · Q ${quality(i).toFixed(2)}`}
      <button type="button" {disabled} class:dragging={drag?.index === i} class:cutoff={!!pass}
        aria-label={label} aria-describedby={pass ? "eq-pass-help" : "eq-point-help"}
        style:left="{x(dot.hz) / 6}%" style:top="{dot.y}%"
        onpointerdown={e => start(e, i)} onpointermove={slide}
        onpointerup={stop} onpointercancel={stop} onlostpointercapture={stop}
        onwheel={e => wheel(e, i)} onkeydown={e => key(e, i)}>
        <i style:background={showBands ? bandColor(i) : undefined}></i>
      </button>
      <output class:below={dot.y < 50}>{label}</output>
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
  .plot span { position: absolute; top: 100%; white-space: nowrap; transform: translateX(-50%); pointer-events: none; }
  svg { display: block; width: 100%; height: 100%; }
  line { stroke: var(--line); vector-effect: non-scaling-stroke; }
  .zero { stroke: color-mix(in oklab, var(--bg) 72%, var(--text)); }
  polyline { fill: none; stroke: var(--primary); stroke-width: 2; vector-effect: non-scaling-stroke; }
  .individual { stroke-width: 1.5; stroke-dasharray: 4 3; }
  polygon { fill: var(--primary); opacity: .13; }
  .plot button { position: absolute; width: 24px; height: 24px; padding: 0; translate: -50% -50%; border-radius: 50%; cursor: grab; touch-action: none; }
  .plot button:hover:enabled, .plot button.dragging { background: color-mix(in srgb, var(--primary) 24%, transparent); }
  .plot button.dragging { cursor: grabbing; z-index: 2; }
  i { width: 8px; height: 8px; border-radius: 50%; background: var(--primary); pointer-events: none; }
  .plot .cutoff { cursor: ew-resize; }
  .cutoff i { width: 10px; height: 10px; border-radius: 2px; transform: rotate(45deg); outline: 1px solid var(--bg); }
  output { display: none; position: absolute; top: 0; left: 50%; z-index: 3; transform: translateX(-50%); padding: 4px 9px; border-radius: 7px; background: var(--raised); color: var(--text); white-space: nowrap; pointer-events: none; font-variant-numeric: tabular-nums; }
  output.below { top: auto; bottom: 0; }
  button:is(:hover, .dragging) + output, .plot:not(:has(button:hover, .dragging)) button:focus-visible + output { display: block; }
</style>
