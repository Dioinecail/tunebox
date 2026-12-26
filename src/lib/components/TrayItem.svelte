<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";

  let { name, hint = name, tag = "", note, stage, part = 0, retry, cancel, finished }: {
    name: string; hint?: string;
    /** Tells two downloads of the same thing apart. */
    tag?: string;
    note: string; stage: "waiting" | "active" | "done" | "failed"; part?: number;
    retry: () => void; cancel: () => void;
    /** What can be done with it once it’s there. */
    finished?: Snippet;
  } = $props();
</script>

<div class={stage}>
  <span class="name" title={hint}><span>{name}</span>{#if tag}<b>{tag}</b>{/if}</span>
  <small title={note}>{note}</small>
  <span class="do">
    {#if stage === "failed"}
      <button title="Try again" aria-label="Try {name} again" onclick={retry}><Icon name="refresh" /></button>
      <button title="Take off the list" aria-label="Take {name} off the list" onclick={cancel}><Icon name="close" /></button>
    {:else if stage === "done"}
      {@render finished?.()}<span class="tick"><Icon name="check" /></span>
    {:else}<button title="Cancel" aria-label="Cancel {name}" onclick={cancel}><Icon name="close" /></button>{/if}
  </span>
  {#if stage === "active"}<i style:transform="scaleX({part})"></i>{/if}
</div>

<style>
  div { position: relative; display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, auto) auto; align-items: center; gap: 14px; min-height: 36px; border-top: 1px solid var(--line); font-size: 14px; }
  .name { display: flex; align-items: baseline; gap: 9px; min-width: 0; }
  .name span, small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  small { font-size: 13px; color: var(--muted); font-variant-numeric: tabular-nums; }
  b { flex: none; font-size: 12px; font-weight: 620; color: var(--muted); }
  .do { display: flex; align-items: center; }
  .do :global(button) { padding: 8px 10px; }
  .tick { display: grid; place-items: center; width: 38px; color: var(--live); }
  .done .name { color: var(--muted); }
  .failed small { color: var(--warn); }
  @container (max-width: 480px) {
    div { grid-template-columns: minmax(0, 1fr) auto; column-gap: 8px; row-gap: 0; padding: 5px 0; }
    small { grid-area: 2 / 1; }
    .do { grid-area: 1 / 2 / 3 / 3; }
  }
  i { position: absolute; inset: auto 0 -1px; height: 2px; background: var(--live); transform-origin: 0 0; transition: transform .3s linear; }
</style>
