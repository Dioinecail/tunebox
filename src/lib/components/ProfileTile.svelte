<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { commands, type Category, type Group, type Stats_Serialize as Stats } from "../bindings";
  import { abouts, badges, last, levels, peek, progress, showing, stones, story } from "../badges";
  import { openMenu } from "../menu";
  import { album, playGroup, playSongs, songs } from "../play";
  import { dayName, length, lengthText, parts, period, periods, times, trend, type Bar, type Part } from "../profile";
  import { player, send } from "../stores/player";
  import Badge from "./Badge.svelte";
  import CollectionTile from "./CollectionTile.svelte";
  import Columns from "./Columns.svelte";
  import Cover from "./Cover.svelte";
  import DayClock from "./DayClock.svelte";
  import Icon from "./Icon.svelte";
  import Recaps from "./Recaps.svelte";
  import SongRow from "./SongRow.svelte";
  import YearMap from "./YearMap.svelte";

  // One part of the profile page. It shows more when it is wider.
  let { id, width, stats, open }: { id: Part; /** In columns of the page. */ width: number; stats: Stats; open: (group: Group) => void } = $props();
  const reaches = { Week: 7, Month: 30, Year: 365, All: null };
  const befores = { Week: "the 7 days before", Month: "the 30 days before", Year: "the 12 months before", All: "" };
  let wide = $derived(width > 1);
  let room = $state(0);
  let bars = $derived(id === "plays" || id === "time" ? trend(stats.days, stats.today, reaches[$period]) : []);
  let ms = $derived(stats.heard_ms ?? 0);
  // Days counted, starting no earlier than the first song ever.
  let reach = $derived(Math.min(reaches[$period] ?? Infinity, stats.today - (stats.days[0]?.day ?? stats.today) + 1));
  // Only these say something without any music in the chosen time.
  let quiet = $derived(!stats.plays && !["streak", "heard", "calendar", "recaps", "badges"].includes(id));

  let change = $derived.by(() => {
    const [now, then] = id === "time" ? [ms, stats.before?.heard_ms ?? 0] : [stats.plays, stats.before?.plays ?? 0];
    if (!then) return;
    const percent = Math.round((now - then) / then * 100);
    return { percent, text: percent ? `${Math.abs(percent).toLocaleString()}% ${percent > 0 ? "more" : id === "time" ? "less" : "fewer"} than ${befores[$period]}` : `The same as ${befores[$period]}` };
  });

  const known = $derived(new Set(stats.days.map(day => day.day)));
  let recent = $derived(Array.from({ length: wide ? 14 : 7 }, (_, i) => stats.today - (wide ? 13 : 6) + i));
  let share = $derived(stats.library.songs ? stats.library.heard_songs / stats.library.songs : 0);
  let percent = $derived(share && share < .01 ? "<1" : String(Math.floor(share * 100)));

  const names = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
  let weekdays = $derived<Bar[]>(stats.weekdays.map((value, i) => ({ label: names[i], tick: names[i].slice(0, wide ? 3 : 1), value, ms: 0 })));
  let decades = $derived.by<Bar[]>(() => {
    const first = stats.decades[0]?.decade, last = stats.decades.at(-1)?.decade;
    if (first === undefined || last === undefined) return [];
    const plays = new Map(stats.decades.map(({ decade, plays }) => [decade, plays]));
    return Array.from({ length: (last - first) / 10 + 1 }, (_, i) => first + i * 10)
      .map(decade => ({ label: `Music from the ${decade}s`, tick: wide ? `${decade}s` : `’${String(decade).slice(2)}`, value: plays.get(decade) ?? 0, ms: 0 }));
  });
  const parts24 = [["Morning", 5, 12], ["Afternoon", 12, 17], ["Evening", 17, 22], ["Night", 22, 29]] as const;
  let times24 = $derived(parts24.map(([name, from, to]) => ({ name, plays: Array.from({ length: to - from }, (_, i) => stats.hours[(from + i) % 24]).reduce((a, b) => a + b, 0) })));
  const percentOf = (part: number) => `${Math.round(part / Math.max(1, stats.plays) * 100)}%`;

  const group = (kind: Category, name: string): Group => ({ kind, name, artists: [] });
  const face = (path: string | null) => path ? convertFileSrc(path) : "";
  let [first, ...others] = $derived(stats.top_artists);
  let topSongs = $derived(stats.top_songs.slice(0, width > 2 ? 10 : 5));
  let topPlays = $derived(Math.max(1, stats.top_songs[0]?.plays ?? 1));
  let fit = $derived(Math.max(2, Math.floor((room + 16) / 158)));

  let mine = $derived(($badges?.list ?? []).filter(badge => Object.hasOwn(abouts, badge.id)));
  // The latest ones, and then the ones that are almost there.
  let gems = $derived([
    ...mine.filter(badge => badge.earned.length).sort((a, b) => last(b) - last(a) || b.earned.length - a.earned.length),
    ...mine.filter(badge => !badge.earned.length).sort((a, b) => progress(b) - progress(a))
  ]);
  let fitting = $derived(Math.max(3, Math.floor((room + 10) / 122)));
  function pick(index: number) {
    const chosen = stats.top_songs[index].track.id;
    if (chosen === $player?.track?.id) void send($player.status === "Playing" ? commands.pause() : commands.resume());
    else void playSongs(stats.top_songs.map(song => song.track.id), index);
  }
