<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import Icon from "./Icon.svelte";

  let { title, note, width = 540, locked = false, closed, children, footer }: {
    title: string; note?: string; width?: number;
    /** Keeps the dialog open while files are being written. */
    locked?: boolean;
    closed: () => void; children: Snippet; footer?: Snippet;
  } = $props();
  let node: HTMLDialogElement;
  onMount(() => node.showModal());
  let body: HTMLDivElement;
  export const shut = () => node.close();
  /** Show the beginning again after the content was replaced. */
  export const rewind = () => body.scrollTo(0, 0);
</script>

<!-- Stay mounted until the closing animation is over. -->
<dialog bind:this={node} aria-label={title} style:width="min({width}px, 92vw)" oncancel={e => { if (locked) e.preventDefault(); }}
  onclose={e => { if (e.target === node) setTimeout(closed, 200); }}>
  <header>
    <div><h2>{title}</h2>{#if note}<p>{note}</p>{/if}</div>
    <button aria-label="Close" title="Close (Esc)" disabled={locked} onclick={shut}><Icon name="close" /></button>
  </header>
  <div class="body" bind:this={body}>{@render children()}</div>
  {#if footer}<footer>{@render footer()}</footer>{/if}
</dialog>

<style>
  dialog { padding: 0; overflow: hidden; max-height: 88vh; }
  dialog[open] { display: flex; flex-direction: column; }
  header { display: flex; align-items: start; justify-content: space-between; gap: 16px; padding: 24px 18px 14px 28px; }
  header div { min-width: 0; }
  header button { padding: 10px; border-radius: 50%; margin-top: -6px; }
  header p { margin: 6px 0 0; font-size: 14px; }
  .body { flex: 1 1 auto; min-height: 0; overflow: auto; padding: 4px 28px 24px; }
  footer { display: flex; flex-wrap: wrap; align-items: center; justify-content: end; gap: 8px; padding: 14px 28px; border-top: 1px solid var(--line); font-size: 14px; color: var(--muted); }
</style>
