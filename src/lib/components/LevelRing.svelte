<script lang="ts">
  import { onMount } from "svelte";
  import { BANDS, hear, sample } from "../spectrum";
  import { ink } from "../visuals";
  // Bars around the disc: bass at the bottom, treble at the top, mirrored.
  // A square cover has them standing in a row below it, with the bass in the middle.
  let { row = false }: { row?: boolean } = $props();
  let canvas: HTMLCanvasElement;
  let names = $derived([1, 0, 2].map(i => $ink.css[i]));
  onMount(() => {
    const context = canvas.getContext("2d")!;
    const stop = hear();
    let frame = requestAnimationFrame(function draw(now) {
      frame = requestAnimationFrame(draw);
      const scale = Math.min(2, devicePixelRatio);
      const size = Math.round(canvas.clientWidth * scale);
      const tall = Math.round(canvas.clientHeight * scale);
      if (canvas.width !== size || canvas.height !== tall) { canvas.width = size; canvas.height = tall; }
      const levels = sample(now);
      const bars = BANDS * 2;
      context.clearRect(0, 0, size, tall);
      context.lineCap = "round";
      context.beginPath();
      const paint = row ? context.createLinearGradient(0, 0, size, 0) : context.createConicGradient(Math.PI / 2, size / 2, size / 2);
      [0, .25, .5, .75, 1].forEach((stop, i) => paint.addColorStop(stop, names[(row ? [2, 1, 0, 1, 2] : [0, 1, 2, 1, 0])[i]]));
      context.strokeStyle = paint;
      if (row) {
        const step = size / bars;
        const width = context.lineWidth = step * .56;
        for (let i = 0; i < bars; i++) {
          const level = levels[i < BANDS ? BANDS - 1 - i : i - BANDS];
          const x = (i + .5) * step;
          context.moveTo(x, tall - width / 2);
          context.lineTo(x, tall - width / 2 - .5 - level ** 1.5 * (tall - width - 1));
        }
      } else {
        const inner = size * .365;
        context.lineWidth = size * .0085;
        for (let i = 0; i < bars; i++) {
          const level = levels[i < BANDS ? i : bars - 1 - i];
          const outer = inner + size * (.004 + level ** 1.7 * .125);
          const angle = (i + .5) / bars * Math.PI * 2 + Math.PI / 2;
          context.moveTo(size / 2 + Math.cos(angle) * inner, size / 2 + Math.sin(angle) * inner);
          context.lineTo(size / 2 + Math.cos(angle) * outer, size / 2 + Math.sin(angle) * outer);
        }
      }
      context.stroke();
    });
    return () => { stop(); cancelAnimationFrame(frame); };
  });
</script>

<canvas bind:this={canvas} class:row aria-hidden="true"></canvas>

<style>
  canvas { position: absolute; inset: 0; width: 100%; height: 100%; }
  .row { inset: auto 0 0 13%; width: 74%; height: 21%; }
</style>
