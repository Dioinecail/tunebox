<script lang="ts">
  import { become, frame, pin } from "../frame";
  import Icon from "./Icon.svelte";

  // The way from one small player to the other and back to the whole app.
  let mini = $derived($frame.shape === "Mini");
  let label = $derived($frame.pinned ? "Let other windows cover it" : "Keep it in front");
</script>

<div>
  <button class:enabled={$frame.pinned} aria-pressed={$frame.pinned} title={label} aria-label="Keep in front" onclick={() => pin(!$frame.pinned)}><Icon name="pin" /></button>
  <button title={mini ? "Compact player" : "Miniplayer (M)"} aria-label={mini ? "Compact player" : "Miniplayer"} onclick={() => become(mini ? "Compact" : "Mini")}><Icon name={mini ? "compact" : "mini"} /></button>
  <button title="Back to the library (Esc)" aria-label="Back to the library" onclick={() => become("Full")}><Icon name="expand" /></button>
</div>

<style>
  div { display: flex; flex: none; }
  button { padding: 8px; border-radius: 50%; color: color-mix(in oklab, var(--text) 84%, var(--bg)); }
  button:hover:enabled { color: var(--text); background: color-mix(in srgb, var(--text) 14%, transparent); }
  button.enabled { color: var(--live); }
</style>
