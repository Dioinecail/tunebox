<script lang="ts">
  import { groups, visual } from "../visuals";
  let { chosen }: { chosen?: () => void } = $props();
</script>

<div class="groups">
  {#each groups as { label, items } (label)}
    <fieldset>
      <legend>{label}</legend>
      <div class="grid">
        {#each items as { id, name, colors } (id)}
          <button type="button" aria-pressed={$visual === id} onclick={() => { visual.set(id); chosen?.(); }}>
            <i aria-hidden="true" style:background={colors ? `linear-gradient(100deg, ${colors.join(", ")})` : "linear-gradient(100deg, var(--primary), var(--secondary), var(--accent))"}></i>{name}
          </button>
        {/each}
      </div>
    </fieldset>
  {/each}
</div>

<style>
  .groups { display: flex; flex-direction: column; gap: 18px; }
  fieldset { border: 0; margin: 0; padding: 0; min-width: 0; }
  legend { padding: 0 0 8px; color: var(--muted); font-size: 13px; font-weight: 620; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(148px, 1fr)); gap: 6px; }
  button { justify-content: flex-start; gap: 10px; min-height: 44px; padding: 6px 12px 6px 6px; border-radius: 12px; border: 1px solid var(--line); background: var(--field); font-weight: 620; text-align: left; white-space: nowrap; }
  button[aria-pressed=true] { border-color: var(--accent); box-shadow: inset 0 0 0 1px var(--accent); }
  i { flex: none; width: 32px; height: 32px; border-radius: 8px; }
</style>
