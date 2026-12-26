<script lang="ts">
  import { pan } from "../pan";
  import { banners, change, dyed, inksOf, MIDDLE, placeBanner, profile, type Banner } from "../profile";
  import { afterOf, isScene, scenery, type Scene } from "../scenery";
  import BannerScene from "./BannerScene.svelte";
  import Face from "./Face.svelte";
  import Icon from "./Icon.svelte";
  import NameArt from "./NameArt.svelte";
  import PictureFrame from "./PictureFrame.svelte";
  import RecentPictures from "./RecentPictures.svelte";
  import Sheet from "./Sheet.svelte";

  let { title, covers, favorite, cover, closed }: {
    title: string; covers: number[]; /** The picture of the most played album. */ favorite: string;
    /** Three colors of it. */ cover?: string[]; closed: () => void;
  } = $props();
  let sheet: Sheet;
  const MOST = 4;
  const about: Record<Exclude<Banner, "picture" | Scene>, string> = {
    covers: "The albums you play most, slowly passing by.", favorite: "The album you play most, softly blurred.", records: "The albums you play most, on vinyl.",
    colors: "Follows the colors of your theme.", waves: "Follows the colors of your theme.", stars: "Follows the colors of your theme.", sunset: "Follows the colors of your theme.", dots: "Follows the colors of your theme."
  };
  let mine = $derived($profile.banner === "picture" && !!$profile.image);
  let room = $state(0);
  let tall = $state(0);
  let natural = $state.raw({ src: "", width: 0, height: 0 });
  let ready = $derived(mine && natural.src === $profile.image);
  $effect(() => {
    const src = $profile.image;
    if (!src) return;
    const image = new Image();
    image.onload = () => natural = { src, width: image.naturalWidth, height: image.naturalHeight };
    image.src = src;
    return () => { image.onload = null; };
  });
  // The size of the picture where it just covers the stage.
  let least = $derived(natural.width ? Math.max(room / natural.width, tall / natural.height) : 1);
  let width = $derived(natural.width * least);
  let height = $derived(natural.height * least);
  const share = (value: number) => Math.min(1, Math.max(0, value));
  const hands = {
    move: (dx: number, dy: number) => {
      if (!ready) return;
      const { x, y, zoom } = $profile.spot;
      const [overX, overY] = [width * zoom - room, height * zoom - tall];
      placeBanner({ x: overX > 1 ? share(x - dx / overX) : x, y: overY > 1 ? share(y - dy / overY) : y, zoom });
    },
    zoom: (times: number, dx: number, dy: number) => {
      if (!ready) return;
      const { x, y, zoom } = $profile.spot;
      const next = Math.min(MOST, Math.max(1, zoom * times));
      /** What was under the pointer stays there. */
      const along = (at: number, size: number, length: number, off: number) => {
        const pointer = length / 2 + off;
        const under = (pointer + at * (size * zoom - length)) / (size * zoom);
        return size * next - length > 1 ? share((under * size * next - pointer) / (size * next - length)) : at;
      };
      placeBanner({ x: along(x, width, room, dx), y: along(y, height, tall, dy), zoom: next });
    }
  };
  let trying = $state("");
</script>

