<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { commands, type Category, type Group, type Folder, type Progress } from "../bindings";
  import GroupList from "./GroupList.svelte";
  import AlbumHeader from "./AlbumHeader.svelte";
  import FolderBranch from "./FolderBranch.svelte";
  import Icon from "./Icon.svelte";
  import TrackList from "./TrackList.svelte";
  import Playlists from "./Playlists.svelte";
  import TagManager from "./TagManager.svelte";
  let managingTags = $state(false);
  let initialTag = $state<number>();
  let playlists = $state(false);

  let folders = $state<Folder[]>([]);
  let folderArea: HTMLDivElement;
  let hovering = $state(false);
  let folderNotice = $state("");
  type FolderDrag = [number, number, number | null] | null;

  function folderDrag(payload: FolderDrag) {
    hovering = false;
    if (!payload || document.querySelector("dialog[open]")) return;
    const [x, y, dropId] = payload;
    const target = document.elementFromPoint(x / window.devicePixelRatio, y / window.devicePixelRatio);
    if (!target || !folderArea?.contains(target)) return;
    if (dropId === null) hovering = true;
    else if (busy) folderNotice = "Wait for the library update to finish, then drop again.";
    else void run("add", dropId);
  }
  let selected = $state<number | null>(null);
  const categories: Category[] = ["Artist","Album","Genre"];
  let category = $state<Category | null>(null);
  let group = $state<Group | null>(null);
  let subfolder = $state("");

  function navigate(kind: Category | null, folder: number | null = null, path = "", target: Group | null = null) {
    managingTags = false;
    initialTag = undefined;
    playlists = false;
    category = kind;
    selected = folder;
    subfolder = path;
    group = target;
    localStorage.setItem("libraryView", JSON.stringify({kind,folder,path,target}));
  }
  export function openGroup(target: Group) {
    navigate(target.kind, null, "", target);
  }
  let active = $derived(folders.find(f => f.id === selected));
  let progress = $state<Progress>();
  let pending = $state(false);
  let busy = $derived(pending || !!progress?.running);
  let error = $state("");
  let revision = $state(0);
  let removeDialog: HTMLDialogElement;
  let issuesDialog: HTMLDialogElement;
  let lastRefresh = 0;
  let lastUpdated = 0;
  const name = (path: string) => path.split(/[\\/]/).filter(Boolean).pop() || path;
  let title = $derived(group ? group.name || `Unknown ${group.kind}` : category ? `${category}s` :
    active ? name(subfolder || active.path) : "All songs");

  function update(next: Progress) {
    progress = next;
    if (!next.running || (next.updated !== lastUpdated && performance.now() - lastRefresh > 500)) {
      revision++;
      lastRefresh = performance.now();
      lastUpdated = next.updated;
    }
  }

  export function addFolder() { if (!busy) void run("add"); }

  async function refresh() {
    folders = await commands.getFolders();
    if (selected !== null && !folders.some(f => f.id === selected)) navigate(null);
    update(await commands.scanProgress());
  }

  async function run(action: "load" | "add" | "remove" | "scan", dropId: number | null = null) {
    error = "";
    folderNotice = "";
    pending = true;
    try {
      if (action === "remove" && selected !== null) await commands.removeFolder(selected);
      if (action === "add") {
        const result = await commands.addFolder(dropId);
        if (!result) return;
        const { added, duplicate, nested, invalid } = result;
        folderNotice = [
          duplicate && `${duplicate === 1 ? "Folder" : `${duplicate} folders`} already in the list.`,
          nested && `${nested === 1 ? "Subfolder" : `${nested} subfolders`} already included by a parent folder.`,
          invalid && "Only accessible folders can be added."
        ].filter(Boolean).join(" ");
        if (!added) return;
        if (dropId === null) navigate(null);
      }
      // Adding a root already schedules reconciliation after the watch is armed.
      if (action === "scan") await commands.rescan();
      await refresh();
    } catch (e) {
      error = e === "InvalidFolder" ? "Choose an accessible music folder."
        : e === "ScanBusy" ? "A scan is already running." : "Couldn’t update the library.";
    } finally {
      pending = false;
    }
  }

  onMount(() => {
    try {
      const saved = JSON.parse(localStorage.getItem("libraryView") ?? "null");
      if (saved?.playlists) playlists = true;
      else if (saved?.tags) managingTags = true;
      else if (saved && (!saved.kind || categories.includes(saved.kind))) {
        navigate(saved.kind, saved.folder, saved.path, saved.target);
      }
    } catch { localStorage.removeItem("libraryView"); }
    const listener = listen<Progress>("library://scan_progress", event => update(event.payload));
    const drag = listen<FolderDrag>("library://folder_drag", event => folderDrag(event.payload));
    drag.catch(() => folderNotice = "Folder drop unavailable. Use + to add a folder.");
    listener.then(() => run("load")).catch(() => { error = "Couldn’t connect to the library."; });
    return () => {
      void listener.then(stop => stop());
      void drag.then(stop => stop(), () => {});
    };
  });
