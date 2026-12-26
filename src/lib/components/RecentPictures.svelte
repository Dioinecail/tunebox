<script lang="ts">
  import { onMount } from "svelte";
  import { flip } from "svelte/animate";
  import { scale } from "svelte/transition";
  import { commands } from "../bindings";
  import { warn } from "../desk";
  import { still } from "../motion";
  import { choosePicture, profile, recentPictures, removePicture, reusePicture, type Recent } from "../profile";
  import Icon from "./Icon.svelte";

  // Pictures the listener used before, after a button for a new one. They keep
  // their places while the listener tries them.
  let { banner = false }: { /** Wide ones for behind the name instead of round ones. */ banner?: boolean } = $props();
  let recent = $state.raw<Recent[]>([]);
  let current = $derived(banner ? $profile.banner === "picture" ? $profile.image : "" : $profile.picture);
  const load = async () => { try { recent = await recentPictures(banner); } catch { /* The button for a new one still works. */ } };
  onMount(load);
  // One that was chosen elsewhere in the window belongs here, too.
  $effect(() => { if (current && recent.length && !recent.some(({ url }) => url === current)) void load(); });
  async function add() { if (await choosePicture(banner)) await load(); }
  async function forget({ id, url }: Recent) {
    try {
      await commands.forgetRecentPicture(id);
      recent = recent.filter(picture => picture.id !== id);
      // The page may still hold on to a banner that isn't shown.
      if (banner && $profile.image === url) await removePicture(true);
    }
    catch { warn("Couldn’t remove the picture."); }
  }
</script>

<div class="recent" class:banner role="group" aria-label={banner ? "Recent banner pictures" : "Recent profile pictures"}>
  <button class="add" title="Choose a new picture" aria-label="Choose a new picture" onclick={add}><Icon name="add" /></button>
  {#each recent as picture, i (picture.id)}
    <span class="one" animate:flip={{ duration: $still ? 0 : 260 }} out:scale={{ duration: $still ? 0 : 160 }}>
      <button class="use" class:chosen={current === picture.url} aria-label="Picture {i + 1}" aria-pressed={current === picture.url} onclick={() => { if (current !== picture.url) void reusePicture(banner, picture.id); }}><img src={picture.url} alt="" draggable="false" /></button>
      {#if current !== picture.url}<button class="forget" title="Forget this picture" aria-label="Forget picture {i + 1}" onclick={() => forget(picture)}><Icon name="close" /></button>{/if}
    </span>
  {/each}
</div>

<style>
  .recent { display: grid; grid-template-columns: repeat(8, minmax(0, 1fr)); gap: 10px; }
  .banner { grid-template-columns: repeat(4, minmax(0, 1fr)); }
  .one { position: relative; display: block; }
  .add, .use { position: relative; display: grid; place-items: center; width: 100%; aspect-ratio: 1; padding: 0; border-radius: 50%; background: var(--field); }
  .banner :is(.add, .use) { aspect-ratio: 2.4; border-radius: 12px; }
  .add { border: 1.5px dashed var(--faint); color: var(--text); }
  img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; border-radius: inherit; }
  .use:hover:enabled { transform: scale(1.05); }
  .chosen { box-shadow: 0 0 0 2px var(--surface), 0 0 0 4px var(--text); }
  .forget { position: absolute; top: -4px; right: -4px; padding: 4px; border-radius: 50%; color: var(--text); background: var(--raised); box-shadow: 0 2px 8px var(--shadow); opacity: 0; }
  .forget :global(svg) { width: 12px; height: 12px; }
  .one:hover .forget, .forget:focus-visible { opacity: 1; }
</style>
