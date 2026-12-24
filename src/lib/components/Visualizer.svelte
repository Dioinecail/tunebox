<script lang="ts">
  import { fade } from "svelte/transition";
  import { visual } from "../visuals";
  import Ink from "./Ink.svelte";
  import Scene from "./Scene.svelte";
  let { mode, playing }: { mode: "strip" | "stage"; playing: boolean } = $props();
</script>

{#key $visual}
  <div in:fade={{ duration: 400 }}>
    {#if $visual === "ink"}<Ink {mode} {playing} />{:else}<Scene name={$visual} {mode} {playing} />{/if}
  </div>
{/key}

<style>div { position: absolute; inset: 0; pointer-events: none; }</style>
