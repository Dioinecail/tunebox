<script lang="ts">
  import { backdrops } from "../backdrops";
  import { rgb, stamp } from "../glsl";
  import { still } from "../motion";
  import { lookOf, rolls, waits, watch, type Edition } from "../recap";
  import Icon from "./Icon.svelte";

  // A recap as a poster. Its picture comes alive under the pointer.
  let { edition, today = 0, wide = false }: { edition: Edition; /** Tells how long a locked one takes. */ today?: number; /** Flat, for the home page. */ wide?: boolean } = $props();
  let canvas: HTMLCanvasElement;
  let over = $state(false);
  let seen = $state(false);
  let look = $derived((void $rolls, lookOf(edition)));
  let mood = $derived(look.moods[0]);
  let time = 14;
  $effect(() => {
    const view = new IntersectionObserver(entries => seen = entries.at(-1)!.isIntersecting);
    view.observe(canvas);
    return () => view.disconnect();
  });
  $effect(() => {
    if (!seen) return;
    const context = canvas.getContext("2d")!;
    const colors = mood.slice(0, 3).flatMap(rgb);
    const source = backdrops[look.backdrop];
    const moving = over && !$still && !locked;
    let frame = 0;
    let last = performance.now();
    function draw(now: number) {
      const scale = Math.min(1.5, devicePixelRatio);
      const width = Math.round(canvas.clientWidth * scale), height = Math.round(canvas.clientHeight * scale);
      if (canvas.width !== width || canvas.height !== height) { canvas.width = width; canvas.height = height; }
      if (moving) time += Math.min(.05, (now - last) / 1000);
      last = now;
      const done = stamp(context, source, { time, aspect: width / Math.max(1, height), change: 1, bass: 0, grain: 1, wipe: 0, pan: [0, 0], from: colors, to: colors });
      if (!done || moving) frame = requestAnimationFrame(draw);
    }
    frame = requestAnimationFrame(draw);
    return () => cancelAnimationFrame(frame);
  });
  let locked = $derived(edition.state === "locked");
  let wait = $derived(waits(edition, today));
  let words = $derived({ now: "Play your recap so far", ready: "Play your recap", locked: `Locked. ${wait.title}. ${wait.ask}` }[edition.state]);
</script>

<button class="poster halo" class:wide class:locked disabled={locked} style:--ground={mood[0]} style:--ink={mood[3]} style:--one={mood[1]} aria-label="{edition.title}, {edition.detail}. {words}" title={locked ? undefined : words}
  onpointerenter={() => over = true} onpointerleave={() => over = false} onfocus={() => over = true} onblur={() => over = false} onclick={() => watch(edition)}>
  <canvas bind:this={canvas}></canvas>
  <span class="words"><strong style:--letters={edition.title.length}>{edition.title}</strong><small>{edition.detail}{wide ? edition.state === "now" ? ". You unlocked your recap so far" : ". You unlocked your recap" : ""}</small></span>
  {#if locked}
    <span class="lock"><i><Icon name="lock" /></i><b>{wait.title}</b><span>{wait.ask}</span>{#if edition.from <= today}<i class="way" style:--share={Math.min(1, edition.plays / edition.need)}></i><span>{Math.min(edition.plays, edition.need)} of {edition.need} songs</span>{/if}</span>
  {:else}
    {#if edition.state === "now"}<em>So far</em>{/if}
    <i class="go"><Icon name="play" /></i>
  {/if}
</button>

<style>
  .poster { position: relative; isolation: isolate; display: block; width: 100%; height: 100%; min-width: 0; padding: 0; border-radius: 16px; overflow: hidden; text-align: left; color: var(--ink); background: var(--ground); container-type: size; }
  .poster:hover:enabled { background: var(--ground); color: var(--ink); }
  canvas { position: absolute; inset: 0; z-index: -1; width: 100%; height: 100%; transition: scale .7s var(--out); }
  .poster:hover canvas { scale: 1.05; }
  .words { position: absolute; inset: auto 0 0; display: grid; gap: 3px; padding: 60px 16px 15px; background: linear-gradient(transparent, color-mix(in srgb, var(--ground) 82%, transparent) 46%, var(--ground)); }
  strong { font-size: min(76px, 48cqh, calc((100cqw - 34px) / max(4, var(--letters)) / .69)); font-weight: 880; font-stretch: 116%; letter-spacing: -.05em; line-height: .95; white-space: nowrap; }
  small { font-size: 13px; font-weight: 560; line-height: 1.3; opacity: .86; }
  em { position: absolute; top: 11px; left: 11px; padding: 4px 10px; border-radius: 99px; font-size: 12px; font-style: normal; font-weight: 700; color: var(--ground); background: var(--ink); }
  .go { position: absolute; top: 10px; right: 10px; display: grid; place-items: center; width: 38px; height: 38px; border-radius: 50%; color: var(--ground); background: var(--ink); transition: scale .4s var(--spring); }
  .go :global(svg) { width: 16px; height: 16px; }
  .poster:hover .go, .poster:focus-visible .go { scale: 1.12; }
  .poster:disabled { opacity: 1; cursor: default; }
  .locked { color: var(--text); background: var(--raised); }
  .locked canvas, .locked:hover canvas { filter: grayscale(1) contrast(.6) blur(7px); opacity: .3; scale: 1.08; }
  .locked .words { color: var(--muted); background: none; }
  .lock { position: absolute; inset: 0 0 74px; display: grid; justify-items: center; align-content: center; gap: 5px; padding: 0 18px; text-align: center; font-size: 13.5px; font-weight: 540; line-height: 1.4; color: color-mix(in srgb, var(--text) 78%, transparent); }
  .lock > i:first-child { display: grid; place-items: center; width: 50px; height: 50px; margin-bottom: 6px; border-radius: 50%; color: var(--text); background: color-mix(in srgb, var(--text) 13%, transparent); }
  .lock :global(svg) { width: 22px; height: 22px; }
  .lock b { font-size: 19px; font-weight: 720; line-height: 1.2; color: var(--text); }
  @container (height < 220px) { .lock { inset: 0; } .lock > i:first-child, .locked .words { display: none; } }
  .way { width: min(190px, 84%); height: 6px; margin-top: 8px; border-radius: 3px; background: linear-gradient(90deg, var(--primary) calc(var(--share) * 100%), color-mix(in oklab, var(--text) 16%, transparent) 0); }
  .wide .words { inset: 0 auto 0 0; align-content: center; width: min(70%, 560px); padding: 0 40px 0 22px; background: linear-gradient(90deg, var(--ground) 30%, color-mix(in srgb, var(--ground) 70%, transparent) 66%, transparent); }
  .wide em { display: none; }
  .wide .go { top: calc(50% - 19px); right: 64px; }
  .wide strong { font-size: 30px; }
</style>
