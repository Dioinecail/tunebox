<script lang="ts">
  import type { Day } from "../bindings";
  import { editions, lookOf, recent, rolls, unlocked, waits, watched, type Edition } from "../recap";
  import Icon from "./Icon.svelte";
  import RecapPoster from "./RecapPoster.svelte";

  // One recap at a time, and the others in a list by year.
  let { days, today }: { days: Day[]; today: number } = $props();
  let years = $derived(editions(days, today));
  let latest = $derived(unlocked(years)[0]);
  let picked = $state<string>();
  let shown = $derived(years.flatMap(({ list }) => list).find(edition => edition.id === picked) ?? latest ?? years[0].list[0]);
  let year = $derived(years.find(({ list }) => list.includes(shown))!);
  // The latest one of that year, or the one that opens next.
  function turn(to: number) {
    const { list } = years.find(({ year }) => year === to)!;
    picked = (list.filter(edition => edition.state !== "locked").at(-1) ?? list[0]).id;
  }
  const colors = (edition: Edition) => (void $rolls, lookOf(edition).moods[0]);
  const status = (edition: Edition) => edition.state === "locked" ? waits(edition, today).short : recent(edition, today) && !$watched.includes(edition.id) ? "New" : edition.state === "now" ? "So far" : "";
</script>

<div class="recaps">
  <div class="both">
    <div class="poster"><RecapPoster edition={shown} {today} /></div>
    <div class="side">
      <div class="top">
        {#if years.length > 1}<select aria-label="Recaps of the year" value={year.year} onchange={e => turn(Number(e.currentTarget.value))}>{#each years as { year } (year)}<option value={year}>{year}</option>{/each}</select>
        {:else}<strong>{year.year}</strong>{/if}
        <small>{year.list.filter(edition => edition.state !== "locked").length} of {year.list.length} unlocked</small>
      </div>
      <ul>
        {#each year.list as edition (edition.id)}
          {@const locked = edition.state === "locked"}
          {@const [ground, one, two] = colors(edition)}
          <li><button class:locked class:chosen={edition === shown} aria-current={edition === shown ? "true" : undefined} onclick={() => picked = edition.id}>
            {#if locked}<i class="chip"><Icon name="lock" /></i>{:else}<i class="chip" style:background="linear-gradient(135deg, {ground} 34%, {one} 34% 67%, {two} 67%)"></i>{/if}
            <strong>{edition.title}</strong><span>{edition.when}</span>
            <em class:fresh={status(edition) === "New"}>{#if locked}<span class="sr">Locked until </span>{/if}{status(edition)}</em>
          </button></li>
        {/each}
      </ul>
    </div>
  </div>
</div>

<style>
  .recaps { flex: 1; min-height: 0; container-type: size; }
  .both { height: 100%; display: grid; grid-template-columns: minmax(0, 1.32fr) minmax(0, 1fr); gap: 20px; }
  .poster { min-width: 0; min-height: 0; }
  .side { min-width: 0; min-height: 0; display: flex; flex-direction: column; margin-top: -30px; }
  .top { flex: none; display: flex; align-items: center; justify-content: space-between; gap: 10px; height: 36px; margin-bottom: 6px; padding-right: 12px; }
  .top select { padding: 6px 30px 6px 13px; font-size: 14px; font-weight: 680; font-variant-numeric: tabular-nums; }
  .top strong { padding-left: 10px; font-size: 14px; font-variant-numeric: tabular-nums; }
  small { font-size: 13px; color: var(--muted); }
  ul { flex: 1; min-height: 0; display: grid; grid-auto-rows: minmax(33px, 40px); align-content: start; margin: 0; padding: 0; overflow: hidden auto; list-style: none; }
  li { display: grid; }
  button { min-width: 0; display: flex; align-items: center; gap: 11px; padding: 0 12px 0 8px; border-radius: 11px; text-align: left; font-size: 14px; color: var(--text); background: none; }
  button:hover:enabled { background: color-mix(in srgb, var(--text) 7%, transparent); }
  button:active:enabled { transform: none; }
  .chosen, .chosen:hover:enabled { background: color-mix(in srgb, var(--text) 14%, transparent); }
  .chip { flex: none; display: grid; place-items: center; width: 22px; height: 22px; border-radius: 7px; }
  .chip :global(svg) { width: 14px; height: 14px; }
  button strong { flex: none; font-weight: 680; white-space: nowrap; }
  button > span { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13px; color: var(--muted); }
  em { flex: none; font-size: 13px; font-style: normal; font-weight: 560; color: color-mix(in srgb, var(--text) 78%, transparent); font-variant-numeric: tabular-nums; }
  .fresh { padding: 2px 9px; border-radius: 99px; font-size: 12px; font-weight: 700; color: var(--on-accent); background: var(--accent); }
  .locked strong, .locked .chip, .locked em { color: var(--muted); }
  .locked .chip { background: color-mix(in srgb, var(--text) 8%, transparent); }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  @container (width < 620px) { .both { grid-template-columns: minmax(0, 1fr) minmax(0, 1.2fr); gap: 12px; } button > span { display: none; } em { margin-left: auto; } }
  @container (width < 400px) { .both { grid-template-columns: none; grid-template-rows: 122px minmax(0, 1fr); } .side { margin-top: 0; } }
</style>
