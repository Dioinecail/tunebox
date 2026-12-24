<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";
  import type { Badge, Played_Serialize as Played, Recap_Serialize as Recap, Track_Serialize as Track } from "../bindings";
  import { abouts, peek, stones } from "../badges";
  import { contrast } from "../palette";
  import { songs as songCount } from "../play";
  import { dayName, lengthText, profile, times, trend, type Bar } from "../profile";
  import { formats, hourName, likeness, lines, listener, type Edition, type Format, type Look, type Mood, type Scene } from "../recap";
  import Badge_ from "./Badge.svelte";
  import Columns from "./Columns.svelte";
  import Cover from "./Cover.svelte";
  import DayClock from "./DayClock.svelte";
  import Disc from "./Disc.svelte";
  import Icon from "./Icon.svelte";
  import NameArt from "./NameArt.svelte";
  import Portrait from "./Portrait.svelte";
  import Sleeve from "./Sleeve.svelte";
  import Tally from "./Tally.svelte";

  // One page of a recap. Its parts arrive one after another.
  let { scene, recap, edition, span, mood, look, badges, format, playing, play, keep, kept, again, change }: {
    scene: Scene; recap: Recap; edition: Edition; span: [number, number]; mood: Mood; look: Look; badges: Badge[]; format: Format; playing: boolean;
    play: () => void; keep: () => void; kept: boolean; again: () => void; change: (format: Format) => void;
  } = $props();
  let stats = $derived(recap.stats);
  let say = $derived(lines(edition, recap));
  let me = $derived(listener(recap, edition.world));
  let minutes = $derived(Math.round((stats.heard_ms ?? 0) / 60_000));
  const face = (artist: Played) => artist.picture ? convertFileSrc(artist.picture) : "";
  const date = (day: number, year = false) => dayName(day, { month: "long", day: "numeric", ...(year && { year: "numeric" }) });
  let bars = $derived(trend(stats.days.filter(day => day.day >= span[0] && day.day <= span[1]), Math.min(span[1], stats.today), Math.min(span[1], stats.today) - span[0] + 1));
  let decades = $derived.by<Bar[]>(() => {
    const plays = new Map(stats.decades.map(({ decade, plays }) => [decade, plays]));
    const [first, last] = [stats.decades[0]?.decade ?? 0, stats.decades.at(-1)?.decade ?? -10];
    return Array.from({ length: (last - first) / 10 + 1 }, (_, i) => first + i * 10).map(decade => ({ label: `Music from the ${decade}s`, tick: `’${String(decade).slice(2)}`, value: plays.get(decade) ?? 0, ms: 0 }));
  });
  let peak = $derived(stats.hours.indexOf(Math.max(...stats.hours)));
  // The title grows with the window and shrinks with the length of its word.
  const fit = (text: string, most: number, share: number) => `min(${most}px, ${(share / Math.max(3, text.length)).toFixed(2)}cqw, 30cqh)`;
  /** Short names stay on one line, long ones take two, and no word is broken. */
  function sized(text: string, most: number) {
    const letters = Math.max(3, ...text.split(" ").map(word => word.length), text.length > 14 ? Math.ceil(text.length / 2) + 1 : text.length);
    return `max(26px, min(${most}px, ${(124 / letters).toFixed(2)}cqw, 30cqh))`;
  }
  let placed = $derived(scene.place === undefined ? undefined : scene.of === "song"
    ? { track: stats.top_songs[scene.place - 1].track, name: stats.top_songs[scene.place - 1].track.title, by: stats.top_songs[scene.place - 1].track.artist, plays: stats.top_songs[scene.place - 1].plays, artist: undefined }
    : { track: undefined, name: stats.top_artists[scene.place - 1].name, by: lengthText(stats.top_artists[scene.place - 1].heard_ms ?? 0), plays: stats.top_artists[scene.place - 1].plays, artist: stats.top_artists[scene.place - 1] });
</script>

