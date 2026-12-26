<script lang="ts">
  import { change, choosePicture, cropPicture, dyed, inksOf, profile, removePicture, type Crop } from "../profile";
  import { pan } from "../pan";
  import { rims, type Rim } from "../rims";
  import ColorPicks from "./ColorPicks.svelte";
  import Face from "./Face.svelte";
  import Icon from "./Icon.svelte";
  import PictureFrame from "./PictureFrame.svelte";
  import RecentPictures from "./RecentPictures.svelte";
  import Sheet from "./Sheet.svelte";

  let { cover, closed }: { /** Three colors of the favorite cover. */ cover?: string[]; closed: () => void } = $props();
  let sheet: Sheet;
  const MOST = 6;
  let natural = $state.raw({ src: "", width: 0, height: 0 });
  let ready = $derived(!!natural.width && natural.src === $profile.picture);
  let room = $state(0);
  let tall = $state(0);
  // What the circle shows: its middle as a share of the picture, and how much
  // larger it is drawn than needed to fill the circle.
  let x = $state(.5);
  let y = $state(.5);
  let zoom = $state(1);
  let circle = $derived(Math.max(80, Math.min(room, tall) - 8));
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
  let crop = $derived<Crop>({ x: Math.max(0, x - circle / 2 / width), y: Math.max(0, y - circle / 2 / height), w: Math.min(1, circle / width), h: Math.min(1, circle / height) });
  function loaded(event: Event) {
    const { naturalWidth, naturalHeight } = event.currentTarget as HTMLImageElement;
    natural = { src: $profile.picture, width: naturalWidth, height: naturalHeight };
    const now = $profile.crop;
    if (now) place(now.x + now.w / 2, now.y + now.h / 2, Math.min(naturalWidth, naturalHeight) / (now.w * naturalWidth));
    // Faces are rarely in the lower half.
    else set(.5, naturalHeight > naturalWidth * 1.1 ? .4 : .5, 1);
  }
  /** Places the picture and keeps it that way. */
  function set(nextX: number, nextY: number, nextZoom?: number) { place(nextX, nextY, nextZoom); cropPicture(crop); }
  const hands = {
    move: (dx: number, dy: number) => { if (ready) set(x - dx / width, y - dy / height); },
    zoom: (times: number, dx: number, dy: number) => {
      if (!ready) return;
      const [atX, atY] = [x + dx / width, y + dy / height];
      zoom = Math.min(MOST, Math.max(1, zoom * times));
      set(atX - dx / width, atY - dy / height);
    }
  };
  let inks = $derived(dyed(inksOf($profile.rimTint, $profile.rimColors, cover)));
  let trying = $state("");
</script>

