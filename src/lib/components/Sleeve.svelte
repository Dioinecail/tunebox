<script lang="ts">
  import Cover from "./Cover.svelte";
  import Disc from "./Disc.svelte";
  // An album sleeve with its record sliding out of the side.
  let { id, out = false, playing = false }: { id?: number; out?: boolean; playing?: boolean } = $props();
</script>

<div class="sleeve" class:out>
  <div class="record"><Disc {id} {playing} /></div>
  <div class="art"><Cover {id} tile large fallback="Album" /></div>
</div>

<style>
  .sleeve { position: relative; width: 100%; aspect-ratio: 1; border-radius: 12px; }
  .art { position: absolute; inset: 0; border-radius: inherit; box-shadow: 0 14px 34px -10px #000c; }
  .record { position: absolute; inset: 3%; transition: transform .7s var(--spring); }
  .out .record { transform: translateX(30%); }
</style>
