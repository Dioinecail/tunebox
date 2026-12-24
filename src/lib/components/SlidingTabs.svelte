<script lang="ts" generics="T extends string">
  import { untrack } from "svelte";
  // The solid pill marks the chosen tab and only moves on a click. A faint one
  // follows the pointer, so looking around never seems like choosing.
  let { tabs, value = $bindable(), label }: { tabs: readonly (readonly [T, string])[]; value: T; label: string } = $props();
  let buttons = $state<HTMLButtonElement[]>([]);
  let hovered = $state<number>();
  let pressed = $state(false);
  let width = $state(0);
  let ready = $state(false);
  let selected = $derived(tabs.findIndex(([key]) => key === value));
  function place(index: number) {
    void width;
    const button = buttons[index];
    return button ? { left: button.offsetLeft, width: button.offsetWidth } : { left: 0, width: 0 };
  }
  let pill = $derived(place(selected));
  // It sets off from the chosen tab and goes back there to fade out.
  let ghost = $derived(place(hovered ?? selected));
  let looking = $derived(hovered !== undefined && hovered !== selected);
  $effect(() => {
    // Archivo changes the button widths once it has loaded.
    void document.fonts.ready.then(() => { width++; ready = true; });
  });
  // So does another name on a tab.
  let names = $derived(tabs.map(([, name]) => name).join());
  $effect(() => { void names; untrack(() => width++); });
</script>

<div class="tabs" role="group" aria-label={label} bind:clientWidth={width} onpointerleave={() => { hovered = undefined; pressed = false; }}>
  <span class="ghost" class:ready class:looking class:pressed style:transform="translateX({ghost.left}px)" style:width="{ghost.width}px"></span>
  <span class="pill" class:ready style:transform="translateX({pill.left}px)" style:width="{pill.width}px"></span>
  {#each tabs as [key, name], i (key)}
    <button bind:this={buttons[i]} aria-pressed={key === value} onpointerenter={() => { hovered = i; pressed = false; }}
      onpointerdown={e => pressed = e.button === 0} onpointerup={() => pressed = false} onclick={() => value = key}>{name}</button>
  {/each}
</div>

<style>
  .tabs { position: relative; display: flex; width: fit-content; max-width: 100%; overflow-x: auto; scrollbar-width: none; padding: 4px; box-sizing: border-box; border-radius: 99px; background: var(--field); border: 1px solid var(--line); }
  .pill, .ghost { position: absolute; left: 0; top: 4px; bottom: 4px; border-radius: 99px; }
  .pill { background: var(--text); }
  .ghost { opacity: 0; }
  .ghost::before { content: ""; position: absolute; inset: 0; border-radius: inherit; background: color-mix(in srgb, var(--text) 12%, transparent); box-shadow: inset 0 0 0 1.5px color-mix(in srgb, var(--text) 26%, transparent); transition: transform .16s var(--out), background-color .12s; }
  .ghost.ready { transition: transform .22s var(--slide), width .22s var(--slide), opacity .16s; }
  .ghost.looking { opacity: 1; }
  .ghost.pressed::before { transform: scale(.93, .86); background: color-mix(in srgb, var(--text) 34%, transparent); }
  .pill.ready { transition: transform .3s var(--slide), width .3s var(--slide); }
  button { position: relative; flex: none; padding: 8px 15px; border-radius: 99px; font-weight: 620; white-space: nowrap; transition: color .2s; }
  button:hover:enabled { background: none; color: var(--text); }
  button[aria-pressed=true], button[aria-pressed=true]:hover:enabled { color: var(--bg); cursor: default; }
  @media(max-width: 640px) { button { padding-inline: 10px; font-size: 13px; } }
  @media(max-width: 520px) { button { padding-inline: 7px; } }
  button:focus-visible { outline-offset: -3px; }
</style>
