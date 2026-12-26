<script lang="ts">
  import { commands } from "../bindings";
  import { problems, update, youtube } from "../youtube";
  import DownloadFolder from "./DownloadFolder.svelte";
  import Sheet from "./Sheet.svelte";
  import YouTubeProgress from "./YouTubeProgress.svelte";

  let { closed }: { closed: () => void } = $props();
  let installed = $derived($youtube?.installed);
  let news = $state("");
  async function renew() {
    const before = installed?.version;
    news = "";
    // Cancelled or failed, so nothing is known about the newest one.
    if (!await update()) return;
    const now = (await commands.youtubeState()).installed?.version;
    news = now === before ? "This is the newest one." : "Updated.";
  }
</script>

<Sheet {closed} width={600} title="YouTube settings">
  <section>
    <h3>Songs go to</h3>
    <DownloadFolder />
  </section>
  <section>
    <h3>Videos go to</h3>
    <DownloadFolder video />
  </section>
  <section>
    <h3>yt-dlp</h3>
    <p>YouTube changes often. If searches or downloads stop working, a newer yt-dlp usually helps.</p>
    {#if $youtube?.setup}<YouTubeProgress setup={$youtube.setup} updating />
    {:else}
      <div class="version"><span>Version <strong>{installed?.version ?? "unknown"}</strong>{installed?.own ? "" : ", which you installed yourself"}</span>
        {#if $youtube?.automatic}<button onclick={renew}>{installed?.own ? "Update yt-dlp" : "Get the newest for Soulgem"}</button>{/if}
      </div>
      {#if $youtube?.setup_problem}<p class="problem" role="alert">That didn’t work. {problems[$youtube.setup_problem]}</p>{:else if news}<p role="status">{news}</p>{/if}
    {/if}
  </section>
</Sheet>

<style>
  section { padding: 16px 0 6px; border-top: 1px solid var(--line); }
  section:first-child { border-top: 0; padding-top: 4px; }
  h3 { font-size: 16px; margin-bottom: 8px; }
  p { margin: 0 0 10px; font-size: 14px; }
  .version { display: flex; align-items: center; justify-content: space-between; gap: 12px; font-size: 14px; color: var(--muted); }
  .version strong { color: var(--text); }
  .version button { flex: none; color: var(--link); }
  .problem { color: var(--warn); }
</style>
