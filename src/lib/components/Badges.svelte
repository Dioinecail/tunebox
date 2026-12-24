<script lang="ts">
  import { onMount, tick } from "svelte";
  import type { Badge } from "../bindings";
  import { abouts, badges, far, levels, peek, pin, pinned, progress, sections, stones } from "../badges";
  import { change, dayName, PINS } from "../profile";
  import Badge_ from "./Badge.svelte";
  import Icon from "./Icon.svelte";
  import Sheet from "./Sheet.svelte";

  let { at, closed }: { /** The badge to point out. */ at?: string; closed: () => void } = $props();
  let list = $derived(($badges?.list ?? []).filter(badge => Object.hasOwn(abouts, badge.id)));
  let earned = $derived(levels(list));
  let total = $derived(list.reduce((sum, badge) => sum + badge.goals.length, 0));
  const find = (id: string) => list.find(badge => badge.id === id);
  function toggle(id: string) {
    const pins = pin(id);
    if (pins) change({ pins });
  }
  let grid: HTMLDivElement;
  onMount(async () => { await tick(); if (at) grid.querySelector(`[data-badge="${CSS.escape(at)}"]`)?.scrollIntoView({ block: "center" }); });
</script>

<Sheet title="Achievements" note="{earned} of {total} earned. Choose up to {PINS} to show beside your name." width={960} {closed}>
  <div class="all" bind:this={grid}>
    {#each sections as { name, ids } (name)}
      <section>
        <h3>{name}</h3>
        <ul>
          {#each ids as id (id)}
            {@const badge = find(id)}
            {#if badge}
              {@const level = badge.earned.length}
              {@const goal = badge.goals[level]}
              {@const shown = $pinned.some(other => other.id === id)}
              <li class:locked={!level} class:pointed={at === id} data-badge={id}>
                <span class="stone" use:peek={badge}><Badge_ {badge} size={80} /></span>
                <div>
                  <h4>{abouts[id].name}</h4>
                  {#if level}<p>{badge.goals.length > 1 ? `${stones[level - 1].name}, ${dayName(badge.earned[level - 1], { month: "long", day: "numeric", year: "numeric" })}` : `Earned on ${dayName(badge.earned[0], { month: "long", day: "numeric", year: "numeric" })}`}</p>{/if}
                  <p class="ask">{goal ? `${level ? "Next: " : ""}${level ? abouts[id].ask(goal).replace(/^./, first => first.toLowerCase()) : abouts[id].ask(goal)}` : abouts[id].ask(badge.goals[level - 1])}</p>
                  {#if goal && badge.goals[0] > 1 || goal && level}<div class="way"><i style:--share={progress(badge)}></i><small>{far(badge)}</small></div>{/if}
                </div>
                {#if level}<button class="pin" class:shown title={shown ? "Hide from beside your name" : "Show beside your name"} aria-label="Show {abouts[id].name} beside your name" aria-pressed={shown} disabled={!shown && $pinned.length >= PINS} onclick={() => toggle(id)}><Icon name="pin" /></button>
                {:else}<span class="lock" role="img" title="Earn it to show it beside your name" aria-label="Locked"><Icon name="lock" /></span>{/if}
              </li>
            {/if}
          {/each}
        </ul>
      </section>
    {/each}
  </div>
</Sheet>

<style>
  .all { display: grid; gap: 26px; container-type: inline-size; }
  h3 { font-size: 17px; margin-bottom: 12px; }
  ul { display: grid; grid-template-columns: repeat(auto-fill, minmax(268px, 1fr)); gap: 12px; margin: 0; padding: 0; list-style: none; }
  li { position: relative; display: flex; align-items: center; gap: 16px; padding: 14px 16px 14px 14px; border-radius: 18px; background: var(--raised); }
  .stone { flex: none; transition: transform .2s cubic-bezier(.2, .9, .3, 1); }
  .stone:hover { transform: scale(1.07); }
  .locked { background: color-mix(in oklab, var(--raised) 46%, var(--surface)); }
  .pointed { box-shadow: 0 0 0 2px var(--accent); }
  li > div { flex: 1; min-width: 0; }
  h4 { margin: 0; padding-right: 22px; font-size: 15px; font-weight: 700; line-height: 1.25; }
  p { margin: 3px 0 0; font-size: 13px; line-height: 1.4; color: color-mix(in srgb, var(--text) 86%, transparent); }
  .ask { color: var(--muted); }
  .way { display: grid; gap: 4px; margin-top: 8px; }
  .way i { height: 6px; border-radius: 3px; background: linear-gradient(90deg, var(--primary) calc(var(--share) * 100%), color-mix(in oklab, var(--text) 13%, transparent) 0); }
  .way small { font-size: 12px; font-weight: 560; color: var(--muted); font-variant-numeric: tabular-nums; }
  .lock { position: absolute; top: 15px; right: 15px; color: var(--faint); }
  .lock :global(svg) { display: block; width: 16px; height: 16px; }
  .locked h4 { color: var(--muted); }
  .pin { position: absolute; top: 8px; right: 8px; padding: 7px; border-radius: 50%; opacity: 0; }
  .pin :global(svg) { width: 16px; height: 16px; }
  li:hover .pin, .pin:focus-visible, .shown { opacity: 1; }
  li:hover .pin:disabled { opacity: .35; }
  .pin.shown { color: var(--on-accent); background: var(--accent); }
  .pin.shown:hover:enabled { color: var(--on-accent); background: color-mix(in oklab, var(--accent) 80%, var(--text)); }
</style>
