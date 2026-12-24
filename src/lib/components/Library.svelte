<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { send } from "../stores/player";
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
  let missingDialog: HTMLDialogElement;
  let missing = $state.raw<number[]>([]);
  let folderMenu: HTMLDivElement;
  let targetFolder = $state<{ folder: Folder; path: string }>();

  function context(event: MouseEvent, folder: Folder, path: string) {
    event.preventDefault();
    targetFolder = { folder, path };
    folderMenu.showPopover();
    const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
    const x = event.clientX || rect.left;
    const y = event.clientY || rect.bottom;
    folderMenu.style.left = `${Math.max(4, Math.min(x, innerWidth - folderMenu.offsetWidth - 4))}px`;
    folderMenu.style.top = `${Math.max(4, Math.min(y, innerHeight - folderMenu.offsetHeight - 4))}px`;
    folderMenu.querySelector("button")?.focus();
  }

  function playFolder() {
    folderMenu.hidePopover();
    if (!targetFolder) return;
    const { folder, path } = targetFolder;
    void send(commands.playContext({ View: { start: null, view: {
      folder: folder.id, subfolder: path, group: null, query: "",
      sort: "Album", descending: false, tag_ids: [], match_all: false
    } } }));
  }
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

  async function run(action: "load" | "add" | "remove" | "scan" | "missing", dropId: number | null = null) {
    error = "";
    folderNotice = "";
    pending = true;
    try {
      if (action === "remove" && targetFolder) {
        const { folder, path } = targetFolder;
        await commands.removeFolder(folder.id, path);
        if (selected === folder.id && path && (subfolder === path || subfolder.startsWith(path + "/"))) {
          navigate(null, folder.id);
        }
      }
      if (action === "missing") await commands.removeMissing(missing);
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
      if (action === "scan") {
        missing = await commands.rescan();
        if (missing.length) missingDialog.showModal();
      }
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
            context={(event, path) => context(event, folder, path)}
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
            <button disabled={busy} onclick={() => {
              if (active) { targetFolder = { folder: active, path: "" }; removeDialog.showModal(); }
            }}>Remove folder</button>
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

<div class="folder-menu" popover="auto" bind:this={folderMenu} role="group" aria-label="Folder actions">
  <button onclick={playFolder}><Icon name="play" />Play folder</button>
  <button disabled={busy} onclick={() => { folderMenu.hidePopover(); removeDialog.showModal(); }}>
    <Icon name="close" />Stop scanning folder…
  </button>
</div>
<dialog bind:this={removeDialog} aria-label="Remove music folder">
  <h2>Stop scanning this folder?</h2>
  <p>{targetFolder?.folder.path}{targetFolder?.path ? "\\" + targetFolder.path.replace(/\//g, "\\") : ""}</p>
  {#if targetFolder?.path}<p>This includes all subfolders, even ones added separately.</p>{/if}
  <p>Its songs will leave the library. Files stay on disk. Add the folder again to resume scanning.</p>
  <button onclick={() => removeDialog.close()}>Cancel</button>
  <button class="primary" disabled={busy} onclick={() => { removeDialog.close(); void run("remove"); }}>Stop scanning</button>
</dialog>
<dialog bind:this={missingDialog} aria-label="Missing songs">
  <h2>Remove {missing.length.toLocaleString()} missing {missing.length === 1 ? "song" : "songs"}?</h2>
  <p>These files couldn’t be found during the rescan. Remove them from the library or keep them marked as missing for manual relinking.</p>
  <p>Playlist entries and custom tags are preserved. If the files return, a scan will restore the songs.</p>
  <button onclick={() => missingDialog.close()}>Keep missing</button>
  <button class="primary" disabled={busy} onclick={() => { missingDialog.close(); void run("missing"); }}>Remove from library</button>
</dialog>
<dialog bind:this={issuesDialog} aria-label="Scan warnings">
  <button class="close" aria-label="Close warnings" onclick={() => issuesDialog.close()}><Icon name="close" /></button>
  <h2>Scan warnings</h2>
  {#each progress?.issues ?? [] as issue}<p>{issue}</p>{/each}
  {#if progress && progress.warnings > 10}<small>Showing the first 10 warnings.</small>{/if}
</dialog>

<style>
  .folder-menu { position: fixed; inset: auto; margin: 0; padding: 5px; background: var(--panel); color: inherit; border: 1px solid var(--border); border-radius: 12px; box-shadow: 0 8px 24px #0004; }
  .folder-menu button { width: 100%; justify-content: start; gap: 10px; }
  .workspace { display: grid; grid-template-columns: clamp(165px, 23vw, 250px) minmax(0,1fr); min-height: 0; }
  aside, main { min-height: 0; display: flex; flex-direction: column; }
  aside { border-right: 1px solid var(--line); background: var(--sidebar); padding: 22px 14px 14px; }
  aside > button { width: 100%; justify-content: start; padding: 10px 12px; gap: 12px; }
  aside button.active { color: var(--accent); background: color-mix(in srgb, var(--accent) 12%, transparent); }
  .back { align-self: start; color: var(--accent); padding-left: 0; }
  .folders { display: flex; flex-direction: column; flex: 1; min-height: 102px; position: relative; margin-top: 22px; border-radius: 8px; }
  .hovering { outline: 2px dashed var(--accent); background: color-mix(in srgb, var(--accent) 9%, transparent); }
  .drop-hint { position: absolute; inset: auto 4px 4px; padding: 8px; background: var(--accent-fill); color: var(--on-accent); border-radius: 6px; text-align: center; font-size: 13px; font-weight: 600; }
  .folder-notice { display: flex; align-items: center; padding: 8px 0 8px 10px; color: var(--warning); font-size: 13px; }
  .folder-notice button { padding: 6px; margin-left: auto; }
  .label { display: flex; align-items: center; justify-content: space-between; margin: 0 0 4px 12px; text-transform: uppercase; font-size: 11px; letter-spacing: 1.5px; color: var(--muted); font-weight: 600; }
  nav { overflow: auto; flex: 1; min-height: 60px; }
  aside { overflow-y: auto; }
  nav small { margin: 8px 12px; display: block; }
  small, h1 { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  small { color: var(--muted); flex: none; }
  main { padding: 26px clamp(16px,3vw,44px) 0; }
  .heading { display: flex; align-items: center; justify-content: space-between; gap: 10px; margin-bottom: 5px; }
  .heading button { flex: none; }
  .album-view { overflow-y: auto; }
  .album-view :global(.list) { min-height: 104px; }
  .empty { margin: auto; text-align: center; padding-bottom: 32px; }
  .empty p { margin: 10px auto 24px; font-size: 15px; }
  .record {
    width: 134px; aspect-ratio: 1; border-radius: 50%; margin: 0 auto 28px;
    background: radial-gradient(circle,#151815 4%,var(--accent) 4.5% 22%,var(--sidebar) 23% 26%,transparent 27%),
      conic-gradient(from 45deg, #bfdbbc29, transparent 15% 35%, #bfdbbc29 50%, transparent 65% 85%, #bfdbbc29),
      repeating-radial-gradient(circle,#202521 0 2px,#141815 3px 4px);
    box-shadow: 0 0 0 1px #404843, 0 10px 24px #0006;
  }
  .status { display: flex; align-items: center; gap: 8px; min-height: 42px; font-size: 13px; color: var(--secondary); border-top: 1px solid var(--line); }
  .status button { color: var(--warning); margin-left: auto; }
  .pulse { width: 7px; height: 7px; border-radius: 50%; background: var(--accent); }
  @media(max-width: 660px) {
    .heading { align-items: start; flex-direction: column; }
    h1 { font-size: 22px; max-width: 100%; white-space: normal; overflow-wrap: anywhere; }
    aside { padding-inline: 6px; }
    .status { flex-wrap: wrap; }
    .record { width: 90px; }
  }
</style>