{#snippet choices(title: string, all: readonly (readonly [Banner, string])[])}
  <h3>{title}</h3>
  <div class="scenes" role="group" aria-label={title}>
    {#each all as [id, name] (id)}
      <button class:chosen={!mine && $profile.banner === id} aria-pressed={!mine && $profile.banner === id} onpointerenter={() => trying = id} onpointerleave={() => trying = ""} onfocus={() => trying = id} onblur={() => trying = ""} onclick={() => change({ banner: id })}>
        <span class="mini" aria-hidden="true"><BannerScene scene={id} {covers} {favorite} small moving={trying === id} /></span><small>{name}</small>
      </button>
    {/each}
  </div>
{/snippet}

<Sheet bind:this={sheet} title="Banner" note={mine ? "Drag the picture into place. Scroll or use the slider to zoom." : "What is behind your name."} width={720} {closed}>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex (The arrow keys move the picture.) -->
  <div class="stage" class:mine role="group" tabindex={mine ? 0 : -1} aria-label={mine ? "Banner picture. Move it with the arrow keys, zoom with plus and minus." : "Preview"} bind:clientWidth={room} bind:clientHeight={tall} use:pan={hands}>
    <BannerScene scene={$profile.banner} {covers} {favorite} image={$profile.image} spot={$profile.spot} shaded />
    <div class="page">
      <span class="face" style={dyed(inksOf($profile.rimTint, $profile.rimColors, cover))}><PictureFrame rim={$profile.rim}><Face size={38} /></PictureFrame></span>
      <span class="name"><NameArt text={title} effect={$profile.effect} shape={$profile.shape} weight={$profile.weight} cover={covers[0]} inks={inksOf($profile.tint, $profile.colors, cover)} recolor pace={$profile.pace} /></span>
    </div>
  </div>
  <div class="zoom">
    {#if mine}
      <Icon name="image" /><input class="slider" type="range" min="0" max="1" step=".001" aria-label="Zoom" disabled={!ready} value={Math.log($profile.spot.zoom) / Math.log(MOST)} style:--fill="{Math.log($profile.spot.zoom) / Math.log(MOST) * 100}%" oninput={e => hands.zoom(MOST ** Number(e.currentTarget.value) / $profile.spot.zoom, 0, 0)} /><Icon name="search" />
      <button disabled={!ready || $profile.spot.zoom === 1 && $profile.spot.x === MIDDLE.x && $profile.spot.y === MIDDLE.y} onclick={() => placeBanner(MIDDLE)}>Center</button>
    {:else if isScene($profile.banner)}{afterOf($profile.banner) ? `Drifts slowly. Based on a picture by ${afterOf($profile.banner)}.` : "Drifts slowly. Based on a wallpaper whose artist we couldn’t find."}
    {:else}{about[$profile.banner as keyof typeof about] ?? about.covers}{/if}
  </div>

  <h3>Recent pictures</h3>
  <RecentPictures banner />

  {@render choices("Backgrounds", banners)}
  {@render choices("Abstract", scenery)}
  {#snippet footer()}<button class="primary" onclick={() => sheet.shut()}>Done</button>{/snippet}
</Sheet>

<style>
  .stage { position: relative; isolation: isolate; aspect-ratio: 2.7; overflow: hidden; border-radius: 16px; user-select: none; }
  .mine { cursor: grab; touch-action: none; }
  .mine:global([data-held]) { cursor: grabbing; }
  .page { position: absolute; inset: 0; display: flex; align-items: end; gap: 18px; padding: 20px 24px; pointer-events: none; transition: opacity .2s; }
  .mine:global([data-held]) :is(.page, :global(.shade)) { opacity: .35; }
  .face { position: relative; flex: none; width: 84px; height: 84px; margin: 0 6px 6px; color: var(--text); }
  .name { min-width: 0; padding-bottom: 20px; font-size: 32px; font-weight: 860; letter-spacing: -.045em; line-height: 1; color: var(--text); }
  .zoom { display: flex; align-items: center; gap: 14px; min-height: 40px; margin-top: 12px; font-size: 14px; color: var(--muted); }
  .zoom button { flex: none; }
  .zoom > :global(svg:first-child) { width: 16px; height: 16px; }
  .zoom > :global(svg) { flex: none; width: 20px; height: 20px; }
  h3 { margin: 18px 0 12px; font-size: 15px; font-stretch: 100%; letter-spacing: 0; }
  h3 ~ h3 { margin-top: 24px; }
  .scenes { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 10px; }
  .scenes button { display: grid; grid-template-columns: minmax(0, 1fr); gap: 8px; min-width: 0; padding: 6px 6px 10px; border-radius: 14px; background: var(--field); }
  .scenes button:hover:enabled { background: var(--raised); }
  .scenes .chosen { box-shadow: inset 0 0 0 2px var(--text); color: var(--text); }
  .scenes small { font-size: 13px; font-weight: 580; }
  .mini { position: relative; isolation: isolate; display: block; width: 100%; aspect-ratio: 2; border-radius: 9px; overflow: hidden; }
  @media(max-width: 660px) { .scenes { gap: 8px; } .name { font-size: 24px; } .face { width: 60px; height: 60px; } }
</style>
