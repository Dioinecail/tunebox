<script lang="ts">
  import type { ComponentProps, Snippet } from "svelte";
  import type { Crop } from "../profile";
  import Icon from "./Icon.svelte";
  import Portrait from "./Portrait.svelte";
  let { icon, label, picture, crop, active = false, onclick, children }: {
    icon: ComponentProps<typeof Icon>["name"]; label: string; /** Shown instead of the icon. */ picture?: string; crop?: Crop; active?: boolean; onclick: () => void; children?: Snippet;
  } = $props();
</script>

<button class:active title={label} aria-current={active ? "page" : undefined} {onclick}>
  <span class="face">{#if picture}<span class="who"><Portrait src={picture} {crop} /></span>{:else}<Icon name={icon} />{/if}<span class="text">{label}</span>{@render children?.()}</span>
</button>

<style>
  button { position: relative; display: block; width: 100%; padding: 0; border-radius: 14px; background: none; isolation: isolate; }
  button:hover:enabled { background: none; }
  .face {
    display: flex; align-items: center; gap: 13px; padding: 12px 14px; border-radius: inherit;
    transition: background-color .3s, color .2s;
  }
  .text { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  @media(max-height: 800px) { .face { padding-block: 10px; } }
  @media(max-width: 760px) { .face { gap: 9px; padding-inline: 11px; } }
  .face :global(svg), .who { transition: transform .4s var(--spring); }
  .who { position: relative; width: 22px; height: 22px; margin: -2px; flex: none; }
  button:hover .face { color: var(--text); background: color-mix(in oklab, var(--raised) 60%, transparent); }
  button:hover .face :global(svg), button:hover .who { transform: scale(1.14) rotate(-4deg); }
  .active .face, button.active:hover .face { color: var(--text); background: linear-gradient(var(--raised), var(--bg)); font-weight: 680; }

  /* The rim is brightest along the bottom edge and dissolves towards the top. */
  button::before, button::after { content: ""; position: absolute; pointer-events: none; opacity: 0; background: var(--glow); background-size: 220% 100%; transition: opacity .35s, inset .45s var(--out); }
  button::before {
    inset: 0; padding: 1.5px; border-radius: inherit;
    mask: linear-gradient(to top, #000, #0003 70%, transparent) intersect, linear-gradient(#000 0 0) content-box exclude, linear-gradient(#000 0 0);
  }
  /* Its light spills onto the sidebar below, broken up into a fine dot screen. */
  button::after {
    z-index: -1; inset: 70% 16% 4px; filter: blur(9px);
  }
  .active::before { opacity: 1; }
  .active::after { opacity: .85; inset: 62% 7% -11px; }
  button:hover::before { opacity: .75; }
  button:hover::after { opacity: .5; inset: 66% 12% -7px; }
  button.active:hover::before { opacity: 1; }
  button.active:hover::after { opacity: 1; inset: 60% 4% -14px; }
  button:is(:hover, .active)::before, button:is(:hover, .active)::after { animation: drift 5s ease-in-out infinite alternate; }
  .face::after {
    content: ""; position: absolute; z-index: -1; inset: 100% 6% -13px; opacity: 0; transition: opacity .35s;
    background: radial-gradient(circle, var(--bg) .9px, transparent 1.3px) 0 0 / 4px 4px;
    mask: linear-gradient(#000, transparent);
  }
  .active .face::after { opacity: .9; }
  @keyframes drift { to { background-position: 100% 0; } }
</style>
