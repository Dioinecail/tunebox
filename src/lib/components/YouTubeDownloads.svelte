<script lang="ts">
  import { commands } from "../bindings";
  import { warn } from "../desk";
  import { speed } from "../soulseek";
  import { going, isVideo, left, over, problems, tags, youtube, type Job } from "../youtube";
  import Icon from "./Icon.svelte";
  import Tray from "./Tray.svelte";
  import TrayItem from "./TrayItem.svelte";

  const count = (n: number) => `${n.toLocaleString()} ${n === 1 ? "download" : "downloads"}`;
  const stages = { Waiting: "waiting", Preparing: "waiting", Downloading: "active", Finishing: "active", Done: "done", Failed: "failed" } as const;
  let all = $derived($youtube?.jobs ?? []);
  let active = $derived(going($youtube));
  let failed = $derived(all.filter(job => job.stage === "Failed"));
  let rate = $derived(all.reduce((sum, job) => sum + (job.speed ?? 0), 0));
  let part = $derived.by(() => {
    const counted = all.filter(job => job.stage !== "Failed");
    return counted.length ? counted.reduce((sum, job) => sum + job.percent, 0) / counted.length / 100 : 0;
  });
  // What still happens is more interesting than what is over.
  const rank = { active: 0, waiting: 1, failed: 2, done: 3 };
  let sorted = $derived([...all].sort((a, b) => rank[stages[a.stage]] - rank[stages[b.stage]]));

  function about(job: Job) {
    switch (job.stage) {
      case "Waiting": return "Waits for its turn";
      case "Preparing": return "Getting ready";
      case "Downloading": return [`${job.percent}%`, job.speed && speed(job.speed), left(job.seconds_left)].filter(Boolean).join(" · ");
      case "Finishing": return "Almost done";
      case "Done": return isVideo(job.format) ? "In your videos" : "In your library";
      case "Failed": return problems[job.problem ?? "Failed"];
    }
  }
  async function show(job: Job, folder: boolean) {
    if (!await commands.youtubeOpen(job.id, folder).catch(() => false)) warn("This file isn’t there any more.");
  }
</script>

{#if all.length}
  <Tray label="YouTube downloads" {part} busy={!!active} note={rate ? speed(rate) : ""}
    title={active ? `Getting ${count(active)}` : failed.length ? `${count(failed.length)} didn’t work` : `${count(all.length)} finished`}>
    {#snippet actions()}
      {#if active > 1}<button onclick={() => commands.youtubeClear(true)}>Cancel all</button>
      {:else if failed.length}<button onclick={() => failed.forEach(job => commands.youtubeRetry(job.id))}>Try {failed.length === 1 ? "it" : failed.length} again</button>{/if}
      {#if all.some(over)}<button onclick={() => commands.youtubeClear(false)}>Clear finished</button>{/if}
    {/snippet}
    {#each sorted as job (job.id)}
      <TrayItem name={job.title} tag={tags[job.format]} note={about(job)} stage={stages[job.stage]} part={job.percent / 100}
        retry={() => commands.youtubeRetry(job.id)} cancel={() => commands.youtubeRemove(job.id)}>
        {#snippet finished()}
          {#if isVideo(job.format)}<button title="Watch" aria-label="Watch {job.title}" onclick={() => show(job, false)}><Icon name="play" /></button>{/if}
          <button title="Show in its folder" aria-label="Show {job.title} in its folder" onclick={() => show(job, true)}><Icon name="folder" /></button>
        {/snippet}
      </TrayItem>
    {/each}
  </Tray>
{/if}
