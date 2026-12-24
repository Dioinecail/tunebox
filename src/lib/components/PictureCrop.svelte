<script lang="ts">
  import { change, choosePicture, profile, type Crop } from "../profile";
  import Icon from "./Icon.svelte";
  import Portrait from "./Portrait.svelte";
  import Sheet from "./Sheet.svelte";

  let { closed }: { closed: () => void } = $props();
  let sheet: Sheet;
  const MOST = 6;
  let natural = $state.raw({ width: 0, height: 0 });
  let room = $state(0);
  // What the circle shows: its middle as a share of the picture, and how much
  // larger it is drawn than needed to fill the circle.
  let x = $state(.5);
  let y = $state(.5);
  let zoom = $state(1);
  let circle = $derived(Math.min(room - 36, 300));
  let scale = $derived(natural.width ? circle / Math.min(natural.width, natural.height) * zoom : 1);
  let width = $derived(natural.width * scale);
  let height = $derived(natural.height * scale);
  /** The circle never leaves the picture. */
  const keep = (value: number, length: number) => Math.min(1 - circle / 2 / length, Math.max(circle / 2 / length, value));
  function place(nextX: number, nextY: number, nextZoom = zoom) {
    zoom = Math.min(MOST, Math.max(1, nextZoom));
    x = keep(nextX, width);
    y = keep(nextY, height);
  }
  function loaded(event: Event) {
    const { naturalWidth, naturalHeight } = event.currentTarget as HTMLImageElement;
    natural = { width: naturalWidth, height: naturalHeight };
    const now = $profile.crop;
    if (now) {
      const side = Math.min(naturalWidth, naturalHeight);
      place(now.x + now.w / 2, now.y + now.h / 2, side / (now.w * naturalWidth));
    } else place(.5, naturalHeight > naturalWidth * 1.1 ? .4 : .5, 1); // Faces are rarely in the lower half.
  }
  let crop = $derived<Crop | undefined>(natural.width ? { x: Math.max(0, x - circle / 2 / width), y: Math.max(0, y - circle / 2 / height), w: Math.min(1, circle / width), h: Math.min(1, circle / height) } : undefined);

  const held = new Map<number, { x: number; y: number }>();
  let holding = $state(false);
  function grab(event: PointerEvent) {
    if (event.button !== 0) return;
    (event.currentTarget as Element).setPointerCapture(event.pointerId);
    held.set(event.pointerId, { x: event.clientX, y: event.clientY });
    holding = true;
  }
  const apart = () => { const [a, b] = [...held.values()]; return Math.hypot(a.x - b.x, a.y - b.y); };
  function drag(event: PointerEvent) {
    const last = held.get(event.pointerId);
    if (!last) return;
    const two = held.size === 2 ? apart() : 0;
    held.set(event.pointerId, { x: event.clientX, y: event.clientY });
    const larger = two ? zoom * apart() / Math.max(1, two) : zoom;
    place(x - (event.clientX - last.x) / held.size / width, y - (event.clientY - last.y) / held.size / height, larger);
  }
  function release(event: PointerEvent) { held.delete(event.pointerId); holding = held.size > 0; }
  /** Zooms towards the pointer, so what is under it stays there. */
  function wheel(event: WheelEvent) {
    event.preventDefault();
    const box = (event.currentTarget as Element).getBoundingClientRect();
    const [dx, dy] = [event.clientX - box.x - box.width / 2, event.clientY - box.y - box.height / 2];
    const [atX, atY] = [x + dx / width, y + dy / height];
    zoom = Math.min(MOST, Math.max(1, zoom * Math.exp(-event.deltaY * .0016)));
    place(atX - dx / width, atY - dy / height);
  }
  function key(event: KeyboardEvent) {
    const step = (event.shiftKey ? 24 : 6);
    const by = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[event.key];
    if (by) place(x + by[0] * step / width, y + by[1] * step / height);
    else if (event.key === "+" || event.key === "=") place(x, y, zoom * 1.1);
    else if (event.key === "-") place(x, y, zoom / 1.1);
    else return;
    event.preventDefault();
  }
  function save() {
    change({ crop: $state.snapshot(crop) });
    sheet.shut();
  }
  async function another() { if (await choosePicture(false)) natural = { width: 0, height: 0 }; }
</script>

