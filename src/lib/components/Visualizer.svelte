<script lang="ts">
  import { fade } from "svelte/transition";
  import { visual } from "../visuals";
  import { looks, type Moving as Kind } from "../looks";
  import type { Flat } from "../painters";
  import Bokeh from "./Bokeh.svelte";
  import Ink from "./Ink.svelte";
  import Moving from "./Moving.svelte";
  import Scene from "./Scene.svelte";
  let { mode, playing }: { mode: "strip" | "stage"; playing: boolean } = $props();
</script>

{#key $visual}
  <div in:fade={{ duration: 400 }}>
    {#if $visual === "ink"}<Ink {mode} {playing} />{:else if $visual === "bokeh"}<Bokeh {mode} {playing} />{:else if $visual === "frost" || $visual in looks}<Moving name={$visual as Kind} {mode} {playing} />{:else}<Scene name={$visual as Flat} {mode} {playing} />{/if}
  </div>
{/key}

<style>div { position: absolute; inset: 0; pointer-events: none; }</style>
