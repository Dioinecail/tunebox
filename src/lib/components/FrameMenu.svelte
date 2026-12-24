<script lang="ts">
  import { tick } from "svelte";
  import type { Shape } from "../bindings";
  import { become } from "../frame";
  import Icon from "./Icon.svelte";

  // Chooses one of the small players. Each shows what it will look like.
  const choices: { shape: Shape; name: string; about: string }[] = [
    { shape: "Compact", name: "Compact player", about: "Cover, player and tracklist" },
    { shape: "Mini", name: "Miniplayer", about: "Stays in front of other windows" }
  ];
  let button: HTMLButtonElement;
  let panel: HTMLDivElement;
  let open = $state(false);
  let at = $state([0, 0]);
  async function place(event: ToggleEvent) {
    open = event.newState === "open";
    if (!open) return;
    await tick();
    const from = button.getBoundingClientRect();
    const box = panel.getBoundingClientRect();
    const below = from.bottom + 8 + box.height < innerHeight;
    at = [Math.max(8, Math.min(innerWidth - box.width - 8, from.right - box.width)), below ? from.bottom + 8 : from.top - 8 - box.height];
    panel.querySelector("button")?.focus();
  }
  function step(event: KeyboardEvent) {
    if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
    event.preventDefault();
    const all = [...panel.querySelectorAll("button")];
    all[(all.indexOf(document.activeElement as HTMLButtonElement) + (event.key === "ArrowDown" ? 1 : all.length - 1)) % all.length].focus();
  }
</script>

<button bind:this={button} class:enabled={open} title="Smaller player (M)" aria-label="Smaller player" aria-haspopup="menu" aria-expanded={open} onclick={() => panel.togglePopover()}><Icon name="mini" /></button>
<div popover="auto" bind:this={panel} role="menu" tabindex="-1" aria-label="Smaller player" ontoggle={place} onkeydown={step} style:left="{at[0]}px" style:top="{at[1]}px">
  {#each choices as { shape, name, about } (shape)}
    <button role="menuitem" onclick={() => { panel.hidePopover(); void become(shape); }}>
      <i class={shape} aria-hidden="true"><b></b><s></s><s></s><s></s></i>
      <span>{name}<small>{about}</small></span>
    </button>
  {/each}
</div>

<style>
  div { position: fixed; inset: auto; box-sizing: border-box; width: 292px; margin: 0; padding: 6px; border: 1px solid var(--line); border-radius: 18px; background: var(--surface); color: var(--text); box-shadow: 0 24px 70px var(--shadow); }
  div:popover-open { animation: open .2s var(--out); }
  @keyframes open { from { opacity: 0; transform: translateY(-6px) scale(.98); } }
  div button { display: flex; justify-content: start; gap: 14px; width: 100%; padding: 10px 12px; border-radius: 13px; color: var(--text); text-align: left; font-weight: 680; }
  span { min-width: 0; }
  small { display: block; margin-top: 2px; color: var(--muted); font-size: 13px; font-weight: 500; }
  i { flex: none; position: relative; display: grid; gap: 3px; width: 46px; box-sizing: border-box; padding: 4px; border: 1.5px solid color-mix(in oklab, var(--text) 40%, transparent); border-radius: 7px; transition: border-color .18s; }
  div button:is(:hover, :focus-visible) i { border-color: var(--accent); }
  b { border-radius: 3px; background: var(--glow, var(--accent)); }
  s { height: 3px; border-radius: 2px; background: color-mix(in oklab, var(--text) 46%, transparent); }
  s:last-child { width: 60%; }
  .Compact { margin-inline: 7px; width: 32px; }
  .Compact b { aspect-ratio: 1; }
  .Mini { grid-template-columns: 14px 1fr; column-gap: 5px; height: 24px; align-content: center; }
  .Mini b { grid-row: 1 / 4; }
  .Mini s { height: 2px; }
</style>