</script>

<div class="workspace">
  <aside>
    <button class:active={!playlists && !managingTags && !category && selected === null} onclick={() => navigate(null)}>
      <Icon name="music" />All songs
    </button>
    {#each categories as kind}
      <button class:active={category === kind} onclick={() => navigate(kind)}><Icon name={kind} />{kind}s</button>
    {/each}
    <button class:active={playlists} onclick={() => {
      if (playlists) return;
      navigate(null);
      playlists = true;
      localStorage.removeItem("activePlaylist");
      localStorage.setItem("libraryView", JSON.stringify({playlists:true}));
    }}><Icon name="playlists" />Playlists</button>
    <button class:active={managingTags} onclick={() => {
      navigate(null);
      managingTags = true;
      localStorage.setItem("libraryView",JSON.stringify({tags:true}));
    }}><Icon name="tags" />Tags</button>
    <div class="folders" bind:this={folderArea} class:hovering>
      <div class="label">
        Folders
        <button title="Add folder" aria-label="Add music folder" disabled={busy} onclick={() => run("add")}><Icon name="add" /></button>
      </div>
      <nav aria-label="Music folders">
        {#each folders as folder (folder.id)}
          <FolderBranch root={folder.id} label={name(folder.path)} path="" current={selected === folder.id ? subfolder : null}
            choose={path => navigate(null,folder.id,path)} {revision} />
        {:else}
          <small>Drop folders here</small>
        {/each}
      </nav>
      {#if hovering}
        <div class="drop-hint">{busy ? "Library busy" : "Drop to add folders"}</div>
      {/if}
    </div>
    {#if folderNotice}
      <div class="folder-notice" role="status">{folderNotice}
        <button aria-label="Dismiss folder message" onclick={() => folderNotice = ""}><Icon name="close" /></button>
      </div>
    {/if}
    {#if progress?.running}
      <button onclick={() => commands.cancelScan().catch(() => error = "Couldn’t stop the scan.")}>
        <Icon name="close" />Cancel scan
      </button>
    {:else}
      <button disabled={busy || !folders.length} onclick={() => run("scan")}><Icon name="refresh" />Rescan</button>
    {/if}
  </aside>
  <main class:album-view={group?.kind === "Album"}>
    {#if error}
      <div class="status" role="alert">{error}<button onclick={() => run("load")}>Reload</button></div>
    {/if}
    {#if !progress}
      <div class="empty">Loading library…</div>
    {:else if playlists}
      <Playlists {revision} scanning={progress.running} />
    {:else if managingTags}
      <TagManager browse={id => { navigate(null); initialTag = id; }} />
    {:else if !folders.length}
      <div class="empty">
        <div class="record" aria-hidden="true"></div>
        <h1>Bring your music in</h1>
        <p>Choose a folder to start your library.<br />Tunebox includes songs in subfolders, too.</p>
        <button class="primary" disabled={busy} onclick={() => run("add")}><Icon name="add" />Add folder</button>
      </div>
    {:else}
      {#if group}<button class="back" onclick={() => navigate(category)}>← All {category}s</button>{/if}
      {#if group?.kind === "Album"}
        {#key JSON.stringify(group)}
          <AlbumHeader album={group} {revision} />
        {/key}
      {:else}
        <div class="heading">
          <h1 title={title}>{title}</h1>
          {#if active && !subfolder}
            <button disabled={busy} onclick={() => removeDialog.showModal()}>Remove folder</button>
          {:else if !category && !active}
            <button class="primary" disabled={busy} onclick={() => run("add")}><Icon name="add" />Add folder</button>
          {/if}
        </div>
      {/if}
      {#if active}<small title={active.path}>{active.path}{subfolder ? "\\" + subfolder.replace(/\//g,"\\") : ""}</small>{/if}
      {#key JSON.stringify([category,group,selected,subfolder,initialTag])}
        {#if category && !group}
          <GroupList kind={category} {revision} choose={openGroup} />
        {:else}
          <TrackList folder={selected} {subfolder} {group} {revision} {initialTag} scanning={progress.running} refresh={() => revision++} />
        {/if}
      {/key}
      {#if progress.running || progress.cancelled || progress.warnings || progress.scanned}
        <div class="status" role="status">
          {#if progress.running}
            <span class="pulse"></span>
            {progress.hashing ? `Hashing files · ${progress.hashed} done` : `Scanning · ${progress.scanned} files checked`}
          {:else if progress.cancelled}
            Scan cancelled
          {:else}
            {progress.scanned.toLocaleString()} checked · {progress.updated.toLocaleString()} updated
            {#if progress.relinked} · {progress.relinked} relinked{/if}
          {/if}
          {#if progress.warnings}
            <button onclick={() => issuesDialog.showModal()}>{progress.warnings} warnings</button>
          {/if}
        </div>
      {/if}
    {/if}
  </main>
</div>

<dialog bind:this={removeDialog} aria-label="Remove music folder">
  <h2>Remove folder?</h2>
  <p>{active?.path}</p>
  <p>Files stay on disk. Songs in other selected folders will remain in the library.</p>
  <button onclick={() => removeDialog.close()}>Cancel</button>
  <button class="primary" onclick={() => { removeDialog.close(); void run("remove"); }}>Remove</button>
</dialog>
<dialog bind:this={issuesDialog} aria-label="Scan warnings">
  <button class="close" aria-label="Close warnings" onclick={() => issuesDialog.close()}><Icon name="close" /></button>
  <h2>Scan warnings</h2>
  {#each progress?.issues ?? [] as issue}<p>{issue}</p>{/each}
  {#if progress && progress.warnings > 10}<small>Showing the first 10 warnings.</small>{/if}
</dialog>

<style>
  .workspace { display: grid; grid-template-columns: clamp(165px, 23vw, 250px) minmax(0,1fr); min-height: 0; }
  aside, main { min-height: 0; display: flex; flex-direction: column; }
  aside { border-right: 1px solid #292e2b; background: #161917; padding: 22px 14px 14px; }
  aside > button { width: 100%; justify-content: start; padding: 10px 12px; gap: 12px; }
  aside button.active { color: var(--accent); background: color-mix(in srgb, var(--accent) 12%, transparent); }
  .back { align-self: start; color: var(--accent); padding-left: 0; }
  .folders { display: flex; flex-direction: column; flex: 1; min-height: 102px; position: relative; margin-top: 22px; border-radius: 8px; }
  .hovering { outline: 2px dashed var(--accent); background: color-mix(in srgb, var(--accent) 9%, transparent); }
  .drop-hint { position: absolute; inset: auto 4px 4px; padding: 8px; background: var(--accent); color: #13231e; border-radius: 6px; text-align: center; font-size: 13px; font-weight: 600; }
  .folder-notice { display: flex; align-items: center; padding: 8px 0 8px 10px; color: #ffcb82; font-size: 13px; }
  .folder-notice button { padding: 6px; margin-left: auto; }
  .label { display: flex; align-items: center; justify-content: space-between; margin: 0 0 4px 12px; text-transform: uppercase; font-size: 11px; letter-spacing: 1.5px; color: #99a39c; font-weight: 600; }
  nav { overflow: auto; flex: 1; min-height: 60px; }
  aside { overflow-y: auto; }
  nav small { margin: 8px 12px; display: block; }
  small, h1 { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  small { color: #97a29b; flex: none; }
  main { padding: 26px clamp(16px,3vw,44px) 0; }
  .heading { display: flex; align-items: center; justify-content: space-between; gap: 10px; margin-bottom: 5px; }
  .heading button { flex: none; }
  .album-view { overflow-y: auto; }
  .album-view :global(.list) { min-height: 104px; }
  .empty { margin: auto; text-align: center; padding-bottom: 32px; }
  .empty p { margin: 10px auto 24px; font-size: 15px; }
  .record {
    width: 134px; aspect-ratio: 1; border-radius: 50%; margin: 0 auto 28px;
    background: radial-gradient(circle,#151815 4%,var(--accent) 4.5% 22%,#161917 23% 26%,transparent 27%),
      conic-gradient(from 45deg, #bfdbbc29, transparent 15% 35%, #bfdbbc29 50%, transparent 65% 85%, #bfdbbc29),
      repeating-radial-gradient(circle,#202521 0 2px,#141815 3px 4px);
    box-shadow: 0 0 0 1px #404843, 0 10px 24px #0006;
  }
  .status { display: flex; align-items: center; gap: 8px; min-height: 42px; font-size: 13px; color: #adb7af; border-top: 1px solid #29302b; }
  .status button { color: #ffcb82; margin-left: auto; }
  .pulse { width: 7px; height: 7px; border-radius: 50%; background: var(--accent); }
  @media(max-width: 660px) {
    .heading { align-items: start; flex-direction: column; }
    h1 { font-size: 22px; max-width: 100%; white-space: normal; overflow-wrap: anywhere; }
    aside { padding-inline: 6px; }
    .status { flex-wrap: wrap; }
    .record { width: 90px; }
  }
</style>
