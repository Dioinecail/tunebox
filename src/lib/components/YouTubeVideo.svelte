<script lang="ts">
  import { time } from "../play";
  import { source, videoPicture } from "../previews";
  import { download, type Job, type Video } from "../youtube";
  import Icon from "./Icon.svelte";

  let { video, jobs, wanted }: { video: Video; /** Its downloads in the chosen kinds. */ jobs: Job[]; wanted: boolean } = $props();
  let picture = $state("");
  let part = $derived(jobs.length ? jobs.reduce((sum, job) => sum + job.percent, 0) / jobs.length : 0);
  let busy = $derived(jobs.some(job => job.stage !== "Done" && job.stage !== "Failed"));
  let label = $derived(video.live ? "It’s live, or hasn’t started" : wanted ? "Download" : busy ? "Downloading" : "Already in your downloads");

  /** Lists can hold hundreds, so a picture is only fetched once it’s near. */
  function near(node: HTMLElement) {
    const watch = new IntersectionObserver(([entry]) => {
      if (!entry.isIntersecting) return;
      watch.disconnect();
      videoPicture(video.id).then(found => picture = source(found), () => { /* It goes without. */ });
    }, { rootMargin: "200px" });
    watch.observe(node);
    return { destroy: () => watch.disconnect() };
  }
</script>

<div class="video">
  <span class="picture" use:near>
    {#if picture}<img src={picture} alt="" />{:else}<Icon name="play" />{/if}
    {#if video.live}<b class="live">Live</b>{:else if video.seconds}<b>{time(video.seconds * 1000)}</b>{/if}
  </span>
  <span class="text"><strong title={video.title}>{video.title}</strong><small>{video.by}</small></span>
  {#if busy}<small class="percent">{Math.round(part)}%</small>{/if}
  <button disabled={!wanted} title={label} aria-label="{label}: {video.title}" onclick={() => download([video])}><Icon name={busy ? "hourglass" : wanted || video.live ? "import" : "check"} /></button>
</div>

<style>
  .video { display: flex; align-items: center; gap: 14px; padding: 7px 6px 7px 4px; border-bottom: 1px solid var(--line); border-radius: 14px; transition: background-color .18s; }
  .video:hover { background: color-mix(in oklab, var(--raised) 55%, transparent); }
  .picture { position: relative; display: grid; place-items: center; flex: none; width: 112px; aspect-ratio: 16 / 9; overflow: hidden; border-radius: 10px; background: var(--raised); color: var(--faint); }
  img { width: 100%; height: 100%; object-fit: cover; }
  b { position: absolute; right: 5px; bottom: 5px; padding: 1px 5px; border-radius: 5px; background: #000c; color: #fff; font-size: 11px; font-weight: 640; font-variant-numeric: tabular-nums; }
  .live { background: #d5203b; }
  .text { flex: 1; min-width: 0; }
  strong { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; font-size: 15px; font-weight: 640; line-height: 1.35; color: var(--text); }
  small { font-size: 13px; color: var(--muted); }
  .text small { display: block; margin-top: 2px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .percent { font-variant-numeric: tabular-nums; }
  button { flex: none; padding: 10px; border-radius: 50%; color: var(--text); background: var(--raised); }
  button:hover:enabled { color: var(--on-primary); background: var(--primary); }
  button:disabled { background: none; }
  @container (max-width: 480px) { .picture { width: 84px; } .video { gap: 10px; } strong { font-size: 14px; } }
</style>
