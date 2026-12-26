<script lang="ts">
  import { slide } from "svelte/transition";
  import { commands } from "../bindings";
  import { still } from "../motion";
  import { songs, time } from "../play";
  import { download, plain, size, sound, title, type Download, type File, type Folder } from "../soulseek";
  import Icon from "./Icon.svelte";

  let { folder, open, taken, toggle }: {
    folder: Folder; open: boolean;
    /** Downloads by their whole path at this person. */
    taken: Map<string, Download>; toggle: () => void;
  } = $props();
  let whole = $state.raw<File[]>();
  let asking = $state(false);
  let silent = $state(false);
  let files = $derived(whole ?? folder.files);
  let total = $derived(files.reduce((sum, f) => sum + (f.size ?? 0), 0));
  let length = $derived(files.every(f => f.seconds) ? files.reduce((sum, f) => sum + f.seconds! * 1000, 0) : 0);
  const got = (file: File) => taken.get(`${folder.user}\n${folder.path}${file.name}`)?.state;
  let left = $derived(files.filter(f => !got(f) || got(f) === "Failed"));

  async function ask() {
    asking = true;
    silent = false;
    try {
      // This answer often leaves out the length that the search had.
      const known = new Map(folder.files.map(f => [f.name, f]));
      whole = (await commands.soulseekWholeFolder(folder.user, folder.path)).map(f => known.get(f.name) ?? f);
    }
    catch { silent = true; }
    finally { asking = false; }
  }
</script>

<div class="folder" class:open>
  <div class="row">
    <button class="name" aria-expanded={open} onclick={toggle}>
      <span class="turn"><Icon name="right" /></span>
      <span class="text"><strong>{title(folder.name)}</strong><small>{[folder.parent, folder.user].filter(Boolean).join(" · ")}</small></span>
    </button>
    <span class="facts">
      <span class="sound" class:best={files.every(f => f.lossless)}>{sound(files)}</span>
      <small>{[songs(files.length), length && time(length), size(total)].filter(Boolean).join(" · ")}</small>
    </span>
    <span class="free" class:now={folder.free} title={folder.free ? "Can send right away" : "Busy: a download waits its turn"}>{folder.free ? "Ready" : "Busy"}</span>
    <button class="get" disabled={!left.length} title={left.length ? "Download these songs" : "Already in your downloads"} aria-label="Download {title(folder.name)}" onclick={() => download(folder, left)}><Icon name={left.length ? "import" : "check"} /></button>
  </div>
  {#if open}
    <div class="files" transition:slide={{ duration: $still ? 0 : 200 }}>
      {#each files as file (file.name)}
        {@const now = got(file)}
        <div class="file">
          <span title={file.name}>{plain(file.name)}</span>
          <small>{sound([file])}</small>
          <small class="time">{file.seconds ? time(file.seconds * 1000) : ""}</small>
          <button disabled={!!now && now !== "Failed"} title={now && now !== "Failed" ? "Already in your downloads" : "Download"} aria-label="Download {plain(file.name)}" onclick={() => download(folder, [file])}><Icon name={now && now !== "Failed" ? "check" : "import"} /></button>
        </div>
      {/each}
      {#if !whole}
        <div class="more">
          <button disabled={asking} onclick={ask}>{asking ? "Asking…" : "Show everything in this folder"}</button>
          {#if silent}<small role="status">{folder.user} didn’t answer. Try again later.</small>{/if}
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .folder { border-bottom: 1px solid var(--line); }
  .row { display: grid; grid-template-columns: minmax(0, 1fr) auto 62px auto; align-items: center; gap: 14px; padding: 4px 6px 4px 0; border-radius: 14px; transition: background-color .18s; }
  .row:hover, .open > .row { background: color-mix(in oklab, var(--raised) 55%, transparent); }
  .name { justify-content: start; gap: 10px; min-width: 0; padding: 9px 4px 9px 12px; text-align: left; border-radius: 14px; }
  .name:hover:enabled { background: none; }
  .name:active:enabled { transform: none; }
  .turn { display: flex; transition: transform .22s var(--slide); }
  .open .turn { transform: rotate(90deg); }
  .text { min-width: 0; }
  strong, .text small { display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  strong { font-size: 15px; font-weight: 640; color: var(--text); }
  small { font-size: 13px; color: var(--muted); }
  .facts { display: grid; justify-items: end; gap: 1px; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .sound { font-size: 13px; font-weight: 640; }
  .best { color: var(--live); }
  .free { display: flex; align-items: center; gap: 7px; font-size: 13px; color: var(--faint); }
  .free::before { content: ""; width: 7px; height: 7px; border-radius: 50%; box-shadow: inset 0 0 0 1.5px currentColor; }
  .now { color: var(--text); }
  .now::before { background: var(--live); box-shadow: none; }
  .get { padding: 10px; border-radius: 50%; color: var(--text); background: var(--raised); }
  .get:hover:enabled { color: var(--on-primary); background: var(--primary); }
  .get:disabled { background: none; }
  .files { padding: 2px 6px 10px 40px; }
  .file { display: grid; grid-template-columns: minmax(0, 1fr) auto 48px auto; align-items: center; gap: 14px; padding-left: 10px; border-radius: 10px; font-size: 14px; }
  .file:hover { background: color-mix(in oklab, var(--raised) 55%, transparent); }
  .file span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .file button { padding: 8px 10px; }
  .time { text-align: right; font-variant-numeric: tabular-nums; }
  .more { display: flex; align-items: center; flex-wrap: wrap; gap: 4px 12px; margin-top: 4px; }
  .more button { color: var(--link); padding-inline: 10px; }
  @container (max-width: 620px) {
    .row { grid-template-columns: minmax(0, 1fr) auto auto auto; gap: 8px; }
    .free { font-size: 0; gap: 0; }
    .facts small { display: none; }
    .files { padding-left: 14px; }
  }
</style>
