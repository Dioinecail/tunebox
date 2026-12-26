<script lang="ts">
  import { onMount } from "svelte";
  import { commands } from "../bindings";
  import { age, download, find, formats, kind, kinds, look, problems, sight, sights, sound, sounds, stopFinding, update, youtube, type Job, type Video } from "../youtube";
  import Icon from "./Icon.svelte";
  import SlidingTabs from "./SlidingTabs.svelte";
  import YouTubeDownloads from "./YouTubeDownloads.svelte";
  import YouTubeOptions from "./YouTubeOptions.svelte";
  import YouTubeProgress from "./YouTubeProgress.svelte";
  import YouTubeSetup from "./YouTubeSetup.svelte";
  import YouTubeVideo from "./YouTubeVideo.svelte";

  const STEP = 60;
  /** YouTube changes so often that a yt-dlp gets old quickly. */
  const OLD = 100;
  let text = $state($look.text);
  let shown = $state(STEP);
  let options = $state(false);
  let lost = $state(false);

  let installed = $derived($youtube?.installed);
  let videos = $derived($look.found?.videos ?? []);
  let old = $derived(age(installed?.version) > OLD);
  let taken = $derived(new Map(($youtube?.jobs ?? []).map(job => [`${job.video} ${job.format}`, job])));
  const jobs = (video: Video) => $formats.map(format => taken.get(`${video.id} ${format}`)).filter((job): job is Job => !!job);
  /** Whether a click would get something new. */
  const wanted = (video: Video) => !video.live && $formats.some(format => {
    const job = taken.get(`${video.id} ${format}`);
    return !job || job.stage === "Failed";
  });
  let rest = $derived($look.found?.list ? videos.filter(wanted) : []);
  /** Nothing of this list was downloaded yet. */
  let fresh = $derived(rest.length === videos.filter(video => !video.live).length);

  function search() {
    if (!text.trim()) return;
    shown = STEP;
    void find(text);
  }
  onMount(() => { if (!$youtube?.installed) commands.youtubeCheck().catch(() => lost = true); });
</script>

