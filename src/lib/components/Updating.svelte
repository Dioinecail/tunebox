<script lang="ts">
  import { onMount } from "svelte";
  import { commands, type UpdateWay } from "../bindings";
  import { askAgain, problems, updates, ways } from "../updates";
  import Icon from "./Icon.svelte";
  import SlidingTabs from "./SlidingTabs.svelte";

  let { show }: { /** Close the settings, so that the listener sees the question. */ show: () => void } = $props();
  let error = $state("");
  // “You have the newest version” should only follow a click, not greet everyone.
  let asked = $state(false);
  let way = $derived($updates?.way ?? "Ask");
  onMount(() => { if (!$updates) error = "Updates don’t work right now."; });

  async function choose(next: UpdateWay) {
    if (next === way) return;
    error = "";
    try { await commands.setUpdateWay(next); }
    catch { error = "Couldn’t save this setting."; }
  }
  async function look() {
    error = "";
    asked = true;
    askAgain();
    try { await commands.lookForUpdate(); }
    catch { error = "Couldn’t look for updates."; }
  }
  const day = new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short" });
</script>

<section>
  <h2>Updates</h2>
  <SlidingTabs tabs={ways} bind:value={() => way, next => void choose(next)} label="Updates" />
  <p>{way === "Auto" ? "Soulgem looks for a new version when it starts and once a day, downloads it quietly, and asks before it restarts."
    : way === "Ask" ? "Soulgem looks for a new version when it starts and once a day, and asks before it downloads anything."
    : "Soulgem only looks when you press the button."} Nothing about you or your library is sent.</p>
  <div class="row">
    <span role="status"><strong>Soulgem {$updates?.version}</strong>
      <small class:warn={error || $updates?.problem}>{error ? error
        : $updates?.looking ? "Looking…"
        : $updates?.stage === "Fetching" ? `Getting ${$updates.next?.version}, ${$updates.percent}%`
        : $updates?.stage === "Ready" ? `${$updates.next?.version} is ready to install.`
        : $updates?.problem ? problems[$updates.problem]
        : $updates?.stage === "Found" ? `${$updates.next?.version} is out.`
        : asked && $updates?.looked ? "This is the newest version."
        : $updates?.looked ? `Last looked ${day.format($updates.looked * 1000)}` : ""}</small></span>
    {#if $updates && $updates.stage !== "Nothing"}
      <button class="primary" onclick={() => { askAgain(); show(); }}>{$updates.stage === "Ready" ? "Restart…" : $updates.stage === "Found" ? "Update…" : "Show"}</button>
    {:else}
      <button disabled={!$updates || $updates.looking} onclick={look}><Icon name="refresh" />Look now</button>
    {/if}
  </div>
</section>

<style>
  section { display: grid; gap: 14px; margin-top: 26px; padding-top: 22px; border-top: 1px solid var(--line); font-size: 14px; }
  p { margin: 0; }
  .row { display: flex; align-items: center; justify-content: space-between; gap: 14px; padding: 12px 12px 12px 18px; border: 1px solid var(--line); border-radius: 14px; background: var(--field); }
  strong { display: block; }
  small { font-size: 13px; color: var(--muted); }
  .warn { color: var(--warn); }
  .row button { flex: none; }
  .row button:not(.primary) { color: var(--link); }
</style>
