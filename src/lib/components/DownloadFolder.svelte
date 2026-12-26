<script lang="ts">
  import { onMount } from "svelte";
  import { commands } from "../bindings";
  import Icon from "./Icon.svelte";

  let { video = false }: { video?: boolean } = $props();
  let folder = $state("");
  let error = $state("");
  onMount(() => { void commands.getDownloadFolder(video).then(path => folder = path); });

  async function pick() {
    error = "";
    try { folder = await commands.pickDownloadFolder(video) ?? folder; }
    catch { error = "Soulgem can’t use this folder. Choose another one."; }
  }
</script>

<div><Icon name="folder" /><span title={folder}>{folder}</span><button onclick={pick}>Change…</button></div>
{#if error}<p role="alert">{error}</p>{/if}

<style>
  div { display: flex; align-items: center; gap: 10px; margin-bottom: 6px; padding: 4px 4px 4px 14px; border: 1px solid var(--line); border-radius: 12px; background: var(--field); font-size: 14px; }
  span { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  button { color: var(--link); }
  p { margin: 0 0 8px; font-size: 14px; color: var(--warn); }
</style>
