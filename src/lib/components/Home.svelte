<script lang="ts">
  import { onMount } from "svelte";
  import { fly } from "svelte/transition";
  import { commands, type GroupRow_Serialize as GroupRow, type Home_Serialize as Home, type Suggestion_Serialize as Suggestion } from "../bindings";
  import { coverUrl, tint } from "../covers";
  import { openMenu } from "../menu";
  import { halo, still } from "../motion";
  import { album, playGroup, playSongs, shuffleGroup, songs } from "../play";
  import { current, type Edition } from "../recap";
  import { player, send } from "../stores/player";
  import Artists from "./Artists.svelte";
  import CollectionTile from "./CollectionTile.svelte";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";
  import MixCard from "./MixCard.svelte";
  import MixRotator from "./MixRotator.svelte";
  import RecapPoster from "./RecapPoster.svelte";
  import Shelf from "./Shelf.svelte";
  import Sleeve from "./Sleeve.svelte";
  import SlidingTabs from "./SlidingTabs.svelte";

  let { revision, open }: { revision: number; open: (album: string) => void } = $props();
  const now = new Date();
  // Suggestions change at the listener's own midnight.
  const day = Math.floor((now.getTime() / 60000 - now.getTimezoneOffset()) / 1440);
  const hour = now.getHours();
  const heading = `${now.toLocaleDateString("en", { weekday: "long" })} ${hour < 5 ? "night" : hour < 12 ? "morning" : hour < 17 ? "afternoon" : hour < 22 ? "evening" : "night"}`;

  let home = $state.raw<Home>();
  let failed = $state(false);
  let retry = $state(0);
  let spin = $state(0);
  let section = $state<"all" | "dial" | "mixes" | "idle" | "fresh">("all");
  $effect(() => {
    void revision;
    void retry;
    let live = true;
    commands.getHome(day, spin).then(next => { if (live) { home = next; failed = false; } }, () => { if (live) failed = true; });
    return () => { live = false; };
  });
  // A recap that is in season, until it is put away.
  let recap = $state.raw<Edition>();
  onMount(() => { commands.getStats("Week").then(({ days, today }) => {
    const found = current(days, today);
    if (found && localStorage.getItem("recap-hidden") !== found.id) recap = found;
  }, () => { /* The page works without it. */ }); });
  function hideRecap() { if (recap) localStorage.setItem("recap-hidden", recap.id); recap = undefined; }
  let tabs = $derived([
    ["all", "Everything"], ["dial", "Speed dial"],
    ...(home?.mixes.length ? [["mixes", "Mixes"] as const] : []),
    ...(home?.forgotten.length ? [["idle", "Been a while"] as const] : []),
    ["fresh", "Just added"]
  ] as const);

  let color = $state("");
  $effect(() => {
    const id = home?.spotlight?.cover_id;
    let live = true;
    void coverUrl(id).then(tint).then(value => { if (live) color = value; });
    return () => { live = false; };
  });

  let active = $derived($player?.track?.id);
  let playing = $derived($player?.status === "Playing");
  function dial(index: number) {
    const picks = home?.speed_dial;
    if (!picks?.[index]) return;
    if (picks[index].id === active) void send(playing ? commands.pause() : commands.resume());
    else void playSongs(picks.map(t => t.id), index);
  }
  function idle({ idle_days: days }: Suggestion) {
    if (days === null) return "Never played";
    if (days < 60) return `${Math.round(days / 7)} weeks ago`;
    if (days < 365) return `${Math.round(days / 30)} months ago`;
    return days < 700 ? "Over a year ago" : `${Math.floor(days / 365)} years ago`;
  }
  const about = (event: MouseEvent, row: GroupRow) => openMenu(event, { kind: "group", group: row.group, cover: row.cover_id, count: row.songs });
  const mixed = (event: MouseEvent, mix: Home["mixes"][number]) => openMenu(event, { kind: "songs", ids: mix.tracks, title: mix.name });
  onMount(() => {
    function key(event: KeyboardEvent) {
      if (event.ctrlKey || event.altKey || event.metaKey || event.repeat || !/^[1-9]$/.test(event.key) || document.querySelector("dialog[open], :popover-open") ||
        (event.target instanceof HTMLElement && event.target.closest("input,textarea,select"))) return;
      dial(Number(event.key) - 1);
    }
    addEventListener("keydown", key);
    return () => removeEventListener("keydown", key);
  });
