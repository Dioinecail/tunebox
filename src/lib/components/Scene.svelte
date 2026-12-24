<script lang="ts">
  import { onMount } from "svelte";
  import { scenes } from "../scenes";
  import { glide, hear, sample, wave } from "../spectrum";
  import { originals } from "../classics";
  import type { Moving } from "../looks";
  import { ink, source, type Visual } from "../visuals";

  // Runs one of the classic visualizers on a plain canvas.
  let { name, mode, playing }: { name: Exclude<Visual, "ink" | Moving>; mode: "strip" | "stage"; playing: boolean } = $props();
  let canvas: HTMLCanvasElement;
  let wake = $state.raw<() => void>();

  onMount(() => {
    const strip = $state.snapshot(mode) === "strip";
    const context = canvas.getContext("2d")!;
    const draw = scenes[$state.snapshot(name)]();
    const own = originals[$state.snapshot(name) as keyof typeof originals];
    const stop = hear();
    const pace = strip && !own ? 30 : 0;
    let frame = 0;
    let last = performance.now();
    let clock = 0;
    let live = 0;

    function loop(now: number) {
      frame = requestAnimationFrame(loop);
      if (now - last < pace) return;
      const dt = Math.min(.05, (now - last) / 1000);
      last = now;
      live += ((playing ? 1 : 0) - live) * Math.min(1, dt * (playing ? 5 : 2.6));
      clock += dt * live;
      const scale = Math.min(1.5, devicePixelRatio);
      const width = Math.max(1, Math.round(canvas.clientWidth * scale));
      const height = Math.max(1, Math.round(canvas.clientHeight * scale));
      if (canvas.width !== width || canvas.height !== height) { canvas.width = width; canvas.height = height; }
      canvas.style.opacity = String(live * (own && !strip ? 1 : $ink.shine));
      // Meters should jump with the music. The others look better gliding.
      const sound = own ? glide(now) : { levels: sample(now), wave };
      draw({ context, width, height, scale, clock, dt, live, ...sound, ink: $ink, tones: own && $source === "original" ? own : $ink.css, strip });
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
