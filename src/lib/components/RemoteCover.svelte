<script lang="ts">
  import { preview, source } from "../previews";
  import Icon from "./Icon.svelte";

  let { url, missing }: { url: string; missing?: () => void } = $props();
  let src = $state("");
  $effect(() => {
    src = "";
    if (!url) return;
    let live = true;
    preview(url).then(picture => { if (live) src = source(picture); }, () => { if (live) missing?.(); });
    return () => { live = false; };
  });
</script>

<span aria-hidden="true"><Icon name="Album" />{#if src}<img {src} alt="" />{/if}</span>

<style>
  span { position: relative; display: grid; place-items: center; flex: none; width: 100%; aspect-ratio: 1; border-radius: 12px; overflow: hidden; color: var(--muted); background: var(--raised); }
  span :global(svg) { width: 34%; height: 34%; opacity: .6; }
  img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; animation: appear .3s; }
  @keyframes appear { from { opacity: 0; } }
</style>
