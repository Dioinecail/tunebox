<script lang="ts">
  import { profile, type Crop } from "../profile";
  import Gem from "./Gem.svelte";
  import Portrait from "./Portrait.svelte";
  // The listener's picture, or their initials until they choose one, for inside
  // a frame.
  let { size, crop = $profile.crop }: { /** Of the gem that stands in for both. */ size: number; crop?: Crop } = $props();
  let initials = $derived($profile.name.split(/\s+/).filter(Boolean).slice(0, 2).map(word => [...word][0]).join("").toUpperCase());
</script>

{#if $profile.picture}<Portrait src={$profile.picture} {crop} />{:else if initials}<b>{initials}</b>{:else}<Gem {size} />{/if}

<style>b { font-size: 37cqw; font-weight: 860; font-stretch: 116%; letter-spacing: -.05em; line-height: 1; }</style>
