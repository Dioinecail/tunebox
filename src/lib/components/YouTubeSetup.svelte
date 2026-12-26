<script lang="ts">
  import { commands, type YouTubeNeed } from "../bindings";
  import { parts, problems, setUp, youtube } from "../youtube";
  import Icon from "./Icon.svelte";
  import YouTubeProgress from "./YouTubeProgress.svelte";

  let { missing }: { missing: YouTubeNeed[] } = $props();
  let total = $derived(missing.reduce((sum, need) => sum + need.megabytes, 0));
  let looking = $state(false);
  async function check() {
    looking = true;
    try { await commands.youtubeCheck(); }
    catch { /* The list stays as it is. */ }
    finally { looking = false; }
  }
</script>

<div class="door">
  <section>
    <h2>Set up YouTube downloads</h2>
    <p>Soulgem gets songs and videos from YouTube with yt-dlp, a free program. {missing.length === 1 ? "Only this is missing" : "These are missing"} on your computer:</p>
    <ul class="parts">
      {#each missing as need (need.part)}<li><span><strong>{parts[need.part].name}</strong>{parts[need.part].about}</span><small>{need.megabytes} MB</small></li>{/each}
    </ul>
    {#if $youtube.setup}<YouTubeProgress setup={$youtube.setup} />
    {:else}
      {#if $youtube.setup_problem}<p class="problem" role="alert">That didn’t work. {problems[$youtube.setup_problem]}</p>{/if}
      <div class="do">
        {#if $youtube.automatic}<button class="primary" onclick={() => setUp(false)}>Download and install, {total} MB</button>
        {:else}<p>Soulgem can’t install them on this computer. Get them from their own websites, then look again.</p>{/if}
        <button disabled={looking} onclick={check}>{looking ? "Looking…" : "I have them. Look again"}</button>
      </div>
    {/if}
  </section>
  <ul class="facts">
    <li><Icon name="web" /><span><strong>Straight from their makers</strong>They come from each project’s own page on GitHub, and are only used if their checksum is right.</span></li>
    <li><Icon name="lock" /><span><strong>Only for Soulgem</strong>They go into Soulgem’s own folder. Nothing else on your computer changes.</span></li>
    <li><Icon name="person" /><span><strong>No account needed</strong>YouTube sees your searches and downloads the way it sees any visitor who isn’t signed in.</span></li>
    <li><Icon name="heart" /><span><strong>Only what you’re allowed to</strong>Download your own videos, free music, or what its owner agrees to.</span></li>
  </ul>
</div>

<style>
  .door { display: grid; grid-template-columns: minmax(280px, 430px) minmax(240px, 400px); gap: 28px 56px; align-content: center; justify-content: center; flex: 1; min-height: 0; overflow: auto; padding: 12px 4px 28px; }
  section { display: grid; gap: 14px; align-content: center; }
  p { margin: 0; font-size: 14px; }
  ul { margin: 0; padding: 0; list-style: none; }
  .parts li { display: flex; align-items: center; justify-content: space-between; gap: 16px; padding: 10px 2px; border-top: 1px solid var(--line); font-size: 13px; color: var(--muted); }
  .parts li:last-child { border-bottom: 1px solid var(--line); }
  small { flex: none; font-size: 13px; color: var(--muted); font-variant-numeric: tabular-nums; }
  strong { display: block; font-size: 14px; font-weight: 640; color: var(--text); }
  .do { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; }
  .do button:not(.primary) { color: var(--link); }
  .problem { color: var(--warn); }
  .facts { display: grid; gap: 18px; align-content: center; padding: 26px 28px; border-radius: 22px; background: linear-gradient(var(--panel)); border: 1px solid var(--line); }
  .facts li { display: flex; gap: 14px; font-size: 13px; line-height: 1.5; color: var(--muted); }
  .facts :global(svg) { flex: none; margin-top: 1px; color: var(--text); }
  @media(max-width: 980px) { .door { grid-template-columns: minmax(0, 460px); align-content: start; } }
</style>