<Sheet bind:this={sheet} title="Profile picture" note="Drag the picture into place. Scroll or use the slider to zoom." width={720} {closed}>
  <div class="top">
    {#if $profile.picture}
      <!-- svelte-ignore a11y_no_noninteractive_tabindex (The arrow keys move the picture.) -->
      <div class="stage" role="group" tabindex="0" aria-label="Picture. Move it with the arrow keys, zoom with plus and minus." bind:clientWidth={room} bind:clientHeight={tall} style:--circle="{circle}px" use:pan={hands}>
        {#key $profile.picture}<img src={$profile.picture} alt="" draggable="false" onload={loaded} style:width="{width}px" style:height="{height}px" style:transform="translate({-x * width}px, {-y * height}px)" class:shown={ready} />{/key}
        <div class="shade"></div>
        <div class="thirds"></div>
      </div>
      <div class="zoom"><Icon name="image" /><input class="slider" type="range" min="0" max="1" step=".001" aria-label="Zoom" disabled={!ready} value={Math.log(zoom) / Math.log(MOST)} style:--fill="{Math.log(zoom) / Math.log(MOST) * 100}%" oninput={e => set(x, y, MOST ** Number(e.currentTarget.value))} /><Icon name="search" />
        <button disabled={!ready || zoom === 1 && x === .5 && y === .5} onclick={() => set(.5, .5, 1)}>Center</button></div>
    {:else}
      <button class="stage empty" onclick={() => choosePicture(false)}><Icon name="image" /><b>Choose a picture</b><span>JPEG, PNG or WebP, any shape</span></button>
    {/if}
    <div class="preview" style={inks}>
      <div class="large"><PictureFrame rim={$profile.rim}><Face size={70} /></PictureFrame></div>
      <span>{rims[$profile.rim]}</span>
    </div>
  </div>

  <h3>Recent pictures</h3>
  <RecentPictures />

  <h3>Frame</h3>
  <div class="frames" role="group" aria-label="Frame" style={inks}>
    {#each Object.entries(rims) as [id, name] (id)}
      <button class:chosen={$profile.rim === id} aria-label={name} aria-pressed={$profile.rim === id} onpointerenter={() => trying = id} onpointerleave={() => trying = ""} onfocus={() => trying = id} onblur={() => trying = ""} onclick={() => change({ rim: id as Rim })}>
        <span class="mini" aria-hidden="true"><PictureFrame rim={id as Rim} moving={trying === id}><Face size={34} /></PictureFrame></span><small>{name}</small>
      </button>
    {/each}
  </div>

  <h3>Frame colors</h3>
  <ColorPicks tint={$profile.rimTint} colors={$profile.rimColors} {cover} label="Frame colors" pick={(rimTint, rimColors) => change({ rimTint, ...(rimColors && { rimColors }) })} />

  {#snippet footer()}
    {#if $profile.picture}<button class="other" onclick={() => removePicture(false)}><Icon name="trash" />Remove picture</button>{/if}
    <button class="primary" onclick={() => sheet.shut()}>Done</button>
  {/snippet}
</Sheet>

<style>
  .top { display: grid; grid-template-columns: minmax(0, 1fr) 190px; gap: 12px 24px; }
  .stage { position: relative; height: 280px; overflow: hidden; border-radius: 16px; background: #000; cursor: grab; touch-action: none; user-select: none; }
  .stage:global([data-held]) { cursor: grabbing; }
  .empty, .empty:hover:enabled { flex-direction: column; gap: 6px; background: var(--field); border: 1.5px dashed var(--faint); cursor: pointer; }
  .empty:hover:enabled { border-color: var(--text); }
  .empty :global(svg) { width: 34px; height: 34px; margin-bottom: 6px; }
  .empty b { font-size: 17px; color: var(--text); }
  .empty span { font-weight: 500; }
  img { position: absolute; top: 50%; left: 50%; max-width: none; transform-origin: 0 0; opacity: 0; }
  .shown { opacity: 1; }
  .shade, .thirds { position: absolute; top: 50%; left: 50%; width: var(--circle); aspect-ratio: 1; translate: -50% -50%; border-radius: 50%; pointer-events: none; }
  .shade { box-shadow: 0 0 0 600px #000000a6, inset 0 0 0 2px #ffffffd9; }
  .thirds { opacity: 0; transition: opacity .2s;
    background: linear-gradient(90deg, transparent calc(33.3% - .5px), #fff9 calc(33.3% - .5px) calc(33.3% + .5px), transparent calc(33.3% + .5px) calc(66.6% - .5px), #fff9 calc(66.6% - .5px) calc(66.6% + .5px), transparent calc(66.6% + .5px)), linear-gradient(transparent calc(33.3% - .5px), #fff9 calc(33.3% - .5px) calc(33.3% + .5px), transparent calc(33.3% + .5px) calc(66.6% - .5px), #fff9 calc(66.6% - .5px) calc(66.6% + .5px), transparent calc(66.6% + .5px)); }
  .stage:global([data-held]) .thirds { opacity: .7; }
  .zoom { grid-row: 2; display: flex; align-items: center; gap: 14px; min-height: 40px; color: var(--muted); }
  .zoom button { flex: none; }
  .zoom > :global(svg:first-child) { width: 16px; height: 16px; }
  .zoom > :global(svg) { flex: none; width: 20px; height: 20px; }
  .preview { grid-column: 2; grid-row: 1; display: grid; align-content: center; justify-items: center; gap: 34px; border-radius: 16px; background: var(--field); font-size: 14px; font-weight: 600; color: var(--muted); }
  .large { position: relative; width: 116px; aspect-ratio: 1; margin-top: 26px; color: var(--text); }
  h3 { margin: 24px 0 12px; font-size: 15px; font-stretch: 100%; letter-spacing: 0; }
  .frames { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 10px; }
  .frames button { display: grid; grid-template-rows: 1fr auto; justify-items: center; gap: 4px; min-width: 0; height: 142px; padding: 10px 6px 11px; border-radius: 14px; background: var(--field); }
  .frames button:hover:enabled { background: var(--raised); }
  .frames .chosen { box-shadow: inset 0 0 0 2px var(--text); color: var(--text); }
  .frames small { font-size: 13px; font-weight: 580; }
  .mini { position: relative; align-self: center; width: 66px; height: 66px; color: var(--text); }
  .other { margin-right: auto; }
  .other :global(svg) { width: 17px; height: 17px; }
  @media(max-width: 660px) {
    .top { grid-template-columns: minmax(0, 1fr); }
    .stage { height: 240px; }
    .preview { grid-column: 1; grid-row: 3; height: 200px; }
    .frames { gap: 8px; }
  }
</style>
