<script lang="ts">
  import { commands } from "../bindings";
  import { soulseek } from "../soulseek";
  import DownloadFolder from "./DownloadFolder.svelte";
  import Icon from "./Icon.svelte";
  import Sheet from "./Sheet.svelte";

  let { closed }: { closed: () => void } = $props();
  let sheet: Sheet;
  let error = $state("");

  async function share() {
    error = "";
    try { await commands.soulseekShareFolder(); }
    catch (e) { error = e === "InvalidFolder" ? "Choose a folder that holds only what you want to share, not a whole drive or your user folder." : "Couldn’t share this folder. Try again."; }
  }
  const unshare = (path: string) => commands.soulseekUnshareFolder(path).catch(() => error = "Couldn’t stop sharing. Try again.");
</script>

<Sheet bind:this={sheet} {closed} width={600} title="Soulseek settings">
  <section>
    <h3>Downloads go to</h3>
    <DownloadFolder />
  </section>
  <section>
    <h3>Share with others</h3>
    <p>Some people only send songs to those who share too. Anyone on Soulseek can then find and download <strong>every file</strong> in the folders you add, for as long as you’re signed in.</p>
    {#each $soulseek?.shared ?? [] as path (path)}
      <div class="path"><Icon name="folder" /><span title={path}>{path}</span><button onclick={() => unshare(path)}>Stop sharing</button></div>
    {/each}
    <div class="add"><button onclick={share}><Icon name="add" />Add a folder…</button>
      {#if $soulseek?.shared_files}<small>{$soulseek.shared_files.toLocaleString()} {$soulseek.shared_files === 1 ? "file" : "files"} shared{#if $soulseek.sending}, sending {$soulseek.sending} right now{/if}</small>{/if}
    </div>
  </section>
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  <section>
    <h3>Account</h3>
    <label><input type="checkbox" checked={$soulseek?.at_start} disabled={!$soulseek?.remembered} onchange={e => commands.soulseekAtStart(e.currentTarget.checked)} />
      <span>Sign in when Soulgem starts<small>{$soulseek?.remembered ? "Otherwise it signs in when you open this page." : "For this, sign in with “Stay signed in” ticked."}</small></span></label>
    <div class="who"><span>Signed in as <strong>{$soulseek?.name}</strong></span><button onclick={() => { void commands.soulseekSignOut(); sheet.shut(); }}>Sign out</button></div>
  </section>
</Sheet>

<style>
  section { padding: 16px 0 6px; border-top: 1px solid var(--line); }
  section:first-child { border-top: 0; padding-top: 4px; }
  h3 { font-size: 16px; margin-bottom: 8px; }
  p { margin: 0 0 10px; font-size: 14px; }
  p strong, .who strong { color: var(--text); }
  .path { display: flex; align-items: center; gap: 10px; margin-bottom: 6px; padding: 4px 4px 4px 14px; border: 1px solid var(--line); border-radius: 12px; background: var(--field); font-size: 14px; }
  .path span { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .path button, .add button, .who button { color: var(--link); }
  .add { display: flex; align-items: center; justify-content: space-between; margin-left: -8px; }
  small { color: var(--muted); font-size: 13px; }
  label { display: flex; align-items: start; gap: 11px; padding: 4px 0; font-size: 14px; }
  label input { margin: 3px 0 0; }
  label small { display: block; }
  .who { display: flex; align-items: center; justify-content: space-between; font-size: 14px; color: var(--muted); }
  .error { color: var(--warn); }
</style>
