<script lang="ts" generics="T extends string">
  // One pill slides to whichever tab the pointer is on, then returns home.
  let { tabs, value = $bindable(), label }: { tabs: readonly (readonly [T, string])[]; value: T; label: string } = $props();
  let buttons = $state<HTMLButtonElement[]>([]);
  let hovered = $state<number>();
  let width = $state(0);
  let ready = $state(false);
  let selected = $derived(tabs.findIndex(([key]) => key === value));
  let under = $derived(hovered ?? selected);
  let pill = $derived.by(() => {
    void width;
    const button = buttons[under];
    return button ? { left: button.offsetLeft, width: button.offsetWidth } : { left: 0, width: 0 };
  });
  $effect(() => {
    // Archivo changes the button widths once it has loaded.
    void document.fonts.ready.then(() => { width++; ready = true; });
  });
</script>

<div class="tabs" role="group" aria-label={label} bind:clientWidth={width} onpointerleave={() => hovered = undefined}>
  <span class="pill" class:ready style:transform="translateX({pill.left}px)" style:width="{pill.width}px"></span>
  {#each tabs as [key, name], i (key)}
    <button bind:this={buttons[i]} class:under={under === i} aria-pressed={key === value}
      onpointerenter={() => hovered = i} onclick={() => { value = key; hovered = undefined; }}>{name}</button>
  {/each}
</div>

<style>
  .tabs { position: relative; display: flex; width: fit-content; max-width: 100%; overflow-x: auto; scrollbar-width: none; padding: 4px; box-sizing: border-box; border-radius: 99px; background: var(--field); border: 1px solid var(--line); }
  .pill { position: absolute; left: 0; top: 4px; bottom: 4px; border-radius: 99px; background: var(--text); }
  .pill.ready { transition: transform .3s var(--slide), width .3s var(--slide); }
  button { position: relative; flex: none; padding: 8px 15px; border-radius: 99px; font-weight: 620; white-space: nowrap; transition: color .2s; }
  button:hover:enabled { background: none; color: var(--muted); }
  button.under, button.under:hover:enabled { color: var(--bg); }
  button[aria-pressed=true]:not(.under) { color: var(--text); }
  @media(max-width: 640px) { button { padding-inline: 10px; font-size: 13px; } }
  button:focus-visible { outline-offset: -3px; }
</style>
