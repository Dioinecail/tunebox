<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { fade } from "svelte/transition";
  import { backdrops, wipes } from "../backdrops";
  import { badges, countBadges } from "../badges";
  import { commands, type Recap_Serialize as Recap } from "../bindings";
  import { changed, warn } from "../desk";
  import { Press, rgb } from "../glsl";
  import { still } from "../motion";
  import { contrast } from "../palette";
  import { playSongs } from "../play";
  import { dayDate } from "../profile";
  import { formats, lookOf, reroll, script, type Edition, type Format, type Mood } from "../recap";
  import { hear, music } from "../spectrum";
  import { player, send } from "../stores/player";
  import { loadPlaylists } from "../stores/playlists";
  import Cover from "./Cover.svelte";
  import Festoon from "./Festoon.svelte";
  import Icon from "./Icon.svelte";
  import Notice from "./Notice.svelte";
  import RecapScene from "./RecapScene.svelte";
  import SlidingTabs from "./SlidingTabs.svelte";

  let { edition, closed }: { edition: Edition; closed: () => void } = $props();
  let dialog: HTMLDialogElement;
  let canvas: HTMLCanvasElement;
  let room: HTMLDivElement;
  let bars = $state<HTMLElement[]>([]);
  let plane = $state<HTMLDivElement>();
  let rider = $state<HTMLElement>();
  let recap = $state.raw<Recap>();
  let failed = $state(false);
  let retry = $state(0);
  // svelte-ignore state_referenced_locally (Another recap gets a new component.)
  let format = $state<Format>(edition.format);
  let index = $state(0);
  let before = $state<number>();
  let paused = $state(false);
  let holding = $state(false);
  let kept = $state(false);
  let [wide, high] = $state([0, 0]);

  let span = $derived<[number, number]>([edition.from, edition.to]);
  // svelte-ignore state_referenced_locally (It keeps this look until it is closed.)
  const look = lookOf(edition);
  $effect(() => {
    void retry;
    failed = false;
    commands.getRecap(...span).then(found => recap = found, () => failed = true);
  });
  let earned = $derived(($badges?.list ?? []).filter(badge => badge.earned.some(day => day >= span[0] && day <= span[1])).sort((a, b) => b.earned.length - a.earned.length));
  let scenes = $derived(recap ? script(recap, format, edition.world, earned) : []);
  let scene = $derived(scenes[Math.min(index, scenes.length - 1)]);
  let opening = $derived(scenes.findIndex(scene => scene.at === "title"));
  /** The title and the end have the main colors, and the pages between take turns. */
  function moodOf(at: number): Mood {
    const kind = scenes[at]?.at;
    if (!kind || kind === "title" || kind === "end") return look.moods[0];
    return look.moods[(at < opening ? 1 : at - opening) % look.moods.length];
  }
  const readable = (fill: string) => contrast(fill, "#ffffff") > contrast(fill, "#0a0508") ? "#ffffff" : "#0a0508";
  const dress = ([bg, one, two, text]: Mood) => `--bg:${bg};--text:${text};--primary:${one};--secondary:${two};--accent:${two};--live:${contrast(two, bg) > 1.6 ? two : text};--link:${text};--on-primary:${readable(one)};--on-accent:${readable(two)};` +
    `--muted:color-mix(in oklab,${text} 88%,${bg});--surface:color-mix(in oklab,${bg} 90%,${text});--raised:color-mix(in oklab,${bg} 82%,${text});--field:color-mix(in oklab,${bg} 86%,${text});--line:color-mix(in oklab,${bg} 68%,${text})`;

  // Moving through the pages.
  let elapsed = 0;
  let last = $derived(index >= scenes.length - 1);
  function show(next: number) {
    if (next < 0 || next >= scenes.length || next === index) { elapsed = 0; return; }
    before = index;
    index = next;
    elapsed = 0;
    turn();
  }
  function change(next: Format) {
    if (next === format) return;
    format = next;
    restart();
  }
  function restart() {
    before = undefined;
    index = 0;
    elapsed = 0;
    paused = false;
    settle();
  }
  const step = (by: number) => show(index + by);
  // The keys go on working when the button that was pressed leaves with its page.
  $effect(() => {
    void [index, format];
    const active = document.activeElement;
    if (active !== room && (!dialog.contains(active) || room.contains(active) || active?.matches(":disabled"))) room.focus({ preventScroll: true });
  });

  // The backdrop, and in a journey the camera. Both follow one clock.
  let press: Press | undefined;
  let blend = { from: [] as number[], to: [] as number[], start: 0, length: 1 };
  const STEP = 1.3;
  type Stop = { x: number; y: number; turn: number };
  const stop = (i: number): Stop => ({ x: i * STEP, y: Math.sin(i * 1.7) * .46, turn: Math.sin(i * 2.3) * 5 });
  let camera: Stop & { from: Stop; to: Stop; start: number } = { ...stop(0), from: stop(0), to: stop(0), start: -1e9 };
  const colors = (mood: Mood) => mood.slice(0, 3).flatMap(rgb);
  function turn() {
    const now = performance.now();
    blend = { from: blend.to.length ? blend.to : colors(moodOf(index)), to: colors(moodOf(index)), start: now, length: $still ? 1 : format === "journey" ? 1500 : 950 };
    camera.from = { x: camera.x, y: camera.y, turn: camera.turn };
    camera.to = stop(index);
    camera.start = now;
  }
  function settle() {
    turn();
    camera = { ...stop(0), from: stop(0), to: stop(0), start: -1e9 };
  }
  $effect(() => { if (recap) untrack(settle); });
  // The route runs along below the pages, through every stop.
  const LOW = .4;
  let route = $derived(scenes.map((_, i) => {
    const [a, b] = [stop(i - 1), stop(i)];
    const at = (x: number, y: number) => `${(x * wide).toFixed(1)} ${((y + LOW) * high).toFixed(1)}`;
    return i ? `C${at(a.x + STEP / 2, a.y)} ${at(b.x - STEP / 2, b.y)} ${at(b.x, b.y)}` : `M${at(b.x, b.y)}`;
  }).join(""));

  onMount(() => {
    dialog.showModal();
    if (!$badges) void countBadges();
    try { press = new Press(canvas); } catch { /* Plain colors do as well. */ }
    const source = backdrops[look.backdrop];
    const quiet = hear();
    let frame = 0;
    let past = performance.now();
    let time = 20;
    let bass = 0;
    let quality = Math.min(1.5, devicePixelRatio);
    let slow = 16;
    let drawn = 0;
    function draw(now: number) {
      frame = requestAnimationFrame(draw);
      const dt = Math.min(.1, (now - past) / 1000);
      past = now;
      const current = scenes[index];
      if (current && !paused && !holding && !$still && !document.hidden && current.seconds) {
        elapsed += dt;
        if (elapsed >= current.seconds) step(1);
      }
      bars[index]?.style.setProperty("--done", String(current?.seconds ? Math.min(1, elapsed / current.seconds) : 1));

      let pan = [0, 0];
      if (format === "journey") {
        const t = $still ? 1 : Math.min(1, (now - camera.start) / 1700);
        const s = t < .5 ? 4 * t ** 3 : 1 - (2 - 2 * t) ** 3 / 2;
        const { from, to } = camera;
        // The same curve as the route, so the rider never leaves it.
        camera.x = from.x + (to.x - from.x) * (1.5 * s * (1 - s) + s ** 3);
        camera.y = from.y + (to.y - from.y) * (3 * s * s - 2 * s ** 3);
        camera.turn = from.turn + (to.turn - from.turn) * s;
        const away = 1 - .3 * Math.sin(Math.PI * s);
        if (plane) plane.style.transform = `scale(${away.toFixed(4)}) rotate(${(-camera.turn).toFixed(3)}deg) translate(${(-camera.x * wide).toFixed(1)}px, ${(-camera.y * high).toFixed(1)}px)`;
        if (rider) rider.style.transform = `translate(${(camera.x * wide).toFixed(1)}px, ${((camera.y + LOW) * high).toFixed(1)}px) rotate(${(camera.x * 200).toFixed(1)}deg)`;
        pan = [camera.x * 2.2, -camera.y * 1.6];
      }
      if (!press || !wide) return;
      if (!$still) time += dt;
      music.sample(now);
      bass += (music.average(0, 4) - bass) * Math.min(1, dt * 6);
      // Slower computers get a softer picture instead of a jerky one.
      if (dt < .09) slow += (dt * 1000 - slow) * .04;
      if (++drawn > 90 && slow > 25 && quality > .5) { quality *= .8; drawn = 0; slow = 16; }
      const scale = Math.min(quality, Math.sqrt(2.6e6 / (wide * high)));
      press.resize(Math.round(wide * scale), Math.round(high * scale));
      const t = Math.min(1, (now - blend.start) / blend.length);
      press.draw(source, { time, aspect: wide / high, change: t < 1 ? 1 - (1 - t) ** 2.4 : 1, bass, grain: $still ? 0 : 1, wipe: format === "journey" || $still ? wipes.fade : wipes[look.wipe], pan, from: blend.from, to: blend.to }, canvas.width, canvas.height);
    }
    frame = requestAnimationFrame(draw);
    return () => { cancelAnimationFrame(frame); quiet(); press?.destroy(); };
  });

  // Holding the page stops the clock, and a click moves on.
  let since = 0;
  const own = (event: Event) => !!(event.target as Element).closest("button, a, .chart, .dial, header");
  function grab(event: PointerEvent) { if (event.button === 0 && !own(event)) { since = performance.now(); holding = true; } }
  function release(event: PointerEvent) {
    if (!holding) return;
    holding = false;
    if (event.type === "pointerup" && performance.now() - since < 280 && !(last && event.clientX > wide * .3)) step(event.clientX < wide * .3 ? -1 : 1);
  }
  function key(event: KeyboardEvent) {
    if (event.ctrlKey || event.altKey || event.metaKey) return;
    const button = event.target instanceof HTMLButtonElement;
    const inside = (event.target as Element).closest(".chart, .dial, [role=group][tabindex]");
    if (event.key === " " && !button) { if (!event.repeat) paused = !paused; }
    else if (inside) return;
    else if (event.key === "ArrowRight" || event.key === "PageDown") step(1);
    else if (event.key === "ArrowLeft" || event.key === "PageUp") step(-1);
    else if (event.key === "Home") show(0);
    else if (event.key === "End") show(scenes.length - 1);
    else return;
    event.preventDefault();
  }

  let best = $derived(recap?.stats.top_songs.map(song => song.track.id) ?? []);
  let playing = $derived($player?.status === "Playing" && best.includes($player.track?.id ?? 0));
  function play() {
    if (best.includes($player?.track?.id ?? 0)) void send($player?.status === "Playing" ? commands.pause() : commands.resume());
    else void playSongs(best);
  }
  async function keep() {
    const year = dayDate(edition.from).getUTCFullYear();
    const name = edition.world === "year" ? `My ${year}` : `${edition.title} ${year}`;
    for (let copy = 1; copy < 10; copy++) {
      try {
        await commands.createPlaylist(copy > 1 ? `${name} (${copy})` : name, best);
        kept = true;
        await loadPlaylists();
        changed();
        return;
      } catch (e) { if (e !== "PlaylistName") break; }
    }
    if (!kept) warn("Couldn’t save the playlist.");
  }
  // While flying on, the page before stays where it was.
  let shown = $derived(format !== "journey" ? [index] : [...new Set([before ?? index, index])].filter(i => i < scenes.length).sort((a, b) => a - b));
  let board = $derived(scene?.at === "place" && recap ? scene.of === "song"
    ? recap.stats.top_songs.slice(0, 5).map(({ track }) => track.id) : recap.stats.top_artists.slice(0, 3).map(artist => artist.cover_id) : []);
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions (Every action also has a button or key.) -->
<dialog class="recap" bind:this={dialog} aria-label="Recap: {edition.title}" style="{dress(moodOf(index))};--enter:recap-{look.enter};--under:{look.under ?? "40px"}" onclose={e => { if (e.target === dialog) { reroll(edition); closed(); } }} onkeydown={key} onpointerdown={grab} onpointerup={release} onpointercancel={release} onpointerleave={release}>
  <canvas bind:this={canvas} aria-hidden="true"></canvas>
  <!-- svelte-ignore a11y_autofocus (The keys should work right away.) -->
  <div class="room" bind:this={room} tabindex="-1" autofocus bind:clientWidth={wide} bind:clientHeight={high}>
    {#if failed}
      <div class="note" role="alert"><p>Couldn’t load your recap.</p><button onclick={() => retry++}>Retry</button></div>
    {:else if recap && !recap.stats.plays}
      <div class="note"><p>Nothing was played in this time.</p><button onclick={() => dialog.close()}>Close</button></div>
    {:else if recap && scene}
      {#if format === "journey"}
        <div class="plane" bind:this={plane}>
          <svg class="route" aria-hidden="true"><path d={route} /></svg>
          {#each shown as i (i)}
            <div class="page" class:gone={i !== index} inert={i !== index} style="{dress(moodOf(i))};transform:translate({stop(i).x * wide}px, {stop(i).y * high}px) rotate({stop(i).turn}deg)" style:--wait="650ms">
              <RecapScene scene={scenes[i]} {recap} {edition} {span} mood={moodOf(i)} badges={earned} {look} {format} {playing} {play} {keep} {kept} again={restart} {change} />
            </div>
          {/each}
          <i class="rider" bind:this={rider}><Icon name={look.rider} /></i>
        </div>
      {:else}
        {#key `${format}${index}`}
          <div class="page" style={dress(moodOf(index))} out:fade={{ duration: $still ? 0 : 240 }}>
            <RecapScene {scene} {recap} {edition} {span} mood={moodOf(index)} badges={earned} {look} {format} {playing} {play} {keep} {kept} again={restart} {change} />
          </div>
        {/key}
        {#if board.length}
          <ol class="board" aria-hidden="true" transition:fade={{ duration: 200 }}>{#each board as id, i (i)}<li class:done={i + 1 >= (scene.place ?? 0)} class:now={i + 1 === scene.place}>{#if i + 1 >= (scene.place ?? 0)}<Cover {id} fill />{:else}<b>{i + 1}</b>{/if}</li>{/each}</ol>
        {/if}
      {/if}
    {/if}
  </div>
  {#key scene?.place === 1 || scene?.at === "end" ? index : 0}<Festoon backdrop={look.backdrop} burst={scene?.place === 1 || edition.world === "newyear" && (scene?.at === "title" || scene?.at === "end")} />{/key}
  <header>
    <div class="bars" role="group" aria-label="Page {index + 1} of {scenes.length}">{#each scenes as _, i (i)}<button tabindex="-1" aria-label="Go to page {i + 1}" class:done={i < index} class:now={i === index} onclick={() => show(i)}><i bind:this={bars[i]}></i></button>{/each}</div>
    <div class="tools">
      <button title="Close (Esc)" aria-label="Close" onclick={() => dialog.close()}><Icon name="close" /></button>
      <SlidingTabs tabs={formats} bind:value={() => format, change} label="How it plays" />
      <span></span>
      {#if best.length}<button title={playing ? "Pause the music" : "Play your top songs along with it"} aria-label="Music" aria-pressed={playing} onclick={play}><Icon name="sound" /></button>{/if}
      <button title="Back (Left arrow)" aria-label="Back" disabled={!index} onclick={() => step(-1)}><Icon name="left" /></button>
      {#if !$still}<button title={paused ? "Continue (Space)" : "Pause (Space)"} aria-label={paused ? "Continue" : "Pause"} disabled={last} onclick={() => paused = !paused}><Icon name={paused ? "play" : "pause"} /></button>{/if}
      <button title="Next (Right arrow)" aria-label="Next" disabled={last} onclick={() => step(1)}><Icon name="right" /></button>
    </div>
  </header>
  <div class="notices"><Notice /></div>
</dialog>

<style>
  .recap { position: fixed; inset: 0; margin: 0; padding: 0; border: 0; border-radius: 0; width: 100vw; height: 100vh; max-width: none; max-height: none; overflow: hidden; background: var(--bg); color: var(--text); user-select: none; }
  canvas { position: absolute; inset: 0; width: 100%; height: 100%; }
  .room { position: absolute; inset: 0; overflow: hidden; outline: none; }
  .plane { position: absolute; inset: 0; will-change: transform; }
  .page { position: absolute; inset: 0; container-type: size; }
  .plane .page { --under: max(88px, 14.5vh); transition: opacity .5s .7s; }
  .plane .gone { opacity: 0; }
  .route { position: absolute; top: 50%; left: 50%; width: 1px; height: 1px; overflow: visible; }
  .route path { fill: none; stroke: var(--accent); stroke-width: 5; stroke-linecap: round; stroke-dasharray: .1 17; }
  .rider { position: absolute; top: calc(50% - 23px); left: calc(50% - 23px); display: grid; place-items: center; width: 46px; height: 46px; border-radius: 50%; color: var(--on-accent); background: var(--accent); box-shadow: 0 8px 24px #0006; }
  .rider :global(svg) { width: 24px; height: 24px; }
  .note { position: absolute; inset: 0; display: grid; place-content: center; justify-items: center; gap: 14px; }
  .note p { margin: 0; font-size: 20px; color: var(--text); }
  .note button { color: var(--text); background: var(--raised); border-radius: 99px; padding: 10px 20px; }

  .board { position: absolute; left: 50%; bottom: 22px; translate: -50%; display: flex; gap: 10px; margin: 0; padding: 0; list-style: none; }
  .board li { position: relative; display: grid; place-items: center; width: 44px; height: 44px; border-radius: 10px; overflow: hidden; color: var(--text); background: color-mix(in srgb, var(--bg) 78%, transparent); box-shadow: inset 0 0 0 2px color-mix(in srgb, var(--text) 40%, transparent); }
  .board .now { box-shadow: 0 0 0 3px var(--text); }
  .board b { font-size: 19px; font-weight: 820; }

  header { position: absolute; inset: 0 0 auto; display: grid; gap: 4px; padding: 10px 14px; }
  .bars { display: flex; gap: 4px; }
  .bars button { flex: 1; min-width: 0; padding: 6px 0; border-radius: 4px; }
  .bars button:hover:enabled { background: none; }
  .bars i { display: block; width: 100%; height: 4px; border-radius: 2px; background: linear-gradient(90deg, var(--text) calc(var(--done, 0) * 100%), color-mix(in srgb, var(--text) 30%, transparent) 0); transition: height .15s; }
  .bars .done i { background: var(--text); }
  .bars button:not(.now, .done) i { background: color-mix(in srgb, var(--text) 30%, transparent); }
  .bars button:hover i { height: 7px; margin-block: -1.5px; }
  .tools { display: flex; align-items: center; gap: 6px; min-width: 0; }
  .tools span { flex: 1; }
  .tools > button { flex: none; width: 42px; height: 42px; padding: 0; border-radius: 50%; color: var(--text); background: color-mix(in srgb, var(--bg) 74%, transparent); }
  .tools > button:hover:enabled { color: var(--bg); background: var(--text); }
  .tools > button[aria-pressed=true] { color: var(--on-accent); background: var(--accent); }
  .tools > button :global(svg) { width: 20px; height: 20px; }
  .notices { position: absolute; inset: auto 0 0; display: grid; pointer-events: none; }
  .notices > :global(*) { grid-area: auto; }
  @media(max-width: 560px) { .tools { gap: 3px; } .tools > button { width: 36px; height: 36px; } }
</style>
