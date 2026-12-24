<script lang="ts">
  import { onMount } from "svelte";
  import { Fluid, type Splat } from "../fluid";
  import { average, hear, sample } from "../spectrum";
  import { ink } from "../visuals";

  let { mode, playing }: { mode: "strip" | "stage"; playing: boolean } = $props();
  let canvas: HTMLCanvasElement;
  let wake = $state.raw<() => void>();
  let colors = $ink.linear;
  $effect(() => { colors = $ink.linear; });

  onMount(() => {
    const strip = $state.snapshot(mode) === "strip";
    let fluid: Fluid;
    try { fluid = strip ? new Fluid(canvas, 40, 110) : new Fluid(canvas, 132, 520); }
    catch { return; /* The interface works without the smoke. */ }
    const stop = hear();
    // Nobody can tell a slow drift behind the player from a full-rate one.
    const pace = strip ? 30 : 0;
    let frame = 0;
    let last = performance.now();
    let quiet = 0;
    let slow = 0;
    let beatAt = 0;
    let turn = 0;
    const pushes: Splat[] = [];

    function drive(now: number, dt: number, aspect: number) {
      sample(now);
      const energy = [average(0, 7), average(9, 19), average(20, 31)].map(level => Math.max(0, level - .16) ** 1.6 * 1.5);
      const splats: Splat[] = [];
      energy.forEach((power, i) => {
        if (power < .01) return;
        // The accent is far brighter than the other two, so it needs less dye.
        const dye = power * dt * [1, 1.15, .5][i];
        const force = (strip ? 34 : 15) * power * dt;
        // Opposite pairs balance out. A single source would blow all the smoke
        // to one side of the window.
        for (const side of strip ? [0] : [0, Math.PI]) {
          const angle = now * .00062 * (1 + i * .23) * (i === 1 ? -1 : 1) + i * 1.05 + side;
          const x = strip ? .5 + .47 * Math.sin(angle * .62 + i * 1.3) : .5 + Math.cos(angle) * .34 / aspect;
          const y = strip ? .5 + .32 * Math.cos(angle * 1.7) : .56 + Math.sin(angle) * .34;
          const turn = i === 1 ? -1 : 1;
          const along = strip ? [Math.cos(angle * .62 + i * 1.3), -.35 * Math.sin(angle * 1.7)]
            : [-Math.sin(angle) * turn + Math.cos(angle) * .55, Math.cos(angle) * turn + Math.sin(angle) * .55];
          splats.push({
            x, y, vx: along[0] * force, vy: along[1] * force,
            radius: strip ? .34 : .045 + power * .03, color: colors[i], dye: dye * (strip ? 3.4 : 5.5)
          });
        }
      });
      // A kick is bass that jumps clear of its own recent average.
      const bass = energy[0];
      if (bass > slow * 1.35 + .06 && now - beatAt > 210) {
        beatAt = now;
        turn += 1;
        const count = strip ? 2 : 6;
        for (let i = 0; i < count; i++) {
          const angle = i / count * Math.PI * 2 + turn * .7;
          const color = colors[(turn + i) % 3];
          const push = Math.min(1, bass);
          splats.push(strip
            ? { x: (turn * .37 + i * .5) % 1, y: .5, vx: 0, vy: (i ? 1.5 : -1.5) * push, radius: .4, color, dye: (color === colors[2] ? .14 : .26) * push }
            : { x: .5 + Math.cos(angle) * .29 / aspect, y: .56 + Math.sin(angle) * .29, vx: Math.cos(angle) * 1.5 * push, vy: Math.sin(angle) * 1.5 * push, radius: .05, color, dye: (color === colors[2] ? .2 : .42) * push });
        }
      }
      slow += (bass - slow) * Math.min(1, dt * 2.2);
      return splats;
    }

    function draw(now: number) {
      frame = requestAnimationFrame(draw);
      if (now - last < pace) return;
      const dt = Math.min(.034, (now - last) / 1000);
      last = now;
      fluid.resize();
      const splats = [...(playing ? drive(now, dt, canvas.width / canvas.height) : []), ...pushes.splice(0)];
      quiet = splats.length ? 0 : quiet + dt;
      if (quiet > 7) {
        cancelAnimationFrame(frame);
        frame = 0;
        return;
      }
      fluid.step(dt, splats);
      fluid.show(strip ? 4 : 7, strip ? 1.5 : 1.9, $ink.shine, Math.min(1, $ink.vivid * 2));
    }
    wake = () => {
      quiet = 0;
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
        if (pushes.length < 4) pushes.push({ x, y, vx, vy, radius: .035, color: colors[2], dye: speed * .22 });
        wake?.();
      }
      from = { x, y };
    }
    if (!strip) addEventListener("pointermove", stir, { passive: true });
    return () => {
      stop();
      cancelAnimationFrame(frame);
      removeEventListener("pointermove", stir);
      fluid.destroy();
    };
  });
  $effect(() => { if (playing) wake?.(); });
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>

<style>canvas { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }</style>