</script>

{#snippet number(pairs: [string, string][])}
  <strong class="number">{#each pairs as [value, unit]}<span>{value}</span><small>{unit}</small>{/each}</strong>
{/snippet}

<div class="tile" class:wide>
  <header>
    <h2>{parts[id].name}</h2>
    {#if id === "songs" && topSongs.length}<button title="Play your top songs" aria-label="Play your top songs" onclick={() => playSongs(stats.top_songs.map(song => song.track.id), 0)}><Icon name="play" /></button>{/if}
    {#if id === "badges" && mine.length}<button class="all" onclick={() => showing.set({})}>{levels(mine)} of {mine.reduce((sum, badge) => sum + badge.goals.length, 0)} earned<Icon name="right" /></button>{/if}
    {#if id === "calendar"}<small>{stats.days.length.toLocaleString()} {stats.days.length === 1 ? "day" : "days"} with music so far</small>{/if}
  </header>
  {#if quiet}
    <p class="quiet">{$period === "All" ? "Nothing played yet." : `Nothing played in the last ${periods.find(([key]) => key === $period)?.[1]}.`}</p>
  {:else if id === "plays" || id === "time"}
    <div class="figure">
      <div>
        {@render number(id === "plays" ? [[stats.plays.toLocaleString(), ""]] : length(ms))}
        {#if change}<span class="change">{#if change.percent}<Icon name={change.percent > 0 ? "up" : "down"} />{/if}{change.text}</span>
        {:else if id === "plays"}<span class="change">{songs(stats.songs)} by {stats.artists.toLocaleString()} {stats.artists === 1 ? "artist" : "artists"}</span>
        {:else if reach > 1}<span class="change">About {lengthText(ms / reach)} a day</span>
        {:else}<span class="change">All of it today</span>{/if}
      </div>
      <Columns {bars} time={id === "time"} small={!wide} label={id === "plays" ? "Plays over time" : "Listening time"} />
    </div>
  {:else if id === "recaps"}
    <Recaps days={stats.days} today={stats.today} />
  {:else if id === "badges"}
    <ul class="gems" bind:clientWidth={room} style:--fit={fitting}>
      {#each gems.slice(0, fitting * 2) as badge (badge.id)}
        {@const level = badge.earned.length}
        <li><button use:peek={badge} aria-label={story(badge)} onclick={() => showing.set({ id: badge.id })}>
          <Badge {badge} size={62} />
          <strong>{abouts[badge.id].name}</strong>
          {#if level}<small>{badge.goals.length > 1 ? stones[level - 1].name : dayName(badge.earned[0])}</small>{:else}<i style:--share={progress(badge)}></i>{/if}
        </button></li>
      {/each}
    </ul>
  {:else if id === "streak"}
    {@render number([[String(stats.streak), stats.streak === 1 ? "day in a row" : "days in a row"]])}
    <span class="change">Longest: {stats.longest_streak.toLocaleString()} {stats.longest_streak === 1 ? "day" : "days"}</span>
    <ol class="week">
      {#each recent as day (day)}
        {@const on = known.has(day)}
        <li class:on class:today={day === stats.today} title="{dayName(day, { weekday: 'long', month: 'short', day: 'numeric' })}: {on ? 'music' : 'no music'}"><i>{#if on}<Icon name="check" />{/if}</i><span>{dayName(day, { weekday: "narrow" })}</span></li>
      {/each}
    </ol>
  {:else if id === "heard"}
    <div class="heardrow">
      <div class="ring" role="img" aria-label="{percent}% of your library">
        <svg viewBox="0 0 100 100" aria-hidden="true"><circle cx="50" cy="50" r="43" /><circle class="arc" cx="50" cy="50" r="43" pathLength="1" style:stroke-dashoffset={1 - share} /></svg>
        <b>{percent}<small>%</small></b>
      </div>
      <p><b>{stats.library.heard_songs.toLocaleString()}</b> of {songs(stats.library.songs)} <span>played at least once</span></p>
      {#if wide}<dl><div><dt>Albums</dt><dd>{stats.library.albums.toLocaleString()}</dd></div><div><dt>Artists</dt><dd>{stats.library.artists.toLocaleString()}</dd></div><div><dt>Music</dt><dd>{lengthText(stats.library.duration_ms ?? 0)}</dd></div></dl>{/if}
    </div>
  {:else if id === "artists" && first}
    <div class="artists" class:alone={!others.length} class:full={width > 2}>
      <button class="champion" aria-label="Open {first.name}, {times(first.plays)}" onclick={() => open(group("Artist", first.name))} oncontextmenu={e => openMenu(e, { kind: "group", group: group("Artist", first.name), cover: first.cover_id, count: 0 })}>
        {#if first.picture}<img src={face(first.picture)} alt="" />{:else}<Cover id={first.cover_id} large fill fallback="Artist" />{/if}
        <span><b>{first.name}</b><small>{times(first.plays)} · {lengthText(first.heard_ms ?? 0)}</small></span>
      </button>
      {#if others.length}
        <ol>
          {#each others.slice(0, width > 2 ? 8 : wide ? 4 : 3) as artist, i (artist.name)}
            <li><button aria-label="Open {artist.name}, {times(artist.plays)}" style:--share={artist.plays / first.plays} onclick={() => open(group("Artist", artist.name))} oncontextmenu={e => openMenu(e, { kind: "group", group: group("Artist", artist.name), cover: artist.cover_id, count: 0 })}>
              <span class="place">{i + 2}</span>
              <span class="face">{#if artist.picture}<img src={face(artist.picture)} alt="" />{:else}<Cover id={artist.cover_id} fill fallback="Artist" />{/if}</span>
              <span class="who"><strong>{artist.name}</strong><small>{times(artist.plays)}</small></span>
            </button></li>
          {/each}
        </ol>
      {/if}
    </div>
  {:else if id === "songs"}
    <div class="songs" class:two={width > 2} style:--rows={Math.ceil(topSongs.length / 2)}>{#each topSongs as song, i (song.track.id)}<SongRow track={song.track} number={i + 1} plays={song.plays} share={Math.max(.06, song.plays / topPlays)} play={() => pick(i)} />{/each}</div>
  {:else if id === "albums"}
    <div class="albums" bind:clientWidth={room} style:--fit={fit}>
      {#each stats.top_albums.slice(0, fit) as { album: row, plays } (row.group.name)}
        <CollectionTile name={row.group.name} artists={row.group.artists} count={row.songs} detail={times(plays)} cover={row.cover_id} kind="Album"
          open={() => open(row.group)} play={() => playGroup(album(row.group.name))} menu={e => openMenu(e, { kind: "group", group: row.group, cover: row.cover_id, count: row.songs })} />
      {:else}<p class="quiet">These songs don’t belong to an album.</p>{/each}
    </div>
  {:else if id === "calendar"}
    <YearMap days={stats.days} today={stats.today} />
  {:else if id === "clock"}
    <div class="clockrow">
      <DayClock hours={stats.hours} />
      {#if wide}<ul class="lines">{#each times24 as { name, plays } (name)}<li style:--share={plays / Math.max(1, ...times24.map(part => part.plays))}><span>{name}</span><b>{percentOf(plays)}</b><i></i></li>{/each}</ul>{/if}
    </div>
  {:else if id === "genres"}
    <ul class="lines">
      {#each stats.genres.slice(0, 5) as genre (genre.name)}
        <li style:--share={genre.plays / stats.genres[0].plays}><button title="Open {genre.name}" onclick={() => open(group("Genre", genre.name))}>{genre.name}</button><b title={times(genre.plays)}>{percentOf(genre.plays)}</b><i></i></li>
      {:else}<li class="quiet">These songs have no genre in their tags.</li>{/each}
    </ul>
  {:else if id === "moments"}
    <ul class="moments">
      {#if stats.best_day}<li><i><Icon name="wave" /></i><span><strong>{times(stats.best_day.plays)} on {dayName(stats.best_day.day)}</strong><small>Your biggest day</small></span></li>{/if}
      {#if stats.repeat}
        {@const { track, plays, day } = stats.repeat}
        <li><i class="cover"><Cover id={track.id} size={40} /></i><span><strong title={track.title}>{track.title}</strong><small>{plays} times on {dayName(day)}</small></span></li>
      {/if}
      <li><i><Icon name="wand" /></i><span><strong>{stats.discovered ? `${songs(stats.discovered)}` : "No new songs"}</strong><small>Heard for the first time</small></span></li>
      <li><i><Icon name="library" /></i><span><strong>{stats.albums.toLocaleString()} {stats.albums === 1 ? "album" : "albums"}</strong><small>By {stats.artists.toLocaleString()} {stats.artists === 1 ? "artist" : "artists"}</small></span></li>
    </ul>
  {:else if id === "weekdays"}
    <Columns bars={weekdays} label="Plays by weekday" />
  {:else if id === "decades"}
    {#if decades.length}<Columns bars={decades} label="Plays by release decade" />{:else}<p class="quiet">These songs have no year in their tags.</p>{/if}
  {/if}
</div>

<style>
  .tile { height: 100%; box-sizing: border-box; display: flex; flex-direction: column; min-width: 0; padding: 16px 18px 18px; border-radius: inherit; }
  header { display: flex; align-items: center; justify-content: space-between; gap: 12px; flex: none; height: 24px; margin-bottom: 8px; }
  h2 { font-size: 15px; font-stretch: 100%; font-weight: 640; letter-spacing: -.005em; color: color-mix(in srgb, var(--text) 78%, transparent); white-space: nowrap; }
  header small { color: var(--muted); font-size: 13px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  header button { padding: 8px; margin-right: -4px; border-radius: 50%; color: var(--text); background: color-mix(in srgb, var(--text) 10%, transparent); }
  header button:hover:enabled { background: var(--accent); color: var(--on-accent); }
  header button :global(svg) { width: 15px; height: 15px; }
  .quiet { margin: auto 0; color: var(--muted); font-size: 14px; }

  .number { display: flex; align-items: baseline; gap: 5px; font-weight: 840; font-stretch: 116%; letter-spacing: -.04em; line-height: 1; white-space: nowrap; }
  .number span { font-size: 40px; }
  .number small { font-size: 16px; font-stretch: 100%; font-weight: 620; letter-spacing: -.01em; margin-right: 5px; color: color-mix(in srgb, var(--text) 78%, transparent); }
  .change { display: flex; align-items: center; gap: 4px; margin-top: 7px; font-size: 13px; font-weight: 540; line-height: 1.3; color: var(--muted); }
  .change :global(svg) { width: 15px; height: 15px; flex: none; color: var(--text); }
  .figure { flex: 1; min-height: 0; display: flex; flex-direction: column; gap: 10px; }
  .wide .figure { flex-direction: row; gap: 26px; }
  .wide .figure > div:first-child { width: 168px; flex: none; }
  .wide .number span { font-size: 46px; }
  .wide .figure > :global(.chart) { margin-top: -30px; }

  .all { gap: 4px; padding: 6px 8px 6px 12px; border-radius: 99px; font-size: 13px; }
  .gems { flex: 1; min-height: 0; display: grid; grid-template-columns: repeat(var(--fit), minmax(0, 1fr)); grid-template-rows: repeat(2, minmax(0, 1fr)); gap: 6px 10px; margin: 0 -6px -8px; padding: 0; list-style: none; }
  .gems li { display: grid; min-width: 0; }
  .gems button { display: grid; justify-items: center; align-content: center; gap: 0; min-width: 0; padding: 4px; border-radius: 14px; }
  .gems button > :global(.badge) { margin-bottom: 5px; }
  .gems strong { max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13px; font-weight: 660; color: var(--text); }
  .gems small { font-size: 12px; color: var(--muted); }
  .gems i { width: 58px; height: 4px; margin-top: 6px; border-radius: 2px; background: linear-gradient(90deg, var(--primary) calc(var(--share) * 100%), color-mix(in oklab, var(--text) 14%, transparent) 0); }

  .week { display: flex; justify-content: space-between; gap: 4px; margin: auto 0 0; padding: 0; list-style: none; }
  .week li { flex: 1; max-width: 34px; display: grid; justify-items: center; gap: 5px; font-size: 12px; font-weight: 600; color: var(--muted); }
  .week i { display: grid; place-items: center; width: 100%; max-width: 28px; aspect-ratio: 1; border-radius: 50%; box-shadow: inset 0 0 0 1.5px var(--line); }
  .week .on i { background: var(--primary); color: var(--on-primary); box-shadow: none; }
  .week .today { color: var(--text); }
  .week .today:not(.on) i { box-shadow: inset 0 0 0 2px color-mix(in srgb, var(--text) 46%, transparent); }
  .week :global(svg) { width: 62%; height: 62%; stroke-width: 2.6; }

  .heardrow { flex: 1; min-height: 0; display: flex; align-items: center; gap: 16px; container-type: inline-size; }
  @container (max-width: 215px) { .heardrow .ring { width: 48cqi; height: auto; } .heardrow p span { display: none; } }
  .ring { position: relative; flex: none; height: 100%; max-height: 118px; aspect-ratio: 1; display: grid; place-items: center; }
  .ring svg { position: absolute; inset: 0; transform: rotate(-90deg); }
  circle { fill: none; stroke: color-mix(in oklab, var(--text) 9%, transparent); stroke-width: 10; }
  .arc { stroke: var(--primary); stroke-linecap: round; stroke-dasharray: 1 1.2; animation: wind 1.1s var(--slide) backwards; transition: stroke-dashoffset .8s var(--slide); }
  @keyframes wind { from { stroke-dashoffset: 1; } }
  .ring b { font-size: 27px; font-weight: 840; font-stretch: 112%; letter-spacing: -.04em; }
  .ring small { font-size: 14px; font-weight: 640; }
  .heardrow p { flex: 1; min-width: 0; margin: 0; font-size: 14px; line-height: 1.4; color: var(--muted); }
  .heardrow p b { color: var(--text); font-weight: 740; }
  dl { display: grid; gap: 8px; margin: 0; padding-left: 20px; border-left: 1px solid var(--line); }
  dl div { display: flex; justify-content: space-between; gap: 18px; font-size: 14px; }
  dt { color: var(--muted); }
  dd { margin: 0; font-weight: 700; }

  .artists { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 16px; }
  .artists.full { grid-template-columns: minmax(0, 3fr) minmax(0, 7fr); }
  .artists.alone { grid-template-columns: minmax(0, 1fr); }
  .tile:not(.wide) .artists:not(.alone) { grid-template-columns: minmax(0, 1fr); grid-template-rows: minmax(0, 3fr) minmax(0, 4fr); gap: 10px; }
  .tile:not(.wide) .songs :global(:is(.time, .number)) { display: none; }
  .tile:not(.wide) .songs :global(.more) { position: absolute; right: 4px; }
  .tile:not(.wide) .songs :global(.song:is(:hover, :focus-within) .plays) { visibility: hidden; }
  .champion { position: relative; display: block; min-width: 0; min-height: 0; padding: 0; border-radius: 16px; overflow: hidden; text-align: left; isolation: isolate; }
  .champion > img, .champion > :global(span:first-child) { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; transition: scale .6s var(--out); }
  .champion:hover > img, .champion:hover > :global(span:first-child) { scale: 1.05; }
  .champion > span:last-child { position: absolute; inset: auto 0 0; display: grid; gap: 2px; padding: 46px 16px 14px; background: linear-gradient(transparent, #000c); color: #fff; }
  .champion b { font-size: 23px; font-weight: 820; font-stretch: 114%; letter-spacing: -.03em; line-height: 1.08; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .champion small { font-size: 13px; color: #ffffffd0; }
  .artists ol { display: grid; grid-auto-rows: minmax(0, 1fr); gap: 4px; margin: 0; padding: 0; list-style: none; min-width: 0; }
  .full ol { grid-template-columns: repeat(2, minmax(0, 1fr)); grid-template-rows: repeat(4, minmax(0, 1fr)); grid-auto-flow: column; column-gap: 14px; }
  .artists li { min-width: 0; display: grid; }
  .artists li button { position: relative; isolation: isolate; display: flex; align-items: center; justify-content: start; gap: 12px; min-width: 0; padding: 4px 12px 4px 10px; border-radius: 12px; color: var(--text); text-align: left; }
  .artists li button::before { content: ""; position: absolute; z-index: -1; inset: 0; border-radius: inherit; background: linear-gradient(90deg, color-mix(in srgb, var(--primary) 14%, transparent), color-mix(in srgb, var(--primary) 52%, transparent)); transform-origin: left; transform: scaleX(var(--share)); animation: widen .9s var(--slide) backwards; }
  @keyframes widen { from { transform: scaleX(0); } }
  .place { width: 16px; flex: none; text-align: center; font-size: 14px; font-weight: 640; color: color-mix(in srgb, var(--text) 72%, transparent); }
  .face { position: relative; width: 46px; height: 46px; flex: none; border-radius: 50%; overflow: hidden; }
  .face img, .face > :global(span) { width: 100%; height: 100%; object-fit: cover; border-radius: inherit; }
  .who { display: grid; min-width: 0; }
  .who > * { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .who strong { font-size: 15px; font-weight: 640; }
  .who small { font-size: 13px; color: color-mix(in srgb, var(--text) 68%, transparent); }

  .songs { --tint: var(--primary); flex: 1; min-height: 0; margin: 0 -6px; display: grid; align-content: space-between; grid-template-columns: minmax(0, 1fr); }
  .songs.two { grid-template-columns: repeat(2, minmax(0, 1fr)); grid-template-rows: repeat(var(--rows), auto); grid-auto-flow: column; column-gap: 18px; }
  .albums { flex: 1; min-height: 0; display: grid; grid-template-columns: repeat(var(--fit), minmax(0, 168px)); gap: 16px; align-items: start; }
  .albums .quiet { grid-column: 1 / -1; align-self: center; }

  .clockrow { flex: 1; min-height: 0; display: flex; gap: 30px; }
  .clockrow > :global(div) { flex: 1; min-width: 0; }
  .clockrow .lines { flex: 1; }
  .lines { flex: 1; min-height: 0; display: grid; align-content: space-evenly; gap: 6px; margin: 0; padding: 0; list-style: none; }
  .lines li { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 5px 12px; align-items: baseline; font-size: 14px; }
  .lines li > button, .lines li > span { justify-self: start; max-width: 100%; padding: 0; border-radius: 3px; display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 600; color: var(--text); text-align: left; }
  .lines li > button:hover:enabled { background: none; text-decoration: underline; text-underline-offset: .16em; }
  .lines b { font-weight: 640; font-variant-numeric: tabular-nums; color: color-mix(in srgb, var(--text) 78%, transparent); }
  .lines i { grid-column: 1 / -1; height: 8px; border-radius: 0 4px 4px 0; background: color-mix(in oklab, var(--primary) 72%, var(--bg)); transform-origin: left; width: max(4px, calc(var(--share) * 100%)); transition: width .6s var(--slide); animation: widen0 .8s var(--slide) backwards; }
  .lines li:first-child i { background: var(--live); }
  .clockrow .lines li:first-child i { background: color-mix(in oklab, var(--primary) 72%, var(--bg)); }
  @keyframes widen0 { from { transform: scaleX(0); } }

  .moments { flex: 1; min-height: 0; display: grid; align-content: space-evenly; gap: 8px; margin: 0; padding: 0; list-style: none; }
  .wide .moments { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px 22px; }
  .moments li { display: flex; align-items: center; gap: 12px; min-width: 0; }
  .moments i { display: grid; place-items: center; flex: none; width: 40px; height: 40px; border-radius: 11px; background: color-mix(in oklab, var(--primary) 26%, var(--raised)); color: var(--text); overflow: hidden; }
  .moments i :global(svg) { width: 19px; height: 19px; }
  .moments span { display: grid; min-width: 0; }
  .moments span > * { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .moments strong { font-size: 15px; font-weight: 680; }
  .moments small { font-size: 13px; color: var(--muted); }
  @media(prefers-reduced-motion: reduce) { .arc, .lines i, .artists li button::before { animation: none; } }
</style>
