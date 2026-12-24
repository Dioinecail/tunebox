<script lang="ts">
  import { fade } from "svelte/transition";
  import { visual } from "../visuals";
  import { looks, type Moving as Kind } from "../looks";
  import Ink from "./Ink.svelte";
  import Moving from "./Moving.svelte";
  import Scene from "./Scene.svelte";
  let { mode, playing }: { mode: "strip" | "stage"; playing: boolean } = $props();
</script>

{#key $visual}
  <div in:fade={{ duration: 400 }}>
    {#if $visual === "ink"}<Ink {mode} {playing} />{:else if $visual in looks}<Moving name={$visual as Kind} {mode} {playing} />{:else}<Scene name={$visual as Exclude<typeof $visual, "ink" | Kind>} {mode} {playing} />{/if}
  </div>
{/key}

<style>div { position: absolute; inset: 0; pointer-events: none; }</style>
