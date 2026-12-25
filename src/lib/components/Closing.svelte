<script lang="ts">
  import { onMount } from "svelte";
  import { commands } from "../bindings";
  import SlidingTabs from "./SlidingTabs.svelte";

  type Way = "quit" | "tray";
  const ways = [["quit", "Quit"], ["tray", "Hide in the tray"]] as const;
  let way = $state<Way>("quit");
  let error = $state("");
  onMount(() => {
    commands.trayEnabled().then(on => way = on ? "tray" : "quit", () => error = "Couldn’t load this setting.");
  });
  async function choose(next: Way) {
    if (next === way) return;
    error = "";
    try { await commands.setTray(next === "tray"); way = next; }
    catch { error = "Couldn’t save this setting."; }
  }
</script>

<section>
  <h2>When you close Soulgem</h2>
  <SlidingTabs tabs={ways} bind:value={() => way, next => void choose(next)} label="When you close Soulgem" />
  <p>{way === "tray"
    ? "The window hides and the music keeps playing. Click the Soulgem icon next to the clock to bring it back, or right-click it to quit. Windows may keep the icon behind the small arrow there."
    : "The music stops. Your queue and your place in the song are kept for next time."}</p>
  <div role="status">{error}</div>
</section>

<style>
  section { display: grid; gap: 14px; margin-top: 26px; padding-top: 22px; border-top: 1px solid var(--line); font-size: 14px; }
  p { margin: 0; }
  div:empty { display: none; }
</style>
