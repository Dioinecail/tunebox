<script lang="ts">
  import { commands } from "../bindings";
  import { songs } from "../play";
  import { plain, running, size, soulseek, speed, title, type Download } from "../soulseek";
  import Tray from "./Tray.svelte";
  import TrayItem from "./TrayItem.svelte";

  const stages = { Waiting: "waiting", Queued: "waiting", Active: "active", Done: "done", Failed: "failed" } as const;
  let all = $derived($soulseek?.downloads ?? []);
  let active = $derived(running($soulseek));
  let failed = $derived(all.filter(d => d.state === "Failed"));
  let done = $derived(all.filter(d => d.state === "Done").length);
  let rate = $derived(all.reduce((sum, d) => sum + (d.speed ?? 0), 0));
  let part = $derived.by(() => {
    const counted = all.filter(d => d.state !== "Failed");
    const total = counted.reduce((sum, d) => sum + (d.size ?? 0), 0);
    return total ? counted.reduce((sum, d) => sum + (d.done ?? 0), 0) / total : 0;
  });
  // Songs of one album from one person belong together.
  let albums = $derived.by(() => {
    const groups = new Map<string, Download[]>();
    for (const d of all) {
      const key = `${d.user}\n${d.path.slice(0, -d.name.length)}`;
      const group = groups.get(key);
      if (group) group.push(d); else groups.set(key, [d]);
    }
    // What still happens is more interesting than what is over.
    const rank = (group: Download[]) => group.some(d => d.state === "Active") ? 0 : group.some(d => d.state === "Waiting" || d.state === "Queued") ? 1 : group.some(d => d.state === "Failed") ? 2 : 3;
    return [...groups.values()].sort((a, b) => rank(a) - rank(b));
  });

  function about(item: Download) {
    switch (item.state) {
      case "Waiting": return $soulseek?.connection === "Online" ? "Starting" : "Waits until you’re signed in";
      case "Queued": return item.place ? `Number ${item.place} in line` : "Waiting for their turn";
      case "Active": return `${size(item.done)} of ${size(item.size)}${item.speed ? ` · ${speed(item.speed)}` : ""}`;
      case "Done": return "In your library";
      case "Failed": return item.reason ? `Didn’t work: ${item.reason}` : "Didn’t work. They may be offline.";
    }
  }
</script>

{#if all.length}
  <Tray label="Soulseek downloads" {part} busy={!!active}
    title={active ? `Getting ${songs(active)}` : failed.length ? `${songs(failed.length)} didn’t work` : `${songs(done)} downloaded`}
    note={rate ? speed(rate) : active ? "Waiting for others" : ""}>
    {#snippet actions()}
      {#if failed.length}<button onclick={() => commands.soulseekRetry(failed.map(d => d.id))}>Try {failed.length === 1 ? "it" : `${failed.length}`} again</button>{/if}
      {#if done}<button onclick={() => commands.soulseekClearFinished()}>Clear finished</button>{/if}
    {/snippet}
    {#each albums as album (album[0].id)}
      <div class="album">
        <div class="head"><strong>{title(album[0].album)}</strong><small>from {album[0].user}</small>
          {#if album.some(d => d.state !== "Done")}<button onclick={() => commands.soulseekCancel(album.filter(d => d.state !== "Done").map(d => d.id))}>Cancel</button>{/if}
        </div>
        {#each album as item (item.id)}
          <TrayItem name={plain(item.name)} hint={item.name} note={about(item)} stage={stages[item.state]} part={(item.done ?? 0) / Math.max(1, item.size ?? 1)}
            retry={() => commands.soulseekRetry([item.id])} cancel={() => commands.soulseekCancel([item.id])} />
        {/each}
      </div>
    {/each}
  </Tray>
{/if}

<style>
  .album { margin-bottom: 12px; }
  .head { display: flex; align-items: baseline; gap: 9px; min-height: 34px; }
  .head strong, small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .head strong { font-weight: 660; }
  small { font-size: 13px; color: var(--muted); }
  .head button { margin-left: auto; padding: 5px 10px; }
</style>
