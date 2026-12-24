<script lang="ts">
  import { onMount } from "svelte";
  import { calm, Feedback, type Paint } from "../feedback";
  import { looks, type Look, type Moving, type Own } from "../looks";
  import { blend, bytes, type RGB } from "../palette";
  import { average, glide, hear } from "../spectrum";
  import { ink, source, type Inks } from "../visuals";

  // Runs the visualizers that draw into their own moving picture.
  let { name, mode, playing }: { name: Moving; mode: "strip" | "stage"; playing: boolean } = $props();
  let canvas: HTMLCanvasElement;
  let wake = $state.raw<() => void>();
  // Restart a still picture so it takes on new colors.
  $effect(() => { void $source; void $ink; if (playing) wake?.(); });

  const black: RGB = [0, 0, 0];
  const white: RGB = [255, 255, 255];
  const mix = (a: RGB, b: RGB, at: number) => blend(a, b, at) as RGB;
  const authentic = (own: Own) => ({ ramp: own.ramp.map(bytes) as RGB[], first: bytes(own.first), second: bytes(own.second) });
  const themed = ({ bytes: [one, two, three] }: Inks) => ({
    ramp: [mix(one, black, .93), mix(one, black, .62), mix(one, black, .12), three, mix(three, white, .55)], first: two, second: mix(two, white, .5)
  });

  onMount(() => {
    const strip = $state.snapshot(mode) === "strip";
    let screen: Feedback;
    try { screen = new Feedback(canvas, strip ? 96 : 400, strip); }
    catch { return; /* The interface works without it. */ }
    const list: Look[] = looks[$state.snapshot(name)];
    const stop = hear();
    // Fast screens get every second picture, which is still 60 or more.
    const pace = 12;
    const warp = { ...calm };
    let at = Math.floor(Math.random() * list.length);
    let colors = authentic(list[at].own);
    let first = true;
    let frame = 0;
    let last = performance.now();
    let clock = Math.random() * 60;
    let age = 0;
    let live = 0;
    let slow = 0;
    let beatAt = 0;
    let beats = 0;

    function draw(now: number) {
      frame = requestAnimationFrame(draw);
      if (now - last < pace) return;
      const dt = Math.min(.05, (now - last) / 1000);
      last = now;
      live += ((playing ? 1 : 0) - live) * Math.min(1, dt * (playing ? 5 : 2));
      clock += dt * live;
      age += dt * live;
      const { levels, wave } = glide(now);
      const [bass, mid, high] = [average(0, 6), average(8, 20), average(20, 31)].map(level => Math.max(0, level - .2) * 1.2);
      const beat = bass > slow * 1.3 + .05 && now - beatAt > 230;
      if (beat) { beatAt = now; beats++; }
      slow += (bass - slow) * Math.min(1, dt * 2.2);
      // Change over on a kick, or without one if the song has none.
      if (list.length > 1 && (age > 22 && beat || age > 32)) { at = (at + 1) % list.length; age = 0; }
      const look = list[at];
      screen.resize();
      look.draw({ pen: screen.pen, warp, clock, age, dt, levels, wave, bass, mid, high, beat, beats, wide: screen.aspect, tall: screen.high });
      if (live < .05) screen.pen.count = 0;
      screen.step(dt, clock, warp);
      const to = $source === "original" ? authentic(look.own) : themed($ink);
      const ease = first ? 1 : Math.min(1, dt * 1.6);
      first = false;
      colors = { ramp: colors.ramp.map((c, i) => mix(c, to.ramp[i], ease)), first: mix(colors.first, to.first, ease), second: mix(colors.second, to.second, ease) };
      const paint: Paint = { ...colors, gain: look.gain ?? 1.2, bands: look.bands ?? 0 };
      screen.show(clock, paint);
      canvas.style.opacity = String(Math.min(1, live * 1.1) * (strip ? $ink.shine : 1));
      if (!playing && live < .01) { cancelAnimationFrame(frame); frame = 0; }
    }
    wake = () => { if (!frame) { last = performance.now(); frame = requestAnimationFrame(draw); } };
    wake();
    return () => { stop(); cancelAnimationFrame(frame); screen.destroy(); };
  });
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>

<style>canvas { position: absolute; inset: 0; width: 100%; height: 100%; }</style>