{#if !installed}<p class="wait">{lost ? "Couldn’t look for yt-dlp. Restart Soulgem and try again." : "Looking for yt-dlp…"}</p>
{:else if installed.missing.length}<YouTubeSetup missing={installed.missing} />
{:else}
  {#if $youtube.setup}<div class="banner"><YouTubeProgress setup={$youtube.setup} updating /></div>
  {:else if $youtube.setup_problem}<p class="banner" role="status">yt-dlp wasn’t updated. {problems[$youtube.setup_problem]} <button onclick={update}>Try again</button></p>
  {:else if old}<p class="banner" role="status">Your yt-dlp is {Math.round(age(installed.version) / 30)} months old. YouTube changes often, so a newer one works better. <button onclick={update}>{installed.own ? "Update it" : "Get the newest"}</button></p>{/if}
  <form onsubmit={e => { e.preventDefault(); search(); }}>
    <div class="ask"><Icon name="search" /><input type="search" bind:value={text} placeholder="Search YouTube, or paste a link" aria-label="Search YouTube, or paste a link" maxlength="400" spellcheck="false" />
      {#if $look.busy && text === $look.text}<button type="button" onclick={stopFinding}>Stop</button>{:else}<button class="primary" disabled={!text.trim()}>Search</button>{/if}
    </div>
    <button type="button" class="gear" title="YouTube settings" aria-label="YouTube settings" onclick={() => options = true}><Icon name="settings" /></button>
  </form>

  {#if $look.busy || $look.found || $look.problem}
    <div class="tools">
      <SlidingTabs tabs={kinds} bind:value={$kind} label="What to download" />
      {#if $kind !== "video"}<select bind:value={$sound} aria-label="Sound">{#each sounds as [key, name]}<option value={key}>{name}</option>{/each}</select>{/if}
      {#if $kind !== "audio"}<select bind:value={$sight} aria-label="Picture">{#each sights as [key, name]}<option value={key}>{name}</option>{/each}</select>{/if}
      <small role="status">{#if $look.busy}<span class="dot"></span>Searching{:else if videos.length}{videos.length.toLocaleString()} {videos.length === 1 ? "video" : "videos"}{/if}</small>
    </div>
    <!-- svelte-ignore a11y_no_noninteractive_tabindex (Keyboard users need to scroll the results.) -->
    <div class="results" role="region" aria-label="Results" tabindex="0">
      {#if $look.busy}<p>Asking YouTube…</p>
      {:else if $look.problem}
        <p>{problems[$look.problem]}</p>
        {#if $look.problem === "Changed"}<button class="help" onclick={update}>{installed.own ? "Update yt-dlp" : "Get the newest yt-dlp"}</button>
        {:else if $look.problem === "Setup"}<button class="help" onclick={() => commands.youtubeCheck()}>Look for it again</button>
        {:else}<button class="help" onclick={() => find($look.text)}>Try again</button>{/if}
      {:else if !videos.length}<p>YouTube found nothing. Try other words.</p>
      {:else}
        {#if $look.found?.list}
          <div class="list">
            <span><strong title={$look.found.list}>{$look.found.list}</strong>{#if $look.found.cropped}<small>Only the first {videos.length} are shown.</small>{/if}</span>
            <button class="all" disabled={!rest.length} onclick={() => download(rest)}><Icon name={rest.length ? "import" : "check"} />{rest.length ? `Download ${fresh ? "all" : "the other"} ${rest.length}` : "All in your downloads"}</button>
          </div>
        {/if}
        {#each videos.slice(0, shown) as video, i (`${video.id} ${i}`)}
          <YouTubeVideo {video} jobs={jobs(video)} wanted={wanted(video)} />
        {/each}
        {#if videos.length > shown}<button class="rest" onclick={() => shown += STEP}>Show more</button>{/if}
      {/if}
    </div>
  {:else}
    <div class="start">
      <h2>What do you want to hear or watch?</h2>
      <p>Search YouTube, or paste the link of a video, playlist, album or channel. Songs land in your library by themselves, with their cover, title and artist.</p>
      <p>Only download what you’re allowed to: your own videos, free music, or what its owner agrees to.</p>
    </div>
  {/if}
  <YouTubeDownloads />
{/if}
{#if options}<YouTubeOptions closed={() => options = false} />{/if}

<style>
  p { margin: 0; }
  .wait { padding: 24px 4px; }
  form { display: flex; align-items: center; gap: 8px; margin-top: 18px; }
  .ask { position: relative; display: flex; align-items: center; flex: 1; min-width: 0; }
  .ask > :global(svg) { position: absolute; left: 17px; color: var(--muted); pointer-events: none; }
  .ask input { width: 100%; padding: 15px 112px 15px 46px; border-radius: 99px; font-size: 16px; }
  .ask input::-webkit-search-cancel-button { display: none; }
  .ask button { position: absolute; right: 6px; }
  .ask button:not(.primary) { border-radius: 99px; padding: 11px 20px; background: var(--raised); color: var(--text); }
  .gear { padding: 13px; border-radius: 50%; }
  .tools { display: flex; align-items: center; flex-wrap: wrap; gap: 8px 10px; margin: 14px 0 8px; }
  .tools small { display: flex; align-items: center; gap: 9px; margin-left: auto; }
  small { font-size: 13px; color: var(--muted); font-variant-numeric: tabular-nums; }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: var(--live); animation: dot 1s ease-in-out infinite alternate; }
  @keyframes dot { to { opacity: .25; } }
  @media(prefers-reduced-motion: reduce) { .dot { animation: none; } }
  .results { flex: 1; min-height: 0; overflow: auto; margin: 0 -8px; padding: 0 8px 16px; container-type: inline-size; }
  .results > p { padding: 14px 4px 8px; }
  .help { color: var(--link); padding-inline: 4px; }
  .list { display: flex; align-items: center; justify-content: space-between; gap: 6px 16px; padding: 8px 6px 10px 4px; border-bottom: 1px solid var(--line); }
  .list span { flex: 1; min-width: 0; }
  .list strong { display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 17px; font-stretch: 116%; font-weight: 720; letter-spacing: -.01em; color: var(--text); }
  .all { flex: none; border-radius: 99px; padding: 10px 18px; background: var(--raised); color: var(--text); }
  .all:hover:enabled { background: var(--primary); color: var(--on-primary); }
  .rest { display: flex; margin: 12px auto 0; color: var(--link); }
  @container (max-width: 480px) { .list { flex-wrap: wrap; } .list span { flex-basis: 100%; } .list strong { white-space: normal; } }
  .start { flex: 1; min-height: 0; overflow: auto; padding: 44px 4px 24px; }
  .start p { margin: 10px 0 0; max-width: 560px; }
  .banner { margin: 14px 0 -4px; font-size: 14px; }
  p.banner { color: var(--warn); }
  .banner button { color: var(--link); padding: 4px 8px; }
</style>
