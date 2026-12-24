<script lang="ts">
  import { onMount } from "svelte";
  import { BANDS, hear, sample } from "../spectrum";
  import { ink } from "../visuals";
  // Bars around the disc: bass at the bottom, treble at the top, mirrored.
  let canvas: HTMLCanvasElement;
  let names = $derived([1, 0, 2].map(i => $ink.css[i]));
  onMount(() => {
    const context = canvas.getContext("2d")!;
    const stop = hear();
    let frame = requestAnimationFrame(function draw(now) {
      frame = requestAnimationFrame(draw);
      const size = Math.round(canvas.clientWidth * Math.min(2, devicePixelRatio));
      if (canvas.width !== size) canvas.width = canvas.height = size;
      const levels = sample(now);
      const inner = size * .365;
      context.clearRect(0, 0, size, size);
      context.save();
      context.translate(size / 2, size / 2);
      const paint = context.createConicGradient(Math.PI / 2, 0, 0);
      [0, .25, .5, .75, 1].forEach((stop, i) => paint.addColorStop(stop, names[[0, 1, 2, 1, 0][i]]));
      context.strokeStyle = paint;
      context.lineCap = "round";
      context.lineWidth = size * .0085;
      context.beginPath();
      const bars = BANDS * 2;
      for (let i = 0; i < bars; i++) {
        const level = levels[i < BANDS ? i : bars - 1 - i];
        const angle = (i + .5) / bars * Math.PI * 2 + Math.PI / 2;
        const outer = inner + size * (.004 + level ** 1.7 * .125);
        context.moveTo(Math.cos(angle) * inner, Math.sin(angle) * inner);
        context.lineTo(Math.cos(angle) * outer, Math.sin(angle) * outer);
      }
      context.stroke();
      context.restore();
    });
    return () => { stop(); cancelAnimationFrame(frame); };
  });
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>

<style>canvas { position: absolute; inset: 0; width: 100%; height: 100%; }</style>
