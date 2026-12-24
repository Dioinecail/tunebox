<script lang="ts">
  import type { Crop } from "../profile";

  // A round picture. It fills the circle around it and never changes that
  // circle's size, whatever shape the photo has.
  let { src, crop }: { src: string; crop?: Crop } = $props();
  const percent = (share: number) => `${Math.max(0, share * 100)}%`;
  let view = $derived(crop ? `inset(${percent(crop.y)} ${percent(1 - crop.x - crop.w)} ${percent(1 - crop.y - crop.h)} ${percent(crop.x)})` : "none");
</script>

<img {src} alt="" draggable="false" style:object-view-box={view} />

<style>img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; border-radius: 50%; }</style>
