<script lang="ts">
  import "@fontsource-variable/fredoka/index.css";
  import "@fontsource-variable/grenze-gotisch/index.css";
  import "@fontsource-variable/museomoderno/index.css";
  import "@fontsource-variable/orbitron/index.css";
  import "@fontsource-variable/playfair-display/index.css";
  import "@fontsource/bangers/latin.css";
  import "@fontsource/cherry-bomb-one/latin.css";
  import "@fontsource/permanent-marker/latin.css";
  import NameArt from "../src/lib/components/NameArt.svelte";
  import Scenery from "../src/lib/components/Scenery.svelte";
  import { setting, type Effect, type Shape } from "../src/lib/letters";
  import { still } from "../src/lib/motion";
  import { scenery, type Scene } from "../src/lib/scenery";
  import { covers } from "./wall";

  // The top of a profile, to write your own name on.
  const styles: [Effect, Shape, string][] = [
    ["prism", "wide", "Prism"], ["gummy", "bubble", "Gummy"], ["chrome", "tech", "Chrome"], ["neon", "loop", "Neon"], ["toon", "comic", "Toon"],
    ["molten", "gothic", "Molten"], ["hologram", "round", "Hologram"], ["gold", "serif", "Gold"], ["slime", "marker", "Slime"]
  ];
  const banners: Scene[] = ["ribbons", "nebula", "silk", "spectrum", "lights", "facets", "copper", "prisms"];
  const named = Object.fromEntries(scenery);
  let name = $state("");
  let style = $state(0);
  let banner = $state<Scene>("ribbons");
  let node = $state<HTMLElement>();
  let seen = $state(false);
  // It shows what it can until somebody takes over.
  let touched = $state(false);

  $effect(() => {
    if (!node) return;
    const view = new IntersectionObserver(entries => seen = entries.at(-1)!.isIntersecting, { threshold: .4 });
    view.observe(node);
    return () => view.disconnect();
  });
  $effect(() => {
    if (touched || !seen || $still) return;
    const timer = setInterval(() => {
      style = (style + 1) % styles.length;
      if (style % 2 === 0) banner = banners[(banners.indexOf(banner) + 1) % banners.length];
    }, 2800);
    return () => clearInterval(timer);
  });
</script>

<div class="page" bind:this={node}>
  <div class="art">{#key banner}<div class="scene"><Scenery id={banner} moving={!$still} /></div>{/key}</div>
  <div class="who">
    <img src={covers["1999"]} alt="" width="400" height="400" loading="lazy" />
    <p class="name"><NameArt text={name.trim() || "Your name"} effect={styles[style][0]} shape={styles[style][1]} weight={860} dark /></p>
  </div>
</div>
<div class="controls">
  <label>Your name<input type="text" maxlength="22" placeholder="Type it here" autocomplete="off" spellcheck="false" bind:value={name} onfocus={() => touched = true} /></label>
  <div class="styles" role="group" aria-label="Style of the name">
    {#each styles as [, shape, label], i}
      <button type="button" aria-pressed={style === i} style={setting(shape, 640)} onclick={() => { touched = true; style = i; }}>{label}</button>
    {/each}
  </div>
  <div class="banners" role="group" aria-label="Banner">
    {#each banners as id}
      <button type="button" aria-label={named[id]} title={named[id]} aria-pressed={banner === id} onclick={() => { touched = true; banner = id; }}><Scenery {id} small /></button>
    {/each}
  </div>
</div>

<style>
  .page { position: relative; overflow: hidden; height: clamp(300px, 40vw, 520px); border-radius: 22px; box-shadow: 0 0 0 1px var(--line); isolation: isolate; color: #fff; }
  .art { position: absolute; inset: 0; z-index: -1; }
  .art::after { content: ""; position: absolute; inset: 0; background: linear-gradient(to top, #000a, transparent 62%); }
  .scene { position: absolute; inset: 0; animation: arrive .7s both; }
  @keyframes arrive { from { opacity: 0; } }
  .who { position: absolute; left: clamp(20px, 3.4vw, 48px); right: 20px; bottom: clamp(20px, 3vw, 40px); display: flex; align-items: center; gap: clamp(16px, 2.4vw, 34px); }
  img { flex: none; width: clamp(84px, 13vw, 172px); height: auto; border-radius: 50%; box-shadow: 0 0 0 4px #fff, 0 18px 50px #000a; }
  .name { min-width: 0; margin: 0; font-size: clamp(34px, 6.4vw, 92px); line-height: 1.1; color: inherit; }
  .controls { display: grid; grid-template-columns: minmax(200px, 280px) 1fr auto; align-items: end; gap: 20px 28px; padding-top: 20px; }
  label { display: grid; gap: 6px; font-size: 14px; color: var(--muted); }
  input { box-sizing: border-box; width: 100%; height: 48px; padding: 0 16px; border: 1px solid var(--line); border-radius: 12px; background: var(--field); color: var(--text); font: 560 17px var(--font); outline: none; }
  input::placeholder { color: var(--faint); }
  input:focus { border-color: var(--primary); box-shadow: 0 0 0 3px var(--wash); }
  .styles { display: flex; flex-wrap: wrap; gap: 6px; }
  .styles button { min-height: 44px; padding: 0 14px; border: 0; border-radius: 12px; background: var(--field); color: var(--muted); font-size: 16px; cursor: pointer; transition: background-color .18s, color .18s; }
  .styles button:hover { background: var(--raised); color: var(--text); }
  .styles button[aria-pressed=true] { background: var(--text); color: var(--bg); }
  .banners { display: grid; grid-template-columns: repeat(4, 64px); gap: 6px; }
  .banners button { position: relative; overflow: hidden; height: 44px; padding: 0; border: 0; border-radius: 10px; cursor: pointer; background: none; box-shadow: 0 0 0 1px var(--line); transition: box-shadow .18s; }
  .banners button:hover { box-shadow: 0 0 0 1.5px var(--muted); }
  .banners button[aria-pressed=true] { box-shadow: 0 0 0 2px var(--bg), 0 0 0 4px var(--accent); }
  @media (max-width: 1080px) { .controls { grid-template-columns: 1fr; } .banners { grid-template-columns: repeat(8, minmax(0, 72px)); } }
  @media (max-width: 560px) { .banners { grid-template-columns: repeat(4, 1fr); } .who { flex-direction: column; align-items: flex-start; } }
  @media (prefers-reduced-motion: reduce) { .scene { animation: none; } }
</style>
