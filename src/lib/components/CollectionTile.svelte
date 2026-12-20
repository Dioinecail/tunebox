<script lang="ts">
  import Cover from "./Cover.svelte";
  import type { Category } from "../bindings";
  let { name, subtitle, count, cover, kind, open, disabled = false }: {
    name: string; subtitle?: string; count: number; cover?: number | null;
    kind: Category | "playlists"; open: () => void; disabled?: boolean;
  } = $props();
</script>

<button {disabled} onclick={open} title={subtitle ? `${name} · ${subtitle}` : name}>
  <Cover id={cover ?? undefined} tile fallback={kind} />
  <strong>{name}</strong>
  {#if subtitle}<span>{subtitle}</span>{/if}
  <small>{count} {count === 1 ? "song" : "songs"}</small>
</button>

<style>
  button { display: flex; flex-direction: column; align-items: start; justify-content: start; min-width: 0; gap: 3px; padding: 8px; text-align: left; border-radius: 12px; }
  strong, span, small { max-width: 100%; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  strong { color: #eef4ee; margin-top: 5px; font-weight: 600; }
  span, small { color: #a6b0ac; font-size: 13px; }
</style>
