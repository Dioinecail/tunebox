<script lang="ts">
  import { onMount } from "svelte";
  import { picture } from "../covers";
  import { paintBokeh } from "../painters";
  import { hear, music } from "../spectrum";
  import { player } from "../stores/player";
  import { ink, source } from "../visuals";

  // The cover out of focus. It follows the pointer a little and stays while paused.
  let { mode, playing }: { mode: "strip" | "stage"; playing: boolean } = $props();
  let canvas: HTMLCanvasElement;
  let painter = $state.raw<ReturnType<typeof paintBokeh>>();
  let wake = $state.raw<() => void>();
  let song = $derived($player?.track?.id);

  onMount(() => {
    const strip = $state.snapshot(mode) === "strip";
    try { painter = paintBokeh(canvas, strip, music); }
    catch { return; /* The interface works without it. */ }
    const mine = painter;
    const stop = hear();
    const pace = strip ? 30 : 12;
    let frame = 0;
    let last = performance.now();
    let live = playing ? 1 : 0;
    let awake = 0;

    function draw(now: number) {
      frame = requestAnimationFrame(draw);
      if (now - last < pace) return;
      const dt = Math.min(.05, (now - last) / 1000);
      last = now;
      live += ((playing ? 1 : 0) - live) * Math.min(1, dt * (playing ? 2.4 : 1.4));
      canvas.style.opacity = String(mine.draw({ now, dt, live, ink: $ink, original: $source === "original" || $source === "cover" }));
      if (playing || live > .01) awake = now;
      // The picture stands still now. Wait for the music, the pointer or another cover.
      if (now - awake > 2600) { cancelAnimationFrame(frame); frame = 0; }
    }
    wake = () => {
      awake = performance.now();
      if (!frame) { last = performance.now(); frame = requestAnimationFrame(draw); }
    };
    wake();
    function follow(event: PointerEvent) {
      mine.gaze = [event.clientX / innerWidth * 2 - 1, 1 - event.clientY / innerHeight * 2];
      wake?.();
    }
    if (!strip) addEventListener("pointermove", follow, { passive: true });
    const size = new ResizeObserver(() => wake?.());
    size.observe(canvas);
    return () => { stop(); size.disconnect(); cancelAnimationFrame(frame); removeEventListener("pointermove", follow); mine.destroy(); };
  });
  $effect(() => { void $ink; void $source; if (playing) wake?.(); });
  $effect(() => {
    const on = painter;
    if (!on) return;
    let current = true;
    void picture(song).then(cover => { if (current) { on.dress(cover); wake?.(); } });
    return () => { current = false; };
  });
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>

<style>canvas { position: absolute; inset: 0; width: 100%; height: 100%; }</style>
