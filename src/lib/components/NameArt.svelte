<script module lang="ts">
  import { picture } from "../covers";
  import { shared } from "../glsl";
  // One cover is kept ready for every name that wears it.
  let worn: { id: number; press: unknown; texture: Promise<WebGLTexture | undefined> } | undefined;
  function dressed(id: number | undefined) {
    const press = shared();
    if (!id || !press) return Promise.resolve(undefined);
    if (worn?.id !== id || worn.press !== press) {
      const old = worn;
      worn = { id, press, texture: picture(id).then(cover => cover && press.texture(cover)) };
      if (old?.press === press) void old.texture.then(texture => { if (texture) setTimeout(() => press.gl.deleteTexture(texture), 1000); });
    }
    return worn.texture;
  }
</script>

<script lang="ts">
  import { stamp, rgb } from "../glsl";
  import { carve, effects, ROOM, setting, shapes, type Carved, type Effect, type Shape } from "../letters";
  import { still } from "../motion";
  import { look } from "../theme";

  // Words filled by a shader. The real text stays underneath for reading aloud
  // and copying, and shows whenever the effect can't be drawn.
  let { text, effect: finish, shape = "wide", weight, cover, inks, recolor = false, dark, pace = 1, moving = true }: {
    text: string; effect: Effect; shape?: Shape;
    /** How heavy the letters are, from 100 to 900. */
    weight?: number;
    /** The song whose cover fills the letters, for that effect. */
    cover?: number;
    /** Three colors to use instead of the theme's. */
    inks?: string[];
    /** Dyes materials that have colors of their own, such as gold, as well. */
    recolor?: boolean; dark?: boolean;
    /** How fast it moves, with 1 as usual and 0 as not at all. */
    pace?: number;
    /** Stands still when false. */
    moving?: boolean;
  } = $props();
  let words = $state<HTMLElement>();
  let canvas = $state<HTMLCanvasElement>();
  let carved = $state.raw<Carved>();
  let skin = $state.raw<WebGLTexture>();
  let drawn = $state(false);
  let visible = $state(false);
  let ready = $state(0);
  let density = $state(1);
  // Changing the pace goes on from where the picture is.
  let speed = $derived(Math.max(0, pace));
  let art = $derived(finish !== "plain");

  /** Finds where the browser put every line of the text. */
  function measure(node: HTMLElement) {
    const style = getComputedStyle(node);
    const em = parseFloat(style.fontSize);
    const box = node.getBoundingClientRect();
    // Parents may be scaled or turned, and measuring sees the result.
    const zoom = box.width / node.offsetWidth || 1;
    const content = node.firstChild;
    if (!content || !box.width) return;
    const font = `${style.fontWeight} ${em}px ${style.fontFamily}`;
    const pen = document.createElement("canvas").getContext("2d")!;
    pen.font = font;
    pen.fontStretch = shapes[shape].step as CanvasFontStretch;
    const { fontBoundingBoxAscent: rise, actualBoundingBoxAscent: tall } = pen.measureText("H");
    const range = document.createRange();
    const lines: { text: string; x: number; y: number }[] = [];
    let at = 0;
    let last = -Infinity;
    for (const letter of text) {
      range.setStart(content, at);
      range.setEnd(content, at += letter.length);
      const place = range.getClientRects()[0];
      if (!place) continue;
      const y = (place.top - box.top) / zoom + rise;
      if (y > last + em * .4) { lines.push({ text: "", x: (place.left - box.left) / zoom + em * ROOM, y: y + em * ROOM }); last = y; }
      lines.at(-1)!.text += letter;
    }
    const shown = lines.filter(line => line.text.trim() && line.y - em * ROOM < node.offsetHeight + em * .1);
    if (!shown.length) return;
    return {
      lines: shown.map(line => ({ ...line, text: line.text.trimEnd() })), em, font, tall: tall / em || .69, stretch: shapes[shape].step, spacing: style.letterSpacing === "normal" ? "0px" : style.letterSpacing,
      line: shown[1] ? shown[1].y - shown[0].y : em * 1.2, width: node.offsetWidth + em * ROOM * 2, height: node.offsetHeight + em * ROOM * 2,
      scale: Math.min(2, devicePixelRatio * Math.max(1, zoom))
    };
  }

  $effect(() => {
    void document.fonts.ready.then(() => ready++);
    const node = words;
    if (!node) return;
    const size = new ResizeObserver(() => ready++);
    size.observe(node);
    const view = new IntersectionObserver(entries => visible = entries.at(-1)!.isIntersecting);
    view.observe(node);
    return () => { size.disconnect(); view.disconnect(); };
  });
  // A font is only read once something is written in it, and canvases don't wait.
  $effect(() => {
    const { family } = shapes[shape];
    if (!family) return;
    let live = true;
    void document.fonts.load(`40px "${family}"`, text).then(() => { if (live) ready++; }, () => { /* The usual letters do. */ });
    return () => { live = false; };
  });
  $effect(() => {
    void [ready, text, shape, weight, density];
    const node = words;
    if (!art || !node || !text) { carved = undefined; drawn = false; return; }
    let made: Carved | undefined;
    // The browser has to place the letters first. Typing quickly skips some.
    const frame = requestAnimationFrame(() => {
      const script = measure(node);
      if (script) carved = made = carve(script);
    });
    return () => { cancelAnimationFrame(frame); const old = made; if (old) setTimeout(() => old.destroy(), 200); };
  });
  $effect(() => {
    if (finish !== "cover") return;
    let live = true;
    void dressed(cover).then(texture => { if (live) skin = texture; });
    return () => { live = false; };
  });

  function themed(node: Element) {
    // A preview can wear another theme than the app.
    const style = getComputedStyle(node.closest("[data-theme]") ?? document.documentElement);
    const color = (name: string) => style.getPropertyValue(name).trim();
    return { inks: color("--inks").split(/\s+/), text: color("--text"), dark: color("color-scheme") !== "light" };
  }
  $effect(() => {
    void $look;
    const [set, node] = [carved, canvas];
    if (!set || !node || !visible) return;
    const theme = themed(node);
    // Without a cover there are still the colors of the theme.
    const { source } = effects[finish === "cover" && !skin ? "aurora" : finish];
    node.width = set.width;
    node.height = set.height;
    const context = node.getContext("2d")!;
    const colors = { inks: (inks ?? theme.inks).flatMap(rgb), text: rgb(theme.text), dark: dark ?? theme.dark ? 1 : 0, own: recolor && inks ? 1 : 0, ...(skin && { cover: skin }) };
    const quiet = $still || !moving || !speed;
    let gaze = [0, 0];
    let goal = [0, 0];
    let frame = 0;
    // Every name starts somewhere else, so neighbours don't move in step.
    let time = 4 + text.length * .9;
    let last = performance.now();
    function draw(now: number) {
      if (!set!.alive()) { ready++; return; }
      time += Math.min(.1, (now - last) / 1000) * speed;
      last = now;
      gaze = gaze.map((value, i) => value + (goal[i] - value) * .08);
      const done = stamp(context, source, { ...set!.values, ...colors, gaze, time: quiet ? 6 : time });
      if (done) drawn = true;
      if (!done || !quiet) frame = requestAnimationFrame(draw);
    }
    frame = requestAnimationFrame(draw);
    function follow(event: PointerEvent) {
      const box = node!.getBoundingClientRect();
      const side = (value: number) => Math.max(-1, Math.min(1, value));
      goal = [side((event.clientX - box.x - box.width / 2) / box.width), side((event.clientY - box.y - box.height / 2) / innerHeight * 2)];
    }
    if (!quiet) addEventListener("pointermove", follow, { passive: true });
    return () => { cancelAnimationFrame(frame); removeEventListener("pointermove", follow); };
  });
</script>

<svelte:window bind:devicePixelRatio={null, value => density = value ?? 1} />
<span class="art" style={setting(shape, weight)} style:color={art ? undefined : inks?.[0]}><span class="words" class:drawn={art && drawn} bind:this={words}>{text}</span>{#if art}<canvas bind:this={canvas} class:drawn style:inset="{-ROOM}em" aria-hidden="true"></canvas>{/if}</span>

<style>
  .art { position: relative; display: block; width: fit-content; max-width: 100%; }
  .words { display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; overflow-wrap: anywhere; padding-bottom: .1em; }
  .words.drawn { color: transparent; text-shadow: none; }
  canvas { position: absolute; width: calc(100% + 1em); height: calc(100% + 1em); pointer-events: none; opacity: 0; }
  canvas.drawn { opacity: 1; }
</style>
