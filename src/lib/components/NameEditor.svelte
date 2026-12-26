<script lang="ts">
  import { pinned } from "../badges";
  import { effects, setting, shapes, type Effect, type Shape } from "../letters";
  import { still } from "../motion";
  import { change, dyed, inksOf, profile } from "../profile";
  import { get } from "svelte/store";
  import Badge from "./Badge.svelte";
  import BannerScene from "./BannerScene.svelte";
  import ColorPicks from "./ColorPicks.svelte";
  import Face from "./Face.svelte";
  import Icon from "./Icon.svelte";
  import NameArt from "./NameArt.svelte";
  import PictureFrame from "./PictureFrame.svelte";
  import Sheet from "./Sheet.svelte";

  let { title, covers, favorite, cover, closed }: {
    title: string; covers: number[]; /** The picture of the most played album. */ favorite: string;
    /** Three colors of it. */ cover?: string[]; closed: () => void;
  } = $props();
  let sheet: Sheet;
  const style = ({ effect, shape, weight, pace, tint, colors }: typeof $profile) => ({ effect, shape, weight, pace, tint, colors });
  const before = style(get(profile));
  let changed = $derived(JSON.stringify(style($profile)) !== JSON.stringify(before));

  let inks = $derived(inksOf($profile.tint, $profile.colors, cover));
  let [least, most] = $derived(shapes[$profile.shape].weights);
  let weight = $derived(Math.max(least, Math.min(most, $profile.weight)));
  let trying = $state("");

  // The preview can show the other kind of theme, since a name may only suit one.
  const bright = getComputedStyle(document.documentElement).colorScheme.includes("light");
  let day = $state(bright);
  let worn = $derived(day === bright ? undefined : day ? "Paper" : "Default");
</script>

