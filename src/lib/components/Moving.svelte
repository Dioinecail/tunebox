<script lang="ts">
  import { onMount } from "svelte";
  import type { Moving } from "../looks";
  import { paintFrost, paintMoving, type Painter } from "../painters";
  import { hear, music } from "../spectrum";
  import { ink, source } from "../visuals";

  // Runs the visualizers that draw into their own moving picture.
  let { name, mode, playing }: { name: Moving | "frost"; mode: "strip" | "stage"; playing: boolean } = $props();
  let canvas: HTMLCanvasElement;
  let wake = $state.raw<() => void>();
  // Restart a still picture so it takes on new colors.
  $effect(() => { void $source; void $ink; if (playing) wake?.(); });

  onMount(() => {
    const strip = $state.snapshot(mode) === "strip";
    let painter: Painter;
    const kind = $state.snapshot(name);
    try { painter = kind === "frost" ? paintFrost(canvas, strip, music) : paintMoving(canvas, kind, strip, music); }
    catch { return; /* The interface works without it. */ }
    const stop = hear();
    // Fast screens get every second picture, which is still 60 or more.
    const pace = 12;
    let frame = 0;
    let last = performance.now();
    let live = 0;

    function draw(now: number) {
      frame = requestAnimationFrame(draw);
      if (now - last < pace) return;
      const dt = Math.min(.05, (now - last) / 1000);
      last = now;
      live += ((playing ? 1 : 0) - live) * Math.min(1, dt * (playing ? 5 : 2));
      canvas.style.opacity = String(painter.draw({ now, dt, live, ink: $ink, original: $source === "original" }));
      if (!playing && live < .01) { cancelAnimationFrame(frame); frame = 0; }
    }
    wake = () => { if (!frame) { last = performance.now(); frame = requestAnimationFrame(draw); } };
    wake();
    return () => { stop(); cancelAnimationFrame(frame); painter.destroy(); };
  });
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>

<style>canvas { position: absolute; inset: 0; width: 100%; height: 100%; }</style>