<Sheet bind:this={sheet} title="Profile picture" note="Drag the picture into place. Scroll or use the slider to zoom." width={700} {closed}>
  <div class="crop">
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (The arrow keys move the picture.) -->
    <div class="stage" class:holding role="group" tabindex="0" aria-label="Picture. Move it with the arrow keys, zoom with plus and minus." bind:clientWidth={room} style:--circle="{circle}px"
      onpointerdown={grab} onpointermove={drag} onpointerup={release} onpointercancel={release} onwheel={wheel} onkeydown={key}>
      <img src={$profile.picture} alt="" draggable="false" onload={loaded} style:width="{width}px" style:height="{height}px" style:transform="translate({-x * width}px, {-y * height}px)" class:shown={natural.width} />
      <div class="shade"></div>
      <div class="thirds"></div>
    </div>
    <div class="preview">
      <h3>How it will look</h3>
      <div class="large"><Portrait src={$profile.picture} {crop} /></div>
      <div class="small"><span class="tiny"><Portrait src={$profile.picture} {crop} /></span><span>In the side panel</span></div>
    </div>
    <label class="zoom"><Icon name="image" /><input class="slider" type="range" min="0" max="1" step=".001" aria-label="Zoom" value={Math.log(zoom) / Math.log(MOST)} style:--fill="{Math.log(zoom) / Math.log(MOST) * 100}%" oninput={e => place(x, y, MOST ** Number(e.currentTarget.value))} /><Icon name="search" /></label>
  </div>
  {#snippet footer()}
    <button class="other" onclick={another}>Another picture…</button>
    <button disabled={zoom === 1 && x === .5 && y === .5} onclick={() => place(.5, .5, 1)}>Center</button>
    <button class="primary" disabled={!crop} onclick={save}>Use this</button>
  {/snippet}
</Sheet>

<style>
  .crop { display: grid; grid-template-columns: minmax(0, 1fr) 176px; gap: 16px 28px; }
  .stage { position: relative; height: 340px; overflow: hidden; border-radius: 16px; background: #000; cursor: grab; touch-action: none; user-select: none; }
  .stage.holding { cursor: grabbing; }
  img { position: absolute; top: 50%; left: 50%; max-width: none; transform-origin: 0 0; opacity: 0; }
  .shown { opacity: 1; }
  .shade { position: absolute; top: 50%; left: 50%; width: var(--circle); aspect-ratio: 1; translate: -50% -50%; border-radius: 50%; box-shadow: 0 0 0 600px #000000a6, inset 0 0 0 2px #ffffffd9; pointer-events: none; }
  .thirds { position: absolute; top: 50%; left: 50%; width: var(--circle); aspect-ratio: 1; translate: -50% -50%; border-radius: 50%; pointer-events: none; opacity: 0; transition: opacity .2s;
    background: linear-gradient(90deg, transparent calc(33.3% - .5px), #fff9 calc(33.3% - .5px) calc(33.3% + .5px), transparent calc(33.3% + .5px) calc(66.6% - .5px), #fff9 calc(66.6% - .5px) calc(66.6% + .5px), transparent calc(66.6% + .5px)), linear-gradient(transparent calc(33.3% - .5px), #fff9 calc(33.3% - .5px) calc(33.3% + .5px), transparent calc(33.3% + .5px) calc(66.6% - .5px), #fff9 calc(66.6% - .5px) calc(66.6% + .5px), transparent calc(66.6% + .5px)); }
  .holding .thirds { opacity: .7; }
  .preview { display: grid; align-content: start; justify-items: center; gap: 18px; }
  h3 { justify-self: start; font-size: 15px; font-stretch: 100%; letter-spacing: 0; }
  .large { position: relative; width: 156px; aspect-ratio: 1; border-radius: 50%; box-shadow: 0 0 0 4px color-mix(in srgb, var(--text) 92%, transparent), 0 18px 44px var(--shadow); }
  .small { display: flex; align-items: center; gap: 12px; font-size: 14px; color: var(--muted); }
  .tiny { position: relative; width: 26px; height: 26px; flex: none; }
  .zoom { grid-column: 1; display: flex; align-items: center; gap: 14px; color: var(--muted); }
  .zoom :global(svg:first-child) { width: 16px; height: 16px; }
  .zoom :global(svg:last-child) { width: 20px; height: 20px; }
  .other { margin-right: auto; }
  @media(max-width: 660px) {
    .crop { grid-template-columns: minmax(0, 1fr); }
    .stage { height: 260px; }
    .preview { grid-row: 2; grid-template-columns: auto 1fr; align-items: center; gap: 12px 20px; }
    h3 { grid-column: 1 / -1; }
    .large { width: 84px; }
  }
</style>
