<script lang="ts">
  import { cubicOut, quintOut } from "svelte/easing";
  import type { TransitionConfig } from "svelte/transition";
  import { coverUrl } from "../covers";
  import { still } from "../motion";
  import { player } from "../stores/player";
  import Cover from "./Cover.svelte";

  // The cover of the current song. It only moves when the picture changes, in
  // the direction the listener went.
  let { flat = false }: { /** Slides inside its frame instead of swinging. */ flat?: boolean } = $props();
  let track = $derived($player?.track);
  let shown = $state.raw<{ id: number; art: string }>();
  let way = 1;
  let place = 0;
  $effect(() => {
    const id = track?.id;
    const at = $player?.queue_index ?? 0;
    if (!id) { shown = undefined; return; }
    let live = true;
    void coverUrl(id).then(art => {
      if (!live) return;
      if (at !== place) way = at > place ? 1 : -1;
      place = at;
      if (!shown || shown.art !== art) shown = { id, art };
    });
    return () => { live = false; };
  });
  function move(_: Element, side: number): TransitionConfig {
    const from = way * side;
    const quick = side < 0 && !flat;
    return {
      duration: $still ? 0 : quick ? 320 : 560, easing: quick ? cubicOut : quintOut,
      css: (_, u) => flat
        ? `transform: translateX(${from * u * 100}%)`
        : `transform: perspective(900px) translateX(${from * u * 46}%) rotateY(${from * u * -58}deg) scale(${1 - u * .16}); opacity: ${1 - u}`
    };
  }
</script>

<div class:flat>
  {#key shown?.art}
    <span in:move={1} out:move={-1}><Cover id={shown?.id} tile large full /></span>
  {/key}
</div>

<style>
  div { position: relative; width: 100%; aspect-ratio: 1; border-radius: inherit; }
  .flat { overflow: hidden; }
  span { position: absolute; inset: 0; border-radius: inherit; }
</style>
