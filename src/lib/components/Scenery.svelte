<script lang="ts">
  import { stamp } from "../glsl";
  import { plainOf, sourceOf, viewOf, type Scene } from "../scenery";

  // One of the abstract pictures, as large as whatever it is in.
  let { id, small = false, moving = false }: { id: Scene; /** Drawn once and sharp, for a tile. */ small?: boolean; moving?: boolean } = $props();
  let canvas = $state<HTMLCanvasElement>();
  let width = $state(0);
  let height = $state(0);
  let visible = $state(false);
  // Seconds it has moved for. It waits where it is and goes on from there.
  let time = 0;
  const FRAME = 1000 / 30 - 4;

  $effect(() => {
    if (!canvas) return;
    const view = new IntersectionObserver(entries => visible = entries.at(-1)!.isIntersecting);
    view.observe(canvas);
    return () => view.disconnect();
  });
  $effect(() => {
    const pen = canvas?.getContext("2d");
    if (!pen || !width || !height || !visible) return;
    const source = sourceOf(id), view = viewOf(id, width, height);
    // Very large windows get by with fewer dots.
    const dense = Math.min(small ? 2 : 1.5, Math.max(devicePixelRatio, small ? 1.5 : 1), Math.sqrt(1_800_000 / (width * height)));
    pen.canvas.width = Math.round(width * dense);
    pen.canvas.height = Math.round(height * dense);
    const draw = () => stamp(pen, source, { time, ...view });
    const go = moving;
    let drawn = draw(), last = performance.now(), waited = 0, frame = 0;
    function next(now: number) {
      // The first time it still has to be prepared. After a while it never will be.
      if (!drawn) { drawn = draw(); last = now; if (!drawn && ++waited > 900) return; }
      else if (!go) return;
      else if (now - last > FRAME) { time += Math.min(.1, (now - last) / 1000); last = now; draw(); }
      frame = requestAnimationFrame(next);
    }
    frame = requestAnimationFrame(next);
    return () => cancelAnimationFrame(frame);
  });
</script>

<div style:background={plainOf(id)} bind:clientWidth={width} bind:clientHeight={height}><canvas bind:this={canvas}></canvas></div>

<style>
  div, canvas { position: absolute; inset: 0; width: 100%; height: 100%; }
</style>
