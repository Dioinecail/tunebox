<script lang="ts">
  import { wish } from "../soulseek";
  import { saved } from "../theme";
  import SlidingTabs from "./SlidingTabs.svelte";
  import Soulseek from "./Soulseek.svelte";
  import YouTube from "./YouTube.svelte";

  const sources = [["soulseek", "Soulseek"], ["youtube", "YouTube"]] as const;
  const source = saved("find-in", sources.map(([key]) => key));
  $effect(() => { if ($wish) $source = "soulseek"; });
</script>

<div class="heading"><h1>Find music</h1><SlidingTabs tabs={sources} bind:value={$source} label="Where to look" /></div>
{#if $source === "soulseek"}<Soulseek />{:else}<YouTube />{/if}

<style>
  .heading { display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 10px 18px; }
  h1 { padding-bottom: 3px; }
</style>