<Sheet bind:this={sheet} title="Name style" note="Your changes show on your page as you make them." width={960} {closed}>
  <div class="sides">
    <div class="choices">
      <h3>Font</h3>
      <div class="tiles" role="group" aria-label="Font">
        {#each Object.entries(shapes) as [id, { name }] (id)}
          <button class="font" class:chosen={$profile.shape === id} title={name} aria-label={name} aria-pressed={$profile.shape === id} onclick={() => change({ shape: id as Shape })}><span style={setting(id as Shape, 720)}>Gg</span></button>
        {/each}
      </div>

      <h3>Effect</h3>
      <div class="tiles" role="group" aria-label="Effect">
        {#each Object.entries(effects) as [id, { name }] (id)}
          <button class="effect" class:chosen={$profile.effect === id} aria-label={name} aria-pressed={$profile.effect === id} onpointerenter={() => trying = id} onpointerleave={() => trying = ""} onfocus={() => trying = id} onblur={() => trying = ""} onclick={() => change({ effect: id as Effect })}>
            <span aria-hidden="true"><NameArt text={name} effect={id as Effect} shape="normal" weight={860} cover={covers[0]} {inks} recolor pace={$profile.pace || 1} moving={trying === id || $profile.effect === id} /></span>
          </button>
        {/each}
      </div>

      <h3>Color</h3>
      <ColorPicks tint={$profile.tint} colors={$profile.colors} {cover} label="Name colors" pick={(tint, colors) => change({ tint, ...(colors && { colors }) })} />

      <div class="slides">
        <label>Weight<input class="slider" type="range" min={least} max={most === least ? least + 1 : most} step="20" disabled={most === least} value={weight} style:--fill="{most === least ? 0 : (weight - least) / (most - least) * 100}%" oninput={e => change({ weight: Number(e.currentTarget.value) })} /></label>
        <label>Movement<input class="slider" type="range" min="0" max="2.5" step=".1" disabled={$still || $profile.effect === "plain"} value={$profile.pace} style:--fill="{$profile.pace / 2.5 * 100}%" oninput={e => change({ pace: Number(e.currentTarget.value) })} /></label>
      </div>
    </div>

    <div class="look" aria-label="Preview" role="group">
      {#key worn}
        <div class="wears" data-theme={worn}>
          <div class="card">
            <div class="banner"><BannerScene scene={$profile.banner} {covers} {favorite} image={$profile.image} spot={$profile.spot} small /></div>
            <span class="face" style={dyed(inksOf($profile.rimTint, $profile.rimColors, cover))}><PictureFrame rim={$profile.rim}><Face size={42} /></PictureFrame></span>
            <span class="name"><NameArt text={title} effect={$profile.effect} shape={$profile.shape} weight={$profile.weight} cover={covers[0]} {inks} recolor pace={$profile.pace} /></span>
            {#if $profile.about}<p>{$profile.about}</p>{/if}
            {#if $pinned.length}<span class="badges" aria-hidden="true">{#each $pinned as badge (badge.id)}<Badge {badge} size={28} />{/each}</span>{/if}
          </div>
          <div class="line">
            <span class="tiny"><PictureFrame rim="plain"><Face size={20} /></PictureFrame></span>
            <span class="name"><NameArt text={title} effect={$profile.effect} shape={$profile.shape} weight={$profile.weight} cover={covers[0]} {inks} recolor pace={$profile.pace} /></span>
          </div>
        </div>
      {/key}
      <div class="light" role="group" aria-label="Theme of the preview">
        <button aria-pressed={!day} title="On a dark theme" aria-label="On a dark theme" onclick={() => day = false}><Icon name="moon" /></button>
        <button aria-pressed={day} title="On a light theme" aria-label="On a light theme" onclick={() => day = true}><Icon name="sun" /></button>
      </div>
    </div>
  </div>
  {#snippet footer()}
    <button class="other" disabled={!changed} onclick={() => change(before)}><Icon name="return" />Undo changes</button>
    <button class="primary" onclick={() => sheet.shut()}>Done</button>
  {/snippet}
</Sheet>

<style>
  .sides { display: grid; grid-template-columns: minmax(0, 1fr) 316px; gap: 32px; }
  h3 { margin: 24px 0 12px; font-size: 15px; font-stretch: 100%; letter-spacing: 0; }
  h3:first-child { margin-top: 2px; }
  .tiles { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 9px; }
  .tiles button { min-width: 0; height: 58px; padding: 0 6px; border-radius: 13px; background: var(--field); color: var(--text); overflow: hidden; }
  .tiles button:hover:enabled { background: var(--raised); }
  .tiles .chosen { box-shadow: inset 0 0 0 2px var(--text); }
  .font { font-size: 25px; line-height: 1; }
  .effect { font-size: 20px; line-height: 1.1; white-space: nowrap; }
  .slides { display: grid; grid-template-columns: 1fr 1fr; gap: 8px 28px; margin-top: 24px; }
  .slides label { display: grid; gap: 8px; font-size: 15px; font-weight: 760; }

  .look { position: sticky; top: 2px; align-self: start; display: grid; gap: 14px; }
  .wears { display: grid; gap: 12px; padding: 14px; border-radius: 20px; border: 1px solid var(--line); background: var(--bg); color: var(--text); }
  .card { position: relative; isolation: isolate; min-height: 268px; box-sizing: border-box; padding: 128px 16px 18px; border-radius: 14px; overflow: hidden; background: var(--surface); }
  .banner { position: absolute; inset: 0 0 auto; z-index: -1; height: 118px; }
  .face { position: absolute; left: 24px; top: 70px; width: 82px; height: 82px; }
  .card .name { display: block; margin-top: 44px; font-size: 30px; font-weight: 860; line-height: 1; }
  .card p { margin: 6px 0 0; font-size: 14px; line-height: 1.4; color: var(--text); overflow-wrap: anywhere; }
  .badges { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 12px; }
  .line { display: flex; align-items: center; gap: 14px; min-width: 0; min-height: 46px; padding: 6px 14px; border-radius: 14px; background: var(--surface); }
  .tiny { position: relative; flex: none; width: 32px; height: 32px; }
  .line .name { min-width: 0; font-size: 18px; font-weight: 860; line-height: 1.05; }
  .light { justify-self: end; display: flex; gap: 2px; padding: 3px; border-radius: 99px; background: var(--field); }
  .light button { padding: 8px 12px; border-radius: 99px; }
  .light button :global(svg) { width: 18px; height: 18px; }
  .light [aria-pressed=true], .light [aria-pressed=true]:hover:enabled { background: var(--text); color: var(--bg); }
  .other { margin-right: auto; }
  .other :global(svg) { width: 17px; height: 17px; }
  @media(max-width: 820px) {
    .sides { grid-template-columns: minmax(0, 1fr); gap: 18px; }
    .look { order: -1; z-index: 2; gap: 8px; padding-bottom: 8px; background: var(--surface); }
    .card { min-height: 0; padding: 14px 16px 14px 116px; }
    .banner { height: 100%; opacity: .5; }
    .card .name { margin: 0; }
    .face { top: 12px; width: 70px; height: 70px; }
    .card { min-height: 96px; }
    .line, .badges, .card p { display: none; }
    .light { position: absolute; right: 22px; bottom: 26px; }
  }
</style>
