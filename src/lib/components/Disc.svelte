<script lang="ts">
  import Cover from "./Cover.svelte";
  import Gem from "./Gem.svelte";
  import { still } from "../motion";

  let { id, playing = false, size = "100%", seconds = 4.2, picture = false, full = false }: {
    id?: number; playing?: boolean; size?: string;
    /** Print the cover across the whole record instead of only its label. */
    picture?: boolean;
    /** Use the original cover, for a record that fills the window. */
    full?: boolean;
    /** Time for one turn at full speed. */
    seconds?: number;
  } = $props();
  let platter: HTMLElement;
  let spin = $state.raw<Animation>();
  $effect(() => {
    const animation = platter.animate([{ transform: "rotate(0)" }, { transform: "rotate(1turn)" }],
      { duration: seconds * 1000, iterations: Infinity });
    animation.pause();
    spin = animation;
    return () => animation.cancel();
  });

  // Ramp the speed so the disc winds up and coasts to a stop like a turntable.
  $effect(() => {
    const animation = spin;
    if (!animation) return;
    const goal = playing && !$still ? 1 : 0;
    const from = animation.playState === "running" ? animation.playbackRate : 0;
    if (from === goal) return;
    const started = performance.now();
    const length = goal ? 900 : 1300;
    let frame = 0;
    function ramp(now: number) {
      const t = Math.min(1, Math.max(0, now - started) / length);
      const speed = from + (goal - from) * (1 - (1 - t) ** 2);
      animation!.playbackRate = Math.max(.001, speed);
      if (animation!.playState !== "running") animation!.play();
      if (t < 1) frame = requestAnimationFrame(ramp);
      else if (!goal) animation!.pause();
    }
    frame = requestAnimationFrame(ramp);
    return () => cancelAnimationFrame(frame);
  });
</script>

<div class="disc" class:picture={picture && id} style:width={size} aria-hidden="true">
  <div class="platter" bind:this={platter}>
    <div class="label">{#if id}<Cover {id} tile round large {full} />{:else}<Gem size={0} />{/if}</div>
  </div>
  <div class="grooves"></div>
  <div class="sheen"></div>
  <div class="hole"></div>
</div>

<style>
  .disc { position: relative; aspect-ratio: 1; border-radius: 50%; flex: none; }
  .platter, .grooves, .sheen { position: absolute; inset: 0; border-radius: 50%; }
  .platter {
    display: grid; place-items: center; will-change: transform;
    background:
      radial-gradient(circle, transparent 67%, #0009 67.5% 68.5%, transparent 69.5%),
      repeating-radial-gradient(circle, #1b1d27 0 .8px, #0b0c12 1.6px 2.8px);
    box-shadow: inset 0 0 0 1px #ffffff1c, inset 0 0 0 3px #06070b;
  }
  .label { width: 62%; aspect-ratio: 1; border-radius: 50%; display: grid; place-items: center; box-shadow: 0 0 0 2px #06070b, 0 0 0 3px #ffffff1a; background: color-mix(in oklab, var(--bg) 70%, var(--primary)); }
  .label > :global(svg) { width: 62%; height: 62%; }
  /* The light stays put while the record turns beneath it. */
  .sheen {
    background: conic-gradient(from 18deg, transparent 0 5%, #ffffff30 11%, transparent 18% 48%, #ffffff1c 58%, transparent 66%);
    mask: radial-gradient(circle, transparent 44%, #000 45%);
  }
  .grooves { display: none; }
  .picture .label { width: 100%; box-shadow: none; }
  .picture .grooves {
    display: block; box-shadow: inset 0 0 0 1px #ffffff38, inset 0 0 0 3px #0000008c;
    background:
      radial-gradient(circle, #0006 5.5%, transparent 6.5% 21%, #0000004d 21.5% 22.5%, transparent 23% 45%, #00000038 45.5% 46%, transparent 46.5% 58%, #00000038 58.5% 59%, transparent 59.5%),
      repeating-radial-gradient(circle, #00000038 0 .6px, transparent 1.6px 3.4px);
  }
  .picture .sheen { mask: radial-gradient(circle, transparent 7%, #000 24%); }
  .hole { position: absolute; inset: 47%; border-radius: 50%; background: var(--bg); box-shadow: 0 0 0 1px #ffffff40, inset 0 1px 2px #000; }
</style>