{#snippet words(text: string, delay = 0)}<span class="kinetic">{#each text.split(" ") as word, i}<span class="mask"><span style:--at="{delay + i * 70}ms">{word}</span></span>{" "}{/each}</span>{/snippet}
{#snippet head(track: Track, plays: string)}
  <h1 class="name" style:font-size={sized(track.title, 78)}>{@render words(track.title, 520)}</h1>
  <p class="by in" style:--at="820ms">{track.artist}</p>
  {#if plays}<p class="fact in" style:--at="940ms">{plays}</p>{/if}
{/snippet}
{#snippet portrait(artist: Played, icon = false)}
  {#if artist.picture}<img src={face(artist)} alt="" draggable="false" />{:else}<Cover id={artist.cover_id} fill large={!icon} fallback="Artist" />{/if}
{/snippet}

<div class="scene {scene.at}" class:wide={["busy", "clock", "months"].includes(scene.at)}>
  {#if scene.at === "ready"}
    <div class="leader" aria-label="Get ready">{#each [3, 2, 1] as number, i (number)}<b style:--at="{i * 1000}ms">{number}</b>{/each}<svg viewBox="-50 -50 100 100" aria-hidden="true"><circle r="46" /><circle r="46" pathLength="1" class="hand" /></svg></div>
  {:else if scene.at === "title"}
    <p class="lead">{@render words(say.title, 250)}</p>
    <h1 class="huge" class:burning={look.effect === "flame"} style:font-size={fit(edition.title, 320, 128)}><NameArt text={edition.title} effect={look.effect} inks={[mood[1], mood[2], mood[3]]} dark={contrast(mood[0], "#ffffff") > 4.5} /></h1>
    <p class="fact in" style:--at="900ms">{edition.detail}{edition.state === "now" ? ", so far" : ""}</p>
  {:else if scene.at === "time"}
    <p class="lead">{@render words(say.time, 250)}</p>
    <h1 class="huge count" style:font-size={fit(minutes.toLocaleString(), 260, 140)}><Tally value={minutes} delay={450} seconds={2} /></h1>
    <p class="unit in" style:--at="900ms">{minutes === 1 ? "minute" : "minutes"}</p>
    <p class="fact in" style:--at="1500ms">{times(stats.plays)} of {songCount(stats.songs)}. {likeness(stats.heard_ms ?? 0)}</p>
  {:else if scene.at === "busy" && stats.best_day}
    <p class="lead">{@render words(say.busy, 250)}</p>
    <h1 class="name" style:font-size={sized(date(stats.best_day.day), 116)}>{@render words(date(stats.best_day.day), 500)}</h1>
    <p class="fact in" style:--at="900ms">{times(stats.best_day.plays)}, {lengthText(stats.best_day.heard_ms ?? 0)} of music{recap.longest_streak > 2 ? `. Your longest run was ${recap.longest_streak} days in a row.` : ""}</p>
    {#if bars.length > 1}<div class="chart in" style:--at="1100ms"><Columns {bars} label="Plays over time" /></div>{/if}
  {:else if scene.at === "genres"}
    <p class="lead">{@render words(say.genres, 250)}</p>
    <ol class="slabs">
      {#each stats.genres.slice(0, 5) as genre, i (genre.name)}
        <li style:--at="{500 + i * 130}ms" style:--side={i % 2 ? 1 : -1} style:--share={genre.plays / stats.genres[0].plays} style:font-size="{[1, .8, .66, .56, .5][i]}em"><b>{genre.name}</b><span>{Math.max(1, Math.round(genre.plays / Math.max(1, stats.plays) * 100))}%</span></li>
      {/each}
    </ol>
  {:else if scene.at === "artist"}
    {@const artist = stats.top_artists[0]}
    <p class="lead">{@render words(say.artist, 250)}</p>
    <div class="round big pop" style:--at="350ms">{@render portrait(artist)}</div>
    <h1 class="name" style:font-size={sized(artist.name, 110)}>{@render words(artist.name, 620)}</h1>
    <p class="fact in" style:--at="1000ms">{times(artist.plays)}, {lengthText(artist.heard_ms ?? 0)}{recap.anthem && artist.plays > recap.anthem.plays ? `. ${recap.anthem.track.title} the most.` : ""}</p>
  {:else if scene.at === "artists"}
    <p class="lead">{@render words(say.artists, 250)}</p>
    <ol class="chartlist">
      {#each stats.top_artists.slice(0, 5) as artist, i (artist.name)}
        <li style:--at="{420 + i * 120}ms"><b>{i + 1}</b><span class="round">{@render portrait(artist, true)}</span><strong>{artist.name}</strong><small>{times(artist.plays)}</small></li>
      {/each}
    </ol>
  {:else if scene.at === "songs"}
    <p class="lead">{@render words(say.songs, 250)}</p>
    <ol class="chartlist">
      {#each stats.top_songs.slice(0, 5) as { track, plays }, i (track.id)}
        <li style:--at="{420 + i * 120}ms"><b>{i + 1}</b><span class="square"><Cover id={track.id} fill /></span><strong>{track.title}<em>{track.artist}</em></strong><small>{times(plays)}</small></li>
      {/each}
    </ol>
  {:else if scene.at === "song"}
    {@const { track, plays } = stats.top_songs[0]}
    <p class="lead">{@render words(say.song, 250)}</p>
    <div class="disc pop" style:--at="350ms"><Disc id={track.id} playing picture full size="100%" seconds={7} /></div>
    {@render head(track, times(plays))}
  {:else if scene.at === "album"}
    {@const { album, plays } = stats.top_albums[0]}
    <p class="lead">{@render words(say.album, 250)}</p>
    <div class="sleeve pop" style:--at="350ms"><Sleeve id={album.cover_id} out /></div>
    <h1 class="name" style:font-size={sized(album.group.name, 78)}>{@render words(album.group.name, 620)}</h1>
    <p class="by in" style:--at="900ms">{album.group.artists.join(", ")}</p>
    <p class="fact in" style:--at="1000ms">{times(plays)}</p>
  {:else if scene.at === "found" && recap.found}
    {@const { track, plays } = recap.found}
    <p class="lead">{@render words(say.found, 250)}</p>
    <div class="cover pop" style:--at="350ms"><Cover id={track.id} tile large full /></div>
    {@render head(track, stats.discovered > 1 ? `Your favorite find, with ${times(plays)}` : times(plays))}
  {:else if scene.at === "repeat" && stats.repeat}
    {@const { track, plays, day } = stats.repeat}
    <p class="lead">{@render words(say.repeat, 250)}</p>
    <div class="echo">{#each Array.from({ length: Math.min(7, plays) }) as _, i (i)}<div class="cover" style:--i={Math.min(7, plays) - 1 - i} style:--at="{350 + i * 90}ms"><Cover id={track.id} tile large /></div>{/each}</div>
    {@render head(track, `${plays} times on ${date(day)}`)}
  {:else if scene.at === "clock"}
    <p class="lead">{@render words(say.clock, 250)}</p>
    <h1 class="huge" style:font-size={fit(hourName(peak), 190, 108)}>{@render words(hourName(peak), 480)}</h1>
    <div class="dial pop" style:--at="700ms"><DayClock hours={stats.hours} /></div>
  {:else if scene.at === "year" && recap.year}
    <p class="lead">{@render words(say.year, 250)}</p>
    <h1 class="huge" style:font-size={fit("0000", 280, 118)}>{@render words(String(recap.year), 480)}</h1>
    {#if decades.length > 1}<div class="chart short in" style:--at="900ms"><Columns bars={decades} label="Plays by release decade" /></div>{/if}
  {:else if scene.at === "months"}
    <p class="lead">{@render words(say.months, 250)}</p>
    <ol class="calendar" style:--many={Math.min(6, Math.ceil(recap.months.length / 2))}>
      {#each recap.months.slice(-12) as { month, artist }, i (month)}
        <li style:--at="{420 + i * 90}ms"><span class="round">{@render portrait(artist, true)}</span><small>{new Date(Date.UTC(Math.floor(month / 100), month % 100 - 1, 1)).toLocaleDateString("en", { month: "long", timeZone: "UTC" })}</small><strong>{artist.name}</strong></li>
      {/each}
    </ol>
  {:else if scene.at === "badges"}
    <p class="lead">{@render words(say.badges, 250)}</p>
    <ul class="gems">
      {#each badges.slice(0, 6) as badge, i (badge.id)}<li class="pop" style:--at="{450 + i * 140}ms"><span use:peek={badge}><Badge_ {badge} size={108} /></span><strong>{abouts[badge.id].name}</strong>{#if badge.goals.length > 1}<small>{stones[badge.earned.length - 1].name}</small>{/if}</li>{/each}
    </ul>
    {#if badges.length > 6}<p class="fact in" style:--at="1400ms">And {badges.length - 6} more</p>{/if}
  {:else if scene.at === "type"}
    <p class="lead">{@render words(say.type, 250)}</p>
    <div class="mark pop" style:--at="450ms"><Icon name={me.icon} /></div>
    <h1 class="name" style:font-size={sized(me.name, 130)}>{@render words(me.name, 700)}</h1>
    <p class="fact in" style:--at="1200ms">{me.about}</p>
  {:else if scene.at === "first" && recap.first}
    <p class="lead">{@render words(say.first, 250)}</p>
    <div class="cover pop" style:--at="350ms"><Cover id={recap.first.id} tile large full /></div>
    {@render head(recap.first, recap.first_day === null ? "" : date(recap.first_day, true))}
  {:else if scene.at === "last" && recap.last}
    <p class="lead">{@render words(say.last, 250)}</p>
    <div class="cover pop" style:--at="350ms"><Cover id={recap.last.id} tile large full /></div>
    {@render head(recap.last, "")}
  {:else if scene.at === "place" && placed}
    <div class="placed" class:first={scene.place === 1}>
      <b class="digit" aria-hidden="true">{scene.place}</b>
      <div class="shown" class:round={!!placed.artist}>{#if placed.artist}{@render portrait(placed.artist)}{:else if scene.place === 1}<Disc id={placed.track!.id} playing picture full size="100%" seconds={7} />{:else}<Cover id={placed.track!.id} tile large full />{/if}</div>
      <div class="told">
        <p class="lead">{@render words(scene.place === 1 ? scene.of === "song" ? say.song : say.artist : `Number ${scene.place}`, 200)}</p>
        <h1 class="name" style:font-size="min(76px, {(118 / Math.max(5, placed.name.length)).toFixed(2)}cqw, 15cqh)">{@render words(placed.name, 480)}</h1>
        <p class="by in" style:--at="720ms">{placed.by}</p>
        <p class="fact in" style:--at="820ms">{times(placed.plays)}</p>
      </div>
    </div>
  {:else if scene.at === "end"}
    <h1 class="name in" style:font-size={sized(say.end, 66)}>{say.end}</h1>
    <div class="card pop" style:--at="200ms">
      <div class="who">{#if $profile.picture}<span class="round"><Portrait src={$profile.picture} crop={$profile.crop} /></span>{/if}<span><strong>{$profile.name || me.name}</strong><small>{$profile.name ? me.name : edition.detail}</small></span><span class="sum"><strong>{minutes.toLocaleString()}</strong><small>{minutes === 1 ? "minute" : "minutes"}</small></span></div>
      <div class="lists">
        <div><h2>Artists</h2><ol>{#each stats.top_artists.slice(0, 5) as artist (artist.name)}<li>{artist.name}</li>{/each}</ol></div>
        <div><h2>Songs</h2><ol>{#each stats.top_songs.slice(0, 5) as { track } (track.id)}<li>{track.title}</li>{/each}</ol></div>
      </div>
    </div>
    <div class="doing in" style:--at="500ms">
      {#if stats.top_songs.length}<button class="main" onclick={play}><Icon name={playing ? "pause" : "play"} />{playing ? "Pause" : "Play these songs"}</button><button disabled={kept} onclick={keep}><Icon name={kept ? "check" : "playlists"} />{kept ? "Saved" : "Save as playlist"}</button>{/if}
      <button onclick={again}><Icon name="refresh" />Watch again</button>
    </div>
    <p class="ways in" style:--at="700ms">Or watch it as a {#each formats.filter(([id]) => id !== format) as [id, name], i (id)}{i ? " or a " : ""}<button onclick={() => change(id)}>{id === "stories" ? "story" : name.toLowerCase()}</button>{/each}</p>
  {/if}
</div>

<style>
  .scene { width: 100%; height: 100%; box-sizing: border-box; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: clamp(8px, 2cqh, 20px); padding: 76px clamp(20px, 6cqw, 90px) var(--under, 40px); text-align: center; color: var(--text); }
  p, h1, ol, ul { margin: 0; padding: 0; list-style: none; }
  .lead { max-width: 22em; font-size: clamp(20px, min(3.3cqw, 5cqh), 36px); font-weight: 740; font-stretch: 112%; letter-spacing: -.025em; line-height: 1.15; color: var(--text); text-wrap: balance; }
  /* Keeps words apart from what is painted behind them. */
  .lead, .name, .by, .fact, .unit, .hint { text-shadow: 0 0 .12em var(--bg), 0 0 .16em var(--bg); }
  .huge { font-weight: 900; font-stretch: 125%; letter-spacing: -.055em; line-height: .95; color: var(--text); white-space: nowrap; }
  /* Room for the flames under the line above. */
  .burning { margin-top: .26em; }
  .count { font-stretch: 112%; }
  .name { max-width: 100%; font-weight: 880; font-stretch: 116%; letter-spacing: -.045em; line-height: 1; color: var(--text); text-wrap: balance; overflow-wrap: anywhere; }
  .unit { font-size: clamp(26px, 5cqh, 48px); font-weight: 800; font-stretch: 116%; letter-spacing: -.03em; line-height: 1; color: var(--text); }
  .by { font-size: clamp(17px, 2.8cqh, 24px); font-weight: 640; line-height: 1.25; color: var(--text); }
  .fact { max-width: 34em; font-size: clamp(16px, 2.4cqh, 20px); font-weight: 560; line-height: 1.4; color: var(--text); text-wrap: balance; }
  .hint { max-width: 30em; font-size: 15px; font-weight: 540; color: var(--text); }

  /* Every world has its own way for words to arrive. */
  .kinetic { display: inline; }
  .mask { display: inline-block; overflow: clip; overflow-clip-margin: .16em; vertical-align: bottom; padding-block: .06em; margin-block: -.06em; }
  .mask > span { display: inline-block; animation: var(--enter, recap-rise) .72s var(--at) var(--out) backwards; }
  .in { animation: recap-rise .6s var(--at, .2s) var(--out) backwards; }
  .pop { animation: recap-pop .8s var(--at, .3s) var(--spring) backwards; }

  .round { position: relative; display: block; border-radius: 50%; overflow: hidden; }
  .round img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; }
  .big { width: min(34cqh, 42cqw); aspect-ratio: 1; box-shadow: 0 0 0 6px var(--accent), 0 24px 60px #0006; }
  .cover { width: min(34cqh, 46cqw); aspect-ratio: 1; border-radius: 18px; box-shadow: 0 24px 60px #0007; }
  .disc { width: min(38cqh, 50cqw); }
  .sleeve { width: min(32cqh, 40cqw); margin-right: min(9cqh, 11cqw); }
  .echo { display: grid; width: min(30cqh, 38cqw); aspect-ratio: 1; margin: min(9cqh, 11cqw) min(5cqh, 6cqw) 0 0; }
  .echo .cover { grid-area: 1 / 1; width: 100%; transform: translate(calc(var(--i) * 6.5%), calc(var(--i) * -3.4%)) rotate(calc(var(--i) * 3deg)) scale(calc(1 - var(--i) * .035)); animation: recap-echo .6s var(--at) var(--out) backwards; box-shadow: 0 8px 26px #0007; }
  .chart { display: flex; width: min(820px, 100%); height: min(30cqh, 250px); }
  .chart.short { width: min(560px, 100%); height: min(24cqh, 190px); }
  .dial { display: flex; width: min(46cqh, 78cqw); height: min(46cqh, 78cqw); }

  .slabs { display: grid; gap: .16em; width: min(860px, 100%); font-size: clamp(30px, min(8.6cqw, 11.5cqh), 92px); }
  .slabs li { justify-self: start; display: flex; align-items: center; justify-content: space-between; gap: .5em; box-sizing: border-box; width: calc(46% + 54% * var(--share)); max-width: 100%; padding: .12em .34em .16em; border-radius: .2em; background: var(--primary); color: var(--on-primary); animation: recap-slab .7s var(--at) var(--out) backwards; }
  .slabs li:nth-child(even) { justify-self: end; background: var(--accent); color: var(--on-accent); }
  .slabs b { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 860; font-stretch: 112%; letter-spacing: -.045em; line-height: 1.12; }
  .slabs span { flex: none; font-size: max(16px, .42em); font-weight: 760; }

  .chartlist { display: grid; gap: clamp(6px, 1.4cqh, 14px); width: min(700px, 100%); text-align: left; }
  .chartlist li { display: grid; grid-template-columns: 1.4em auto minmax(0, 1fr) auto; align-items: center; gap: 16px; padding: clamp(5px, 1cqh, 10px) 20px clamp(5px, 1cqh, 10px) 12px; border-radius: 18px; background: color-mix(in srgb, var(--bg) 84%, transparent); animation: recap-slab .6s var(--at) var(--out) backwards; --side: -.5; }
  .chartlist b { font-size: clamp(24px, 5cqh, 40px); font-weight: 900; font-stretch: 112%; letter-spacing: -.05em; line-height: 1; text-align: center; }
  .chartlist li > span { width: clamp(42px, 8.4cqh, 64px); aspect-ratio: 1; }
  .square { border-radius: 10px; overflow: hidden; }
  .chartlist strong { display: grid; font-size: clamp(17px, 2.9cqh, 23px); font-weight: 760; letter-spacing: -.02em; line-height: 1.2; overflow: hidden; }
  .chartlist strong, .chartlist em { text-overflow: ellipsis; overflow: hidden; white-space: nowrap; }
  .chartlist em { font-size: 15px; font-style: normal; font-weight: 540; letter-spacing: 0; }
  .chartlist small { font-size: 15px; font-weight: 640; }

  .calendar { display: grid; grid-template-columns: repeat(var(--many), minmax(0, 1fr)); gap: clamp(10px, 2.4cqh, 24px) 18px; width: min(900px, 100%); }
  .calendar li { display: grid; justify-items: center; gap: 2px; min-width: 0; animation: recap-rise .6s var(--at) var(--out) backwards; }
  .calendar span { width: min(15cqh, 80%); aspect-ratio: 1; margin-bottom: 6px; }
  .calendar small { font-size: 14px; font-weight: 560; }
  .calendar strong { max-width: 100%; font-size: 16px; font-weight: 740; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

  .gems { display: flex; flex-wrap: wrap; justify-content: center; gap: 22px 30px; max-width: 760px; }
  .gems li { display: grid; justify-items: center; width: 180px; }
  .gems strong { margin-top: 10px; font-size: 18px; font-weight: 760; }
  .gems small { font-size: 15px; font-weight: 560; }
  .mark { display: grid; place-items: center; width: min(26cqh, 210px); aspect-ratio: 1; color: var(--on-accent); background: var(--accent); clip-path: polygon(50% 0, 93.3% 25%, 93.3% 75%, 50% 100%, 6.7% 75%, 6.7% 25%); }
  .mark :global(svg) { width: 46%; height: 46%; }

  .leader { position: relative; display: grid; place-items: center; width: min(62cqh, 74cqw); aspect-ratio: 1; }
  .leader b { grid-area: 1 / 1; font-size: min(40cqh, 48cqw); font-weight: 900; font-stretch: 116%; line-height: 1; letter-spacing: -.05em; opacity: 0; animation: recap-digit 1s var(--at) var(--out) both; }
  .leader svg { position: absolute; inset: 0; transform: rotate(-90deg); }
  circle { fill: none; stroke: color-mix(in srgb, var(--text) 26%, transparent); stroke-width: 2.4; }
  .hand { stroke: var(--accent); stroke-width: 3.6; stroke-dasharray: 1; animation: recap-hand 1s linear 3 both; }

  .placed { position: relative; isolation: isolate; display: grid; grid-template-columns: auto minmax(0, 1fr); align-items: center; gap: clamp(20px, 5cqw, 64px); width: min(1080px, 100%); text-align: left; }
  .digit { position: absolute; z-index: -1; right: -2cqw; top: 50%; translate: 0 -52%; font-size: min(104cqh, 74cqw); font-weight: 900; font-stretch: 100%; line-height: .8; letter-spacing: -.08em; color: color-mix(in srgb, var(--primary) 46%, var(--bg)); animation: recap-drop .9s 60ms var(--out) backwards; }
  .shown { position: relative; width: min(44cqh, 36cqw); aspect-ratio: 1; border-radius: 22px; box-shadow: 0 30px 70px #0008; animation: recap-swing .9s .3s var(--spring) backwards; }
  .shown.round { border-radius: 50%; box-shadow: 0 0 0 6px var(--accent), 0 30px 70px #0008; }
  .first .shown:not(.round) { width: min(52cqh, 40cqw); border-radius: 50%; }
  .told { display: grid; gap: 10px; }
  .told .lead { font-size: clamp(18px, 3.4cqh, 28px); }

  .end { gap: clamp(10px, 2.2cqh, 20px); }
  .card { width: min(560px, 100%); box-sizing: border-box; padding: 20px 24px 22px; border-radius: 24px; text-align: left; color: var(--text); background: var(--bg); box-shadow: 0 0 0 2px color-mix(in srgb, var(--text) 16%, transparent), 0 30px 80px #0007; }
  .who { display: flex; align-items: center; gap: 14px; padding-bottom: 14px; border-bottom: 1px solid color-mix(in srgb, var(--text) 18%, transparent); }
  .who > span:not(.round) { display: grid; min-width: 0; }
  .who .round { width: 52px; height: 52px; flex: none; }
  .who strong { font-size: 21px; font-weight: 820; font-stretch: 112%; letter-spacing: -.03em; line-height: 1.15; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .who small { font-size: 14px; font-weight: 560; }
  .who .sum { flex: none; margin-left: auto; text-align: right; }
  .lists { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 24px; margin-top: 14px; }
  h2 { margin-bottom: 6px; font-size: 14px; font-stretch: 100%; font-weight: 640; letter-spacing: 0; }
  .lists ol { display: grid; gap: 3px; counter-reset: place; }
  .lists li { counter-increment: place; font-size: 16px; font-weight: 680; line-height: 1.35; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .lists li::before { content: counter(place); display: inline-block; width: 1.2em; font-weight: 820; color: color-mix(in oklab, var(--primary) 50%, var(--text)); }
  .doing { display: flex; flex-wrap: wrap; justify-content: center; gap: 8px; }
  .doing button { min-height: 46px; padding: 0 20px 0 16px; border-radius: 99px; font-size: 15px; font-weight: 700; color: var(--text); background: color-mix(in srgb, var(--bg) 80%, var(--text)); }
  .doing button:hover:enabled { color: var(--text); background: color-mix(in srgb, var(--bg) 64%, var(--text)); }
  .doing .main { color: var(--bg); background: var(--text); }
  .doing .main:hover:enabled { color: var(--bg); background: color-mix(in srgb, var(--text) 84%, var(--bg)); }
  .ways { font-size: 15px; font-weight: 560; color: var(--text); padding: 5px 14px; border-radius: 99px; background: color-mix(in srgb, var(--bg) 80%, transparent); }
  .ways button { display: inline; padding: 0; border-radius: 3px; font: inherit; font-weight: 740; color: inherit; text-decoration: underline; text-underline-offset: .18em; }
  .ways button:hover:enabled { background: none; color: inherit; text-decoration-thickness: 2px; }

  @keyframes -global-recap-rise { from { transform: translateY(105%); opacity: 0; } }
  @keyframes -global-recap-creep { from { transform: translateY(90%) rotate(9deg) skewX(-14deg); opacity: 0; } 60% { transform: translateY(-7%) rotate(-3deg); opacity: 1; } }
  @keyframes -global-recap-hang { from { transform: translateY(-110%) rotate(-7deg); opacity: 0; } 55% { transform: translateY(6%) rotate(3deg); opacity: 1; } }
  @keyframes -global-recap-swell { from { transform: scale(.3); opacity: 0; } 60% { transform: scale(1.09); opacity: 1; } }
  @keyframes -global-recap-lean { from { transform: translateX(-46%) skewX(22deg); opacity: 0; } }
  @keyframes -global-recap-open { from { transform: translateY(70%) scaleY(.2); opacity: 0; } }
  @keyframes recap-pop { from { transform: scale(.55); opacity: 0; } }
  @keyframes recap-echo { from { transform: scale(.7); opacity: 0; } }
  @keyframes recap-slab { from { transform: translateX(calc(var(--side) * 60%)); opacity: 0; } }
  @keyframes recap-digit { 0% { transform: scale(1.7); opacity: 0; } 22%, 76% { transform: none; opacity: 1; } 100% { transform: scale(.7); opacity: 0; } }
  @keyframes recap-hand { from { stroke-dashoffset: 1; } to { stroke-dashoffset: 0; } }
  @keyframes recap-drop { from { transform: translateY(-34%) scale(1.25); opacity: 0; } }
  @keyframes recap-swing { from { transform: translateX(-60%) rotate(-16deg) scale(.8); opacity: 0; } }

  @container (max-width: 640px) {
    .placed { grid-template-columns: minmax(0, 1fr); justify-items: center; text-align: center; gap: 22px; }
    .place { padding-bottom: max(var(--under, 0px), 84px); }
    .shown, .first .shown:not(.round) { width: min(32cqh, 58cqw); }
    .told { justify-items: center; }
    .digit { right: 50%; top: 50%; translate: 54% -50%; font-size: min(92cqh, 128cqw); }
    .gems li { width: 128px; }
    .gems { gap: 14px; }
    .calendar { grid-template-columns: repeat(4, minmax(0, 1fr)); }
    .chartlist li { gap: 11px; padding-right: 14px; }
    .card { padding: 16px 18px; }
    .lists { gap: 16px; }
    .lists li { font-size: 15px; }
  }
  @container (max-height: 560px) {
    .scene { padding-top: 58px; gap: 8px; }
    .scene:not(.place) { padding-bottom: calc(var(--under, 40px) - 18px); }
    .dial { width: min(36cqh, 70cqw); height: min(36cqh, 70cqw); }
    .lists li:nth-child(n + 4) { display: none; }
  }
  @media(prefers-reduced-motion: reduce) { .scene :global(*) { animation-delay: 0s !important; } .leader b:not(:nth-of-type(3)) { display: none; } .leader b { opacity: 1; animation: none; } }
</style>