</script>

{#snippet tile(row: GroupRow, detail?: string)}
  <CollectionTile name={row.group.name || "Unknown Album"} artists={row.group.artists} count={row.songs} cover={row.cover_id} kind="Album" {detail}
    open={() => open(row.group.name)} play={() => playGroup(album(row.group.name))} menu={e => about(e, row)} />
{/snippet}
{#snippet key(index: number)}
  {@const track = home!.speed_dial[index]}
  <button class="key halo" class:current={track.id === active} aria-label="Play {track.title} by {track.artist}" title="{track.title} · {track.artist}" onclick={() => dial(index)}
    oncontextmenu={e => openMenu(e, { kind: "songs", ids: [track.id], title: track.title, subtitle: track.artist, play: () => playSongs(home!.speed_dial.map(t => t.id), index) })}>
    <Cover id={track.id} fill />
    <kbd>{index + 1}</kbd>
    <span class="name">{track.title}</span>
    <span class="state"><Icon name={track.id === active && playing ? "pause" : "play"} /></span>
  </button>
{/snippet}

<div class="home">
  <header>
    <div>
      <h1>{heading}</h1>
      {#if home}<p>{songs(home.songs)} to choose from.{#if home.week}{" "}You’ve played {home.week.toLocaleString()} this week.{/if}</p>{/if}
    </div>
    <button class="again" title="Show different suggestions" onclick={() => spin++}>
      <span style:transform="rotate({spin}turn)"><Icon name="refresh" /></span>Spin again
    </button>
  </header>
  {#if failed}
    <p role="alert">Couldn’t load suggestions. <button onclick={() => retry++}>Retry</button></p>
  {:else if home}
    <SlidingTabs {tabs} bind:value={section} label="Home sections" />
    {#key section}
      <div class="content" in:fly={{ y: 18, duration: $still ? 0 : 360 }}>
        {#if section === "all"}
          {#if recap}
            <div class="recap" use:halo><RecapPoster edition={recap} wide /><button class="hide" title="Hide this recap here. It stays on your profile" aria-label="Hide this recap" onclick={hideRecap}><Icon name="close" /></button></div>
          {/if}
          <div class="bento" use:halo>
            {#if home.spotlight}
              {@const row = home.spotlight}
              {#key row.group.name}
                <div class="spotlight" style:--art={color || "color-mix(in oklab, var(--primary) 50%, var(--bg))"} in:fly={{ y: 14, duration: $still ? 0 : 420 }}>
                  <div class="sleeve"><Sleeve id={row.cover_id} out /></div>
                  <div class="words">
                    <small>Pick of the day</small>
                    <strong>{row.group.name}</strong>
                    <span class="by"><Artists names={row.group.artists} /></span>
                  </div>
                  <button class="cover" aria-label="Open {row.group.name}" onclick={() => open(row.group.name)} oncontextmenu={e => about(e, row)}></button>
                  <button class="go" aria-label="Play {row.group.name}" title="Play {row.group.name}" onclick={() => playGroup(album(row.group.name))}><Icon name="play" /></button>
                </div>
              {/key}
            {/if}
            <div class="dial">
              <div class="title"><h2>Speed dial</h2><small>{home.personal ? "Press 1–9" : "Learns as you listen"}</small></div>
              <div class="keys">{#each home.speed_dial as track, i (track.id)}{@render key(i)}{/each}</div>
            </div>
            {#if home.mixes.length}
              <div class="mixes"><MixRotator mixes={home.mixes} play={mix => playSongs(mix.tracks)} /></div>
            {/if}
            <button class="shuffle" class:wide={!home.mixes.length} onclick={() => shuffleGroup(null)}>
              <Icon name="shuffle" /><strong>Shuffle everything</strong>
            </button>
          </div>
          {#if home.mixes.length}
            <Shelf title="Mixes" note="New ones every day" wide>
              {#each home.mixes as mix (mix.key)}<MixCard {mix} play={() => playSongs(mix.tracks)} menu={e => mixed(e, mix)} />{/each}
            </Shelf>
          {/if}
          {#if home.forgotten.length}
            <Shelf title="Been a while" note="Albums you haven’t had on lately">
              {#each home.forgotten as row (row.album.group.name)}{@render tile(row.album, idle(row))}{/each}
            </Shelf>
          {/if}
          {#if home.recent.length}
            <Shelf title="Recently played">{#each home.recent as row (row.group.name)}{@render tile(row)}{/each}</Shelf>
          {/if}
          {#if home.fresh.length}
            <Shelf title="Just added">{#each home.fresh as row (row.group.name)}{@render tile(row)}{/each}</Shelf>
          {/if}
        {:else if section === "dial"}
          <div class="keys big" use:halo>{#each home.speed_dial as track, i (track.id)}{@render key(i)}{/each}</div>
          <p>{home.personal ? "The songs you play most, with recent favourites first. Press 1–9 on this page to start one." : "Random picks for now. This fills with your favourites as you listen."}</p>
        {:else if section === "mixes"}
          <div class="grid mixgrid" use:halo>{#each home.mixes as mix (mix.key)}<MixCard {mix} play={() => playSongs(mix.tracks)} menu={e => mixed(e, mix)} />{/each}</div>
        {:else if section === "idle"}
          <div class="grid" use:halo>{#each home.forgotten as row (row.album.group.name)}{@render tile(row.album, idle(row))}{/each}</div>
        {:else}
          <div class="grid" use:halo>{#each home.fresh as row (row.group.name)}{@render tile(row)}{/each}</div>
        {/if}
      </div>
    {/key}
  {/if}
</div>

<style>
  .home { height: 100%; overflow-y: auto; container-type: inline-size; scrollbar-gutter: stable; padding: 26px var(--gutter) 34px; box-sizing: border-box; }
  header { display: flex; align-items: end; justify-content: space-between; gap: 16px; margin-bottom: 18px; }
  h1 { font-size: clamp(30px, 5.4cqi, 50px); font-weight: 840; font-stretch: 122%; letter-spacing: -.035em; }
  header p { margin: 7px 0 0; }
  .again { flex: none; background: var(--raised); color: var(--text); border-radius: 99px; padding: 10px 17px 10px 13px; }
  .again span { display: grid; transition: transform .8s var(--spring); }
  .content { display: grid; gap: 34px; margin-top: 20px; }

  .recap { position: relative; height: 104px; margin-bottom: 16px; }
  .hide { position: absolute; z-index: 3; top: 8px; right: 8px; padding: 8px; border-radius: 50%; color: #fff; background: #0008; opacity: 0; }
  .recap:hover .hide, .hide:focus-visible { opacity: 1; }
  .hide:hover:enabled { color: #fff; background: #000c; }
  .bento { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); grid-auto-rows: calc((100cqi - 42px) / 4); gap: 14px; }
  .bento > * { border-radius: 24px; min-width: 0; }
  .spotlight, .dial { grid-column: span 2; grid-row: span 2; }
  .mixes { grid-column: span 3; }
  .spotlight { --tint: oklch(from var(--art) l calc(c * var(--vivid)) h); position: relative; overflow: hidden; display: flex; flex-direction: column; justify-content: end; padding: 24px; box-sizing: border-box;
    background: radial-gradient(120% 100% at 0 0, color-mix(in oklab, var(--tint) 74%, var(--bg)), color-mix(in oklab, var(--tint) 26%, var(--bg)) 80%); }
  .sleeve { position: absolute; top: 24px; left: 24px; width: min(62%, 100% - 132px); transition: transform .6s var(--spring); }
  .spotlight:hover .sleeve { transform: rotate(-3deg) scale(1.03); }
  .spotlight:hover .sleeve :global(.record) { transform: translateX(44%) rotate(60deg); }
  .by { z-index: 2; pointer-events: none; }
  .words { position: relative; display: grid; gap: 2px; padding-right: 62px; }
  .words > * { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .words small { font-size: 13px; font-weight: 600; color: color-mix(in srgb, var(--text) 82%, transparent); }
  .words strong { font-size: clamp(20px, 3.4cqi, 31px); font-weight: 820; font-stretch: 114%; letter-spacing: -.03em; line-height: 1.12; }
  .words span { color: color-mix(in srgb, var(--text) 82%, transparent); }
  .cover { position: absolute; inset: 0; border-radius: inherit; padding: 0; }
  .cover:hover:enabled { background: none; }
  .cover:active:enabled { transform: none; }
  .go { position: absolute; right: 22px; bottom: 24px; width: 54px; height: 54px; padding: 0; border-radius: 50%; background: var(--text); color: var(--bg); }
  .go:hover:enabled { background: var(--accent); color: var(--on-accent); transform: scale(1.1); }

  .dial { display: flex; flex-direction: column; gap: 12px; padding: 18px; box-sizing: border-box; background: var(--surface); border: 1px solid var(--line); }
  .title { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; }
  .title small { color: var(--muted); font-size: 13px; }
  .keys { flex: 1; min-height: 0; display: grid; grid-template: repeat(3, minmax(0, 1fr)) / repeat(3, minmax(0, 1fr)); gap: 9px; }
  .key { position: relative; display: block; padding: 0; border-radius: 13px; overflow: hidden; min-height: 0; }
  .key:hover:enabled { transform: scale(1.05); z-index: 2; background: none; }
  .key.current { box-shadow: 0 0 0 2.5px var(--accent); }
  kbd { position: absolute; top: 6px; left: 6px; z-index: 3; min-width: 20px; box-sizing: border-box; padding: 2px 5px; border-radius: 7px; background: #05070dc9; color: white; font: 700 12px/16px var(--font); }
  .name { position: absolute; inset: auto 0 0; z-index: 3; padding: 22px 8px 7px; background: linear-gradient(transparent, #05070de0); color: white; font-size: 12px; font-weight: 640; text-align: left; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; transform: translateY(100%); transition: transform .3s var(--out); }
  .state { position: absolute; z-index: 3; top: 6px; right: 6px; display: grid; place-items: center; width: 26px; height: 26px; border-radius: 50%; background: var(--accent); color: var(--on-accent); opacity: 0; transform: scale(.5); transition: opacity .15s, transform .4s var(--spring); }
  .state :global(svg) { width: 13px; height: 13px; }
  .key:is(:hover, :focus-visible, .current) .name { transform: none; }
  .key:is(:hover, :focus-visible, .current) .state { opacity: 1; transform: none; }
  .big { grid-template: none / repeat(auto-fill, minmax(150px, 1fr)); gap: 16px; }
  .big .key { aspect-ratio: 1; border-radius: 18px; }
  .big .name { transform: none; font-size: 14px; padding: 34px 12px 11px; }

  .mixes { background: var(--raised); overflow: hidden; }
  .shuffle { flex-direction: column; align-items: start; justify-content: space-between; padding: 20px; background: var(--accent); color: var(--on-accent); text-align: left; }
  .shuffle.wide { grid-column: 1 / -1; }
  .shuffle strong { font-size: clamp(16px, 2.5cqi, 24px); font-weight: 820; font-stretch: 112%; letter-spacing: -.025em; line-height: 1.04; }
  .shuffle :global(svg) { width: 32px; height: 32px; transition: transform .6s var(--spring); }
  .shuffle:hover:enabled { background: color-mix(in oklab, var(--accent) 88%, white); color: var(--on-accent); }
  .shuffle:hover :global(svg) { transform: translateX(8px) scale(1.12); }

  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(150px, 100%), 1fr)); gap: 24px 18px; }
  .mixgrid { grid-template-columns: repeat(auto-fill, minmax(min(230px, 100%), 1fr)); }

  @container (min-width: 1040px) {
    .bento { grid-template-columns: repeat(6, minmax(0, 1fr)); grid-auto-rows: calc((100cqi - 70px) / 12 - 7px); }
    .spotlight, .dial { grid-row: span 4; }
    .mixes, .shuffle { grid-column: span 2; }
    .mixes { grid-row: span 3; }
    .shuffle:not(.wide) { flex-direction: row-reverse; align-items: center; padding: 0 24px; }
    .shuffle.wide { grid-column: span 2; grid-row: span 4; }
  }
  @container (max-width: 560px) {
    header { flex-wrap: wrap; }
    .bento { grid-template-columns: repeat(2, minmax(0, 1fr)); grid-auto-rows: calc((100cqi - 14px) / 2); }
    .mixes, .shuffle { grid-column: 1 / -1; }
  }
</style>
