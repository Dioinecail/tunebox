<script lang="ts">
  import { commands } from "../bindings";
  import Icon from "./Icon.svelte";

  let notice = $state("");
  async function save() {
    try { notice = await commands.exportLog() ? "Log exported." : ""; }
    catch { notice = "Couldn’t export the log. Choose a writable .log file."; }
  }
</script>

<section>
  <h3>Diagnostic log</h3>
  <p>Helps to find out what went wrong. It can contain file paths, so look through it before sharing.</p>
  <div class="row"><button onclick={save}><Icon name="export" />Export log…</button><span role="status">{notice}</span></div>
</section>

<style>
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 10px; }
  button { margin-left: -12px; color: var(--link); }
  span { color: var(--muted); }
</style>
