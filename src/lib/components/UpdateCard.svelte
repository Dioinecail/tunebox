<script lang="ts">
  import { fly, slide } from "svelte/transition";
  import { commands } from "../bindings";
  import { still } from "../motion";
  import { asking, news, notNow, openPage, problems, updates } from "../updates";
  import { going, youtube } from "../youtube";
  import Gem from "./Gem.svelte";
  import Icon from "./Icon.svelte";

  let open = $state(false);
  let restarting = $state(false);
  let next = $derived($updates?.next);
  let stage = $derived($updates?.stage);
  let parts = $derived(news(next?.notes ?? ""));
  /** Soulseek’s downloads go on after a restart, but these start over. */
  let loading = $derived(going($youtube));
  // Still here with a reason: the new version couldn’t be started.
  $effect(() => { if ($updates?.problem) restarting = false; });

  function restart() {
    restarting = true;
    commands.restartToUpdate().catch(() => restarting = false);
  }
</script>

{#if $asking && $updates && next}
  <div class="space">
    <div class="card" role="region" aria-label="Soulgem update" transition:fly={{ y: 24, duration: $still ? 0 : 320 }}>
      <button class="close" aria-label="Not now" title="Not now" onclick={() => notNow($updates)}><Icon name="close" /></button>
      <header><Gem size={38} />
        <div aria-live="polite">
          {#if stage === "Ready"}<h2>Soulgem {next.version} is ready</h2><p>Restart now? {loading ? `That stops ${loading === 1 ? "a download" : `${loading} downloads`} from YouTube.` : "Your queue and your place in the song are kept."}</p>
          {:else if stage === "Fetching"}<h2>Getting Soulgem {next.version}</h2><p>You can go on listening.</p>
          {:else}<h2>Soulgem {next.version} is out</h2><p>You have {$updates.version}. {next.installs ? "Do you want to update?" : "Get it from the web page."}</p>{/if}
        </div>
      </header>
      {#if stage === "Fetching"}
        <div class="bar" role="progressbar" aria-label="Download" aria-valuenow={$updates.percent}><i style:transform="scaleX({$updates.percent / 100})"></i></div>
      {/if}
      {#if $updates.problem}<p class="problem" role="alert">{problems[$updates.problem]}</p>{/if}
      {#if parts.length}
        <button class="more" aria-expanded={open} onclick={() => open = !open}><span class:open><Icon name="right" /></span>What’s new</button>
        {#if open}
          <!-- svelte-ignore a11y_no_noninteractive_tabindex (Keyboard users need to scroll this.) -->
          <div class="news" role="region" aria-label="What’s new" tabindex="0" transition:slide={{ duration: $still ? 0 : 220 }}>
            {#each parts as part, i}{#if i || !/^what/i.test(part.title)}<h3>{part.title}</h3>{/if}<ul>{#each part.items as item}<li>{item}</li>{/each}</ul>{/each}
          </div>
        {/if}
      {/if}
      <footer>
        {#if stage === "Ready"}
          <small>Otherwise it updates when you close Soulgem.</small>
          <button onclick={() => notNow($updates)}>Later</button>
          <button class="primary" disabled={restarting} onclick={restart}>{restarting ? "Restarting…" : "Restart now"}</button>
        {:else if stage === "Fetching"}
          <small>{$updates.percent}% of {next.megabytes} MB</small>
          <button onclick={() => commands.stopUpdate()}>Cancel</button>
        {:else}
          {#if next.installs}<small>{next.megabytes} MB</small>{/if}
          <button onclick={() => notNow($updates)}>Later</button>
          {#if next.installs}<button class="primary" onclick={() => commands.fetchUpdate()}>{$updates.problem ? "Try again" : "Update"}</button>
          {:else}<button class="primary" onclick={openPage}>Open the web page</button>{/if}
        {/if}
      </footer>
      {#if $updates.problem === "Install" && next.installs}<button class="page" onclick={openPage}>Open the web page</button>{/if}
    </div>
  </div>
{/if}

<style>
  .space { grid-area: main; z-index: 6; display: grid; align-items: end; justify-items: end; min-height: 0; box-sizing: border-box; padding: 16px; pointer-events: none; }
  .card { position: relative; pointer-events: auto; display: flex; flex-direction: column; width: min(380px, 100%); max-height: 100%; box-sizing: border-box; padding: 20px; border: 1px solid var(--line); border-radius: 22px; background: linear-gradient(var(--panel)); box-shadow: 0 24px 70px var(--shadow); }
  header { display: flex; align-items: center; gap: 15px; padding-right: 26px; }
  header > :global(svg) { flex: none; }
  h2 { font-size: 18px; }
  p { margin: 5px 0 0; font-size: 14px; }
  .close { position: absolute; top: 10px; right: 10px; padding: 8px; border-radius: 50%; }
  .bar { height: 5px; margin-top: 18px; border-radius: 9px; overflow: hidden; background: color-mix(in oklab, var(--bg) 78%, var(--text)); flex: none; }
  .bar i { display: block; height: 100%; border-radius: inherit; background: var(--glow); transform-origin: 0 0; transition: transform .3s linear; }
  .problem { margin-top: 14px; color: var(--warn); }
  .more { align-self: start; margin: 12px 0 0 -8px; padding: 6px 12px 6px 6px; gap: 5px; }
  .more span { display: flex; transition: transform .22s var(--out); }
  .more .open { transform: rotate(90deg); }
  .news { min-height: 0; max-height: 220px; overflow: auto; margin-top: 4px; padding-right: 8px; font-size: 14px; }
  h3 { margin: 10px 0 6px; font-size: 14px; }
  ul { margin: 0; padding-left: 18px; color: var(--muted); line-height: 1.5; }
  li { margin-bottom: 6px; }
  li::marker { color: var(--accent); }
  footer { display: flex; align-items: center; justify-content: end; gap: 6px; margin-top: 16px; flex: none; }
  small { margin-right: auto; font-size: 13px; line-height: 1.35; color: var(--muted); font-variant-numeric: tabular-nums; }
  .primary { flex: none; }
  @media(max-width: 640px) { footer { flex-wrap: wrap; } small { flex: 1 0 100%; } }
  .page { align-self: end; margin-top: 6px; color: var(--link); }
</style>
