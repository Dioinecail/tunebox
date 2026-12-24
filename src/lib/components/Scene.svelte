<script lang="ts">
  import { onMount } from "svelte";
  import { originals } from "../classics";
  import { paintScene, type Flat } from "../painters";
  import { hear, music } from "../spectrum";
  import { ink, source } from "../visuals";

  // Runs one of the classic visualizers on a plain canvas.
  let { name, mode, playing }: { name: Flat; mode: "strip" | "stage"; playing: boolean } = $props();
  let canvas: HTMLCanvasElement;
  let wake = $state.raw<() => void>();

  onMount(() => {
    const strip = $state.snapshot(mode) === "strip";
    const painter = paintScene(canvas, $state.snapshot(name), strip, music);
    const own = $state.snapshot(name) in originals;
    const stop = hear();
    const pace = strip && !own ? 30 : 0;
    let frame = 0;
    let last = performance.now();
    let live = 0;

    function loop(now: number) {
      frame = requestAnimationFrame(loop);
      if (now - last < pace) return;
      const dt = Math.min(.05, (now - last) / 1000);
      last = now;
      live += ((playing ? 1 : 0) - live) * Math.min(1, dt * (playing ? 5 : 2.6));
      canvas.style.opacity = String(painter.draw({ now, dt, live, ink: $ink, original: $source === "original" }));
      // Nothing left to see, so stop using the processor until the music returns.
      if (!playing && live < .01) { cancelAnimationFrame(frame); frame = 0; }
    }
    wake = () => { if (!frame) { last = performance.now(); frame = requestAnimationFrame(loop); } };
    wake();
    return () => { stop(); cancelAnimationFrame(frame); };
  });
  $effect(() => { if (playing) wake?.(); });
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>

<style>canvas { position: absolute; inset: 0; width: 100%; height: 100%; }</style>
