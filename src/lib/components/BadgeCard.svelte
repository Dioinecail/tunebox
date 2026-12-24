<script lang="ts">
  import { tick } from "svelte";
  import { abouts, far, last, peeked, progress, stones } from "../badges";
  import type { Badge } from "../bindings";
  import { still } from "../motion";
  import { dayName } from "../profile";
  import Badge_ from "./Badge.svelte";

  // One card for all badges. It lies above everything, also above dialogs.
  let card: HTMLDivElement;
  let badge = $state.raw<Badge>();
  let left = $state(0);
  let top = $state(0);
  let below = $state(false);
  let tip = $state(0);
  let level = $derived(badge?.earned.length ?? 0);
  let about = $derived(badge && abouts[badge.id]);
  let next = $derived(badge?.goals[level]);
  const date = (day: number) => dayName(day, { month: "long", day: "numeric", year: "numeric" });

  $effect(() => {
    const now = $peeked;
    if (!now) { card.hidePopover(); return; }
    badge = now.badge;
    void tick().then(() => {
      if ($peeked !== now || !now.from.isConnected) return;
      // Shown again, it moves in front of a dialog that opened later.
      card.hidePopover();
      card.showPopover();
      const spot = now.from.getBoundingClientRect(), middle = spot.x + spot.width / 2;
      left = Math.max(10, Math.min(middle - card.offsetWidth / 2, innerWidth - card.offsetWidth - 10));
      tip = Math.max(20, Math.min(middle - left, card.offsetWidth - 20));
      below = spot.top - card.offsetHeight - 14 < 8;
      top = below ? Math.min(spot.bottom + 12, innerHeight - card.offsetHeight - 8) : spot.top - card.offsetHeight - 12;
    });
    // What the card belongs to moves away under it.
    const gone = () => peeked.set(undefined);
    addEventListener("scroll", gone, { capture: true, once: true });
    addEventListener("resize", gone, { once: true });
    return () => { removeEventListener("scroll", gone, { capture: true }); removeEventListener("resize", gone); };
  });
</script>

<div class="card" class:below class:still={$still} popover="manual" bind:this={card} style:left="{left}px" style:top="{top}px" style:--tip="{tip}px" aria-hidden="true">
  {#if badge && about}
    <div class="top">
      <Badge_ {badge} size={74} />
      <div>
        <strong>{about.name}</strong>
        {#if badge.goals.length > 1}<span class="level">{level ? `${stones[level - 1].name}, level ${level} of ${badge.goals.length}` : `Not earned yet, ${badge.goals.length} levels`}</span>
        {:else}<span class="level">{level ? "Earned" : "Not earned yet"}</span>{/if}
      </div>
    </div>
    <p>{about.why}</p>
    <dl>
      {#if level}<div><dt>How you got it</dt><dd>{about.did(badge.goals[level - 1])}</dd></div><div><dt>When</dt><dd>{date(last(badge))}</dd></div>{/if}
      {#if next}<div><dt>{level ? "Next level" : "How to get it"}</dt><dd>{about.ask(next)}</dd></div>{/if}
    </dl>
    {#if next && (next > 1 || level)}<div class="way"><i style:--share={progress(badge)}></i><small>{far(badge)}</small></div>{/if}
  {/if}
</div>

<style>
  .card { position: fixed; inset: auto; width: min(304px, calc(100vw - 20px)); margin: 0; padding: 16px 18px 17px; overflow: visible; border: 1px solid color-mix(in srgb, var(--text) 14%, transparent); border-radius: 20px; color: var(--text); background: var(--raised); box-shadow: 0 18px 50px #0009; pointer-events: none; opacity: 0; transform: translateY(7px) scale(.97); transform-origin: var(--tip) 100%; transition: opacity .14s, transform .2s cubic-bezier(.2, .9, .3, 1), display .14s allow-discrete, overlay .14s allow-discrete; }
  .below { transform: translateY(-7px) scale(.97); transform-origin: var(--tip) 0; }
  .card:popover-open { opacity: 1; transform: none; }
  @starting-style { .card:popover-open { opacity: 0; transform: translateY(7px) scale(.97); } .below:popover-open { transform: translateY(-7px) scale(.97); } }
  .still { transition: none; }
  .card::after { content: ""; position: absolute; left: calc(var(--tip) - 7px); bottom: -7.5px; width: 14px; height: 14px; border: solid color-mix(in srgb, var(--text) 14%, transparent); border-width: 0 1px 1px 0; border-bottom-right-radius: 4px; background: var(--raised); transform: rotate(45deg); }
  .below::after { bottom: auto; top: -7.5px; border-width: 1px 0 0 1px; border-radius: 4px 0 0; }
  .top { display: flex; align-items: center; gap: 14px; }
  .top > div { display: grid; gap: 3px; min-width: 0; }
  strong { font-size: 17px; font-weight: 750; line-height: 1.2; }
  .level { font-size: 13px; font-weight: 560; color: var(--muted); }
  p { margin: 12px 0 0; font-size: 13.5px; line-height: 1.45; }
  dl { display: grid; gap: 9px; margin: 12px 0 0; padding-top: 12px; border-top: 1px solid color-mix(in srgb, var(--text) 11%, transparent); }
  dt { font-size: 12px; font-weight: 560; color: var(--muted); }
  dd { margin: 1px 0 0; font-size: 13.5px; font-weight: 600; line-height: 1.4; }
  .way { display: grid; gap: 5px; margin-top: 9px; }
  .way i { height: 6px; border-radius: 3px; background: linear-gradient(90deg, var(--primary) calc(var(--share) * 100%), color-mix(in oklab, var(--text) 13%, transparent) 0); }
  small { font-size: 12px; font-weight: 560; color: var(--muted); font-variant-numeric: tabular-nums; }
</style>
