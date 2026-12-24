<script lang="ts">
  import { onMount } from "svelte";
  import { paintInk } from "../painters";
  import { hear, music } from "../spectrum";
  import { ink } from "../visuals";

  let { mode, playing }: { mode: "strip" | "stage"; playing: boolean } = $props();
  let canvas: HTMLCanvasElement;
  let wake = $state.raw<() => void>();

  onMount(() => {
    const strip = $state.snapshot(mode) === "strip";
    let painter: ReturnType<typeof paintInk>;
    try { painter = paintInk(canvas, strip, music); }
    catch { return; /* The interface works without the smoke. */ }
    const stop = hear();
    // Nobody can tell a slow drift behind the player from a full-rate one.
    const pace = strip ? 30 : 0;
    let frame = 0;
    let last = performance.now();

    function draw(now: number) {
      frame = requestAnimationFrame(draw);
      if (now - last < pace) return;
      const dt = Math.min(.034, (now - last) / 1000);
      last = now;
      painter.draw({ now, dt, live: playing ? 1 : 0, ink: $ink, original: false });
      if (painter.idle > 7) { cancelAnimationFrame(frame); frame = 0; }
    }
    wake = () => {
      painter.idle = 0;
      if (!frame) { last = performance.now(); frame = requestAnimationFrame(draw); }
    };

    let from: { x: number; y: number } | undefined;
    function stir(event: PointerEvent) {
      const x = event.clientX / innerWidth;
      const y = 1 - event.clientY / innerHeight;
      if (from) {
        const aspect = innerWidth / innerHeight;
        const vx = (x - from.x) * aspect * 9;
        const vy = (y - from.y) * 9;
        const speed = Math.min(1, Math.hypot(vx, vy));
        if (painter.pushes.length < 4) painter.pushes.push({ x, y, vx, vy, radius: .035, color: $ink.linear[2], dye: speed * .22 });
        wake?.();
      }
      from = { x, y };
    }
    if (!strip) addEventListener("pointermove", stir, { passive: true });
    return () => {
      stop();
      cancelAnimationFrame(frame);
      removeEventListener("pointermove", stir);
      painter.destroy();
    };
  });
  $effect(() => { if (playing) wake?.(); });
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>

<style>canvas { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }</style>
