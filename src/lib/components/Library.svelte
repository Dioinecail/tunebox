<script lang="ts">
  import { onMount } from "svelte";
  import { fade } from "svelte/transition";
  import { listen } from "@tauri-apps/api/event";
  import { commands, type Folder, type Group, type Progress } from "../bindings";
  import { changes, dialog, places } from "../desk";
  import { still } from "../motion";
  import { countBadges } from "../badges";
  import { loadProfile, profile } from "../profile";
  import { view } from "../play";
  import { player, send } from "../stores/player";
  import { followSoulseek, running, soulseek, wish } from "../soulseek";
  import { askAgain, asking, followUpdates, updates } from "../updates";
  import { followYouTube, going, youtube } from "../youtube";
  import { loadPlaylists, openPlaylist, playlists } from "../stores/playlists";
  import AlbumHeader from "./AlbumHeader.svelte";
  import AlbumWall from "./AlbumWall.svelte";
  import ArtistPage from "./ArtistPage.svelte";
  import FindMusic from "./FindMusic.svelte";
  import FolderBranch from "./FolderBranch.svelte";
  import Gem from "./Gem.svelte";
  import GroupList from "./GroupList.svelte";
  import Home from "./Home.svelte";
  import Icon from "./Icon.svelte";
  import ImportStage from "./ImportStage.svelte";
  import NavButton from "./NavButton.svelte";
  import Profile from "./Profile.svelte";
  import PlaylistLinks from "./PlaylistLinks.svelte";
  import Playlists from "./Playlists.svelte";
  import SlidingTabs from "./SlidingTabs.svelte";
  import TagManager from "./TagManager.svelte";
  import TrackList from "./TrackList.svelte";
  import { gridPreference } from "./ViewToggle.svelte";

  let { settings, leave }: { settings: () => void; /** A menu or message takes the listener here from the visualizer or a small player. */ leave: () => Promise<void> } = $props();
  const tabs = [["albums", "Albums"], ["artists", "Artists"], ["genres", "Genres"], ["songs", "Songs"]] as const;
  type Tab = (typeof tabs)[number][0];
  type Screen =
    | { at: "home" } | { at: "playlists" } | { at: "tags" } | { at: "profile" } | { at: "find" }
    | { at: "library"; tab: Tab; tag?: number }
    | { at: "group"; group: Group; songs?: boolean }
    | { at: "folder"; folder: number; path: string };
  let screen = $state.raw<Screen>({ at: "home" });
  let tab = $state<Tab>("albums");
  let past: Screen[] = [];
  let reveal = $state.raw<{ name: string }>();
  let returned = $state(false);
  const wall = gridPreference("albums", "grid");

  // A new launch starts on Home. Reloading the window stays where it was.
  function go(next: Screen, returning = false) {
    if (!returning && JSON.stringify(next) !== JSON.stringify(screen)) past = [...past.slice(-49), screen];
    screen = next;
    returned = returning;
    if (next.at === "library") tab = next.tab;
    sessionStorage.setItem("screen", JSON.stringify(next));
  }
  $effect(() => { if (screen.at === "library" && screen.tab !== tab) { reveal = undefined; go({ at: "library", tab }); } });
  export function openGroup(target: Group) { go({ at: "group", group: target }); }
  /** Go back to where the listener came from. */
  function back() {
    const last = past.pop();
    if (last) go(last, true);
    else if (screen.at === "group") go({ at: "library", tab: homes[screen.group.kind] }, true);
  }
  function side(event: MouseEvent) {
    // The back button on the side of a mouse.
    if (event.button !== 3 || document.querySelector("dialog[open]")) return;
    event.preventDefault();
    back();
  }
  function openAlbum(name: string) {
    wall.set(true);
    reveal = { name };
    go({ at: "library", tab: "albums" });
  }
  function showPlaylist(id: number) {
    openPlaylist.set(id);
    go({ at: "playlists" });
  }
  $effect(() => {
    void revision;
    loadPlaylists().catch(() => error = "Couldn’t load the playlists.");
  });
  Object.assign(places, {
    async group(target: Group) { await leave(); openGroup(target); },
    async playlist(id: number) { await leave(); showPlaylist(id); },
    async find(text: string) { await leave(); wish.set(text); go({ at: "find" }); },
    renamed(kind: Group["kind"], from: string, to: string) {
      if (screen.at === "group" && screen.group.kind === kind && screen.group.name === from) openGroup({ kind, name: to, artists: [] });
    }
  });
  const homes: Record<Group["kind"], Tab> = { Album: "albums", Artist: "artists", Genre: "genres" };

  let folders = $state<Folder[]>([]);
  let folderNotice = $state("");
  let dropping = $state(false);
  // Shown for imports the listener starts, never for background updates.
  let importing = $state<"no" | "wait" | "run" | "done">("no");
  type FolderDrag = [number, number, number | null] | null;

  function folderDrag(payload: FolderDrag) {
    dropping = false;
    if (!payload || document.querySelector("dialog[open]")) return;
    const dropId = payload[2];
    if (dropId === null) dropping = true;
    else if (busy) folderNotice = "Wait for the library update to finish, then drop again.";
    else void run("add", dropId);
  }

  let loading = $derived(running($soulseek) + going($youtube));
  let active = $derived(screen.at === "folder" ? folders.find(f => f.id === (screen as { folder: number }).folder) : undefined);
  let progress = $state<Progress>();
  let pending = $state(false);
  let busy = $derived(pending || !!progress?.running);
  let error = $state("");
  let revision = $state(0);
  let removeDialog: HTMLDialogElement;
  let missingDialog: HTMLDialogElement;
  let missing = $state.raw<number[]>([]);
  let folderMenu: HTMLDivElement;
  let target = $state.raw<{ folder: Folder; path: string }>();
  let issuesDialog: HTMLDialogElement;
  let lastRefresh = 0;
  let lastUpdated = 0;
  let ran = false;
  let heard = 0;
  const name = (path: string) => path.split(/[\\/]/).filter(Boolean).pop() || path;

  const full = (folder: Folder, path: string) => folder.path + (path ? "\\" + path.replace(/\//g, "\\") : "");

  function context(event: MouseEvent, folder: Folder, path: string) {
    event.preventDefault();
    target = { folder, path };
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
    if (!target) return;
    const { folder, path } = target;
    void send(commands.playContext({ View: { start: null, view: { ...view(null), folder: folder.id, subfolder: path, sort: "Album" } } }));
  }

  function update(next: Progress) {
    progress = next;
    if (next.running) ran = true;
    else if (importing === "run" && ran) importing = next.cancelled ? "no" : "done";
    if (!next.running || (next.updated !== lastUpdated && performance.now() - lastRefresh > 500)) {
      revision++;
      lastRefresh = performance.now();
      lastUpdated = next.updated;
    }
  }

  export function addFolder() { if (!busy) void run("add"); }

  async function refresh() {
    folders = await commands.getFolders();
    if (screen.at === "folder" && !active) go({ at: "library", tab: "songs" });
    const before = heard;
    const now = await commands.scanProgress();
    // The scan may have ended while this answer was on its way. An old "running"
    // would then stay on the screen for good.
    if (before === heard) update(now);
  }

  async function run(action: "load" | "add" | "remove" | "scan" | "missing", dropId: number | null = null) {
    error = "";
    folderNotice = "";
    pending = true;
    try {
      if (action === "remove" && target) {
        const { folder, path } = target;
        await commands.removeFolder(folder.id, path);
        if (path && screen.at === "folder" && screen.folder === folder.id && `${screen.path}/`.startsWith(`${path}/`)) {
          go({ at: "folder", folder: folder.id, path: "" });
        }
      }
      if (action === "missing") await commands.removeMissing(missing);
      if (action === "add") {
        ran = false;
        importing = "wait";
        const result = await commands.addFolder(dropId);
        if (!result?.added) importing = "no";
        if (!result) return;
        const { added, duplicate, nested, invalid } = result;
        folderNotice = [
          duplicate && `${duplicate === 1 ? "Folder" : `${duplicate} folders`} already in the list.`,
          nested && `${nested === 1 ? "Subfolder" : `${nested} subfolders`} already included by a parent folder.`,
          invalid && "Only accessible folders can be added."
        ].filter(Boolean).join(" ");
        if (!added) return;
        importing = "run";
      }
      // Adding a root already schedules reconciliation after the watch is armed.
      if (action === "scan") {
        missing = await commands.rescan();
        if (missing.length) missingDialog.showModal();
      }
      await refresh();
    } catch (e) {
      importing = "no";
      error = e === "InvalidFolder" ? "Choose an accessible music folder."
        : e === "ScanBusy" ? "A scan is already running." : "Couldn’t update the library.";
    } finally {
      pending = false;
    }
  }

  onMount(() => {
    try {
      const saved = JSON.parse(sessionStorage.getItem("screen") ?? "null");
      if (saved?.at) go(saved, true);
    } catch { sessionStorage.removeItem("screen"); }
    const quiet = [followSoulseek(), followYouTube(), followUpdates()];
    loadProfile().catch(() => { /* The page works without a name. */ });
    const listener = listen<Progress>("library://scan_progress", event => { heard++; update(event.payload); });
    let timer = 0;
    const bump = () => { clearTimeout(timer); timer = window.setTimeout(() => revision++, 80); };
    const edits = listen("library://changed", bump);
    // Downloads put their folder into the library.
    const added = listen("library://folders_changed", () => void refresh().catch(() => {}));
    const stop = changes.subscribe(count => { if (count) bump(); });
    const drag = listen<FolderDrag>("library://folder_drag", event => folderDrag(event.payload));
    drag.catch(() => folderNotice = "Folder drop unavailable. Use + to add a folder.");
    listener.then(() => run("load")).catch(() => { error = "Couldn’t connect to the library."; });
    return () => {
      stop();
      quiet.forEach(stop => stop());
      clearTimeout(timer);
      void edits.then(stop => stop());
      void added.then(stop => stop());
      void listener.then(stop => stop());
      void drag.then(stop => stop(), () => {});
    };
  });

  // A song counts once enough of it was heard, so look after every change.
  let song = $derived($player?.track?.id);
  $effect(() => {
    void song;
    const timer = setTimeout(countBadges, 5000);
    return () => clearTimeout(timer);
  });
  let stage = $derived<"drop" | "importing" | "done" | undefined>(dropping ? "drop" : importing === "run" ? "importing" : importing === "done" ? "done" : undefined);
  let scanned = $derived(!progress?.running ? 0 : progress.hashing
    ? .5 + .5 * progress.hashed / Math.max(1, progress.to_hash)
    : progress.total ? .5 * Math.min(1, progress.scanned / progress.total) : .04);
</script>

<svelte:window onmouseup={side} />
<aside>
  <div class="brand"><Gem /><span>Soulgem<small>{$updates?.version ?? "\u00a0"}</small></span></div>
  <nav class="main" aria-label="Main">
    <NavButton icon="home" label="Home" active={screen.at === "home"} onclick={() => go({ at: "home" })} />
    <NavButton icon="library" label="Library" active={screen.at === "library" || screen.at === "group"} onclick={() => { reveal = undefined; go({ at: "library", tab: screen.at === "library" ? "albums" : tab }); }} />
    <NavButton icon="playlists" label="Playlists" active={screen.at === "playlists" && !$playlists.some(p => p.id === $openPlaylist)} onclick={() => showPlaylist(0)} />
    <NavButton icon="tags" label="Tags" active={screen.at === "tags"} onclick={() => go({ at: "tags" })} />
    <NavButton icon="search" label="Search" active={screen.at === "find"} onclick={() => go({ at: "find" })}>{#if loading}<b title="Downloading">{loading}</b>{/if}</NavButton>
  </nav>
  <div class="section playlists">
    <div class="label">
      <h2>Playlists</h2>
      <button title="New playlist" aria-label="New playlist" onclick={() => dialog.set({ at: "playlist", ids: [] })}><Icon name="add" /></button>
    </div>
    <nav aria-label="Your playlists"><PlaylistLinks showing={screen.at === "playlists"} open={showPlaylist} /></nav>
  </div>
  <div class="section folders">
    <div class="label">
      <h2>Folders</h2>
      <button title="Add folder" aria-label="Add music folder" disabled={busy} onclick={() => run("add")}><Icon name="add" /></button>
    </div>
    <nav aria-label="Music folders">
      {#each folders as folder (folder.id)}
        <FolderBranch root={folder.id} label={name(folder.path)} path="" current={screen.at === "folder" && screen.folder === folder.id ? screen.path : null}
          context={(event, path) => context(event, folder, path)}
          choose={path => go({ at: "folder", folder: folder.id, path })} {revision} />
      {:else}
        <small>Drop folders anywhere in the window to add them.</small>
      {/each}
    </nav>
  </div>
  {#if folderNotice}
    <div class="folder-notice" role="status">{folderNotice}
      <button aria-label="Dismiss folder message" onclick={() => folderNotice = ""}><Icon name="close" /></button>
    </div>
  {/if}
  {#if $updates?.next && $updates.stage !== "Nothing" && !$asking}
    <button class="foot new" onclick={askAgain}><Icon name="up" />{$updates.stage === "Ready" ? "Restart to update" : $updates.stage === "Fetching" ? `Updating, ${$updates.percent}%` : `Update to ${$updates.next.version}`}</button>
  {/if}
  {#if progress?.warnings}
    <button class="foot warn" onclick={() => issuesDialog.showModal()}><Icon name="info" />{progress.warnings.toLocaleString()} {progress.warnings === 1 ? "warning" : "warnings"}</button>
  {/if}
  {#if progress?.running}
    <div class="scan" role="status">
      <button class="ring" disabled={importing !== "no"} title="Show progress" aria-label="Show progress" onclick={() => { ran = true; importing = "run"; }}>
        <svg viewBox="0 0 20 20" aria-hidden="true"><circle cx="10" cy="10" r="8" /><circle class="arc" cx="10" cy="10" r="8" pathLength="1" style:stroke-dashoffset={1 - scanned} /></svg>
        <span>{progress.hashing ? "Checking files" : "Updating"}</span>
      </button>
      <button aria-label="Cancel scan" title="Cancel scan" onclick={() => commands.cancelScan().catch(() => error = "Couldn’t stop the scan.")}><Icon name="close" /></button>
    </div>
  {:else}
    <button class="foot" disabled={busy || !folders.length} title={progress?.scanned ? `${progress.scanned.toLocaleString()} files checked, ${progress.updated.toLocaleString()} updated` : undefined}
      onclick={() => run("scan")}><Icon name="refresh" />{progress?.cancelled ? "Scan stopped. Rescan" : "Rescan"}</button>
  {/if}
  <div class="me">
    <NavButton icon="person" label="Profile" picture={$profile.picture} crop={$profile.crop} active={screen.at === "profile"} onclick={() => go({ at: "profile" })} />
    <button class="gear" title="Settings (Ctrl + ,)" aria-label="Settings" onclick={settings}><Icon name="gear" /></button>
  </div>
</aside>

<main>
  {#if error}
    <div class="error" role="alert">{error}<button onclick={() => run("load")}>Reload</button></div>
  {/if}
  {#if !progress}
    <p class="padded">Loading library…</p>
  {:else if screen.at === "playlists"}
    <div class="page"><Playlists {revision} scanning={progress.running} /></div>
  {:else if screen.at === "tags"}
    <div class="page"><TagManager browse={tag => go({ at: "library", tab: "songs", tag })} /></div>
  {:else if screen.at === "find"}
    <div class="page"><FindMusic /></div>
  {:else if screen.at === "profile"}
    <Profile {revision} open={openGroup} />
  {:else if !folders.length}
    <ImportStage phase="empty" {revision} busy={busy} add={() => run("add")} />
  {:else if screen.at === "home"}
    <Home {revision} open={openAlbum} />
  {:else if screen.at === "group" && screen.group.kind === "Artist" && !screen.songs}
    {@const group = screen.group}
    {#key group.name}<ArtistPage {group} {revision} {back} open={openGroup} all={() => go({ at: "group", group, songs: true })} />{/key}
  {:else if screen.at === "group"}
    {@const group = screen.group}
    <div class="page" class:album={group.kind === "Album"}>
      <button class="back" onclick={back}><Icon name="back" />Back</button>
      {#key JSON.stringify(group)}
        {#if group.kind === "Album"}<AlbumHeader album={group} {revision} />
        {:else}<h1 title={group.name}>{group.name || `Unknown ${group.kind}`}</h1>{/if}
        <TrackList folder={null} subfolder="" {group} {revision} scanning={progress.running} />
      {/key}
    </div>
  {:else if screen.at === "folder"}
    {@const { folder, path } = screen}
    <div class="page">
      <div class="heading">
        <h1 title={path || active?.path}>{name(path || active?.path || "")}</h1>
        {#if !path}<button disabled={busy || !active} onclick={() => { target = { folder: active!, path: "" }; removeDialog.showModal(); }}>Remove folder</button>{/if}
      </div>
      {#if active}<small title={full(active, path)}>{full(active, path)}</small>{/if}
      {#key `${folder}:${path}`}
        <TrackList {folder} subfolder={path} group={null} {revision} scanning={progress.running} />
      {/key}
    </div>
  {:else}
    {@const tag = screen.tag}
    <div class="page">
      <div class="heading"><h1>Library</h1><SlidingTabs {tabs} bind:value={tab} label="Library views" /></div>
      {#if screen.tab === "songs"}
        {#key tag}<TrackList folder={null} subfolder="" group={null} {revision} initialTag={tag} scanning={progress.running} />{/key}
      {:else if screen.tab === "albums" && $wall}
        <AlbumWall {revision} {reveal} resume={returned} layout={wall} scanning={progress.running} page={openGroup} />
      {:else}
        {@const kind = screen.tab === "albums" ? "Album" : screen.tab === "artists" ? "Artist" : "Genre"}
        {#key kind}<GroupList {kind} {revision} choose={openGroup} layout={kind === "Album" ? wall : undefined} />{/key}
      {/if}
    </div>
  {/if}
  {#if stage}
    <div class="overlay" transition:fade={{ duration: $still ? 0 : 240 }}>
      <ImportStage phase={stage} {progress} {revision} {busy} hide={() => importing = "no"}
        finish={() => { importing = "no"; go({ at: "home" }); }} />
    </div>
  {/if}
</main>

<div class="folder-menu" popover="auto" bind:this={folderMenu} role="group" aria-label="Folder actions">
  <button onclick={playFolder}><Icon name="play" />Play folder</button>
  <button disabled={busy} onclick={() => { folderMenu.hidePopover(); removeDialog.showModal(); }}><Icon name="close" />Stop scanning folder…</button>
</div>
<dialog bind:this={removeDialog} aria-label="Remove music folder">
  <h2>Stop scanning this folder?</h2>
  {#if target}<p>{full(target.folder, target.path)}</p>{/if}
  {#if target?.path}<p>This includes all subfolders, even ones added separately.</p>{/if}
  <p>Its songs will leave the library. Files stay on disk. Add the folder again to resume scanning.</p>
  <button onclick={() => removeDialog.close()}>Cancel</button>
  <button class="primary" disabled={busy} onclick={() => { removeDialog.close(); void run("remove"); }}>Stop scanning</button>
</dialog>
<dialog bind:this={missingDialog} aria-label="Missing songs">
  <h2>Remove {missing.length.toLocaleString()} missing {missing.length === 1 ? "song" : "songs"}?</h2>
  <p>These files couldn’t be found during the rescan. Remove them from the library, or keep them marked as missing so you can relink them.</p>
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
  aside { grid-area: side; display: flex; flex-direction: column; min-height: 0; overflow: hidden auto; box-sizing: border-box; padding: 20px 14px 12px; background: linear-gradient(var(--panel)); border-right: 1px solid var(--line); }
  /* Keep the dark end in the corner where it meets the player. */
  :global([data-player=bottom]) aside { background: linear-gradient(to top, var(--panel)); }
  .brand { display: flex; align-items: center; gap: 11px; padding: 0 8px 22px; font-size: 23px; font-weight: 840; font-stretch: 118%; letter-spacing: -.045em; }
  .brand span { overflow: hidden; line-height: 1.1; }
  .brand small { display: block; margin-top: 2px; font-size: 11.5px; font-weight: 520; font-stretch: 100%; letter-spacing: 0; color: var(--faint); }
  @media(max-width: 760px) { .brand { gap: 8px; padding-inline: 2px 0; font-size: 15px; font-stretch: 112%; } }
  .main { display: grid; gap: 7px; flex: none; }
  .main b { margin: -3px 0 -3px auto; min-width: 12px; padding: 2px 7px; border-radius: 99px; text-align: center; font-size: 12px; font-weight: 700; color: var(--on-accent); background: var(--accent); }
  @media(max-height: 800px) { .main { gap: 3px; } }
  @media(max-width: 760px) { .main b { position: absolute; left: 21px; top: 3px; min-width: 9px; margin: 0; padding: 1px 4px; font-size: 10px; } }
  /* The two lists split the space, each leaving what it doesn't need to the other. */
  .section { display: flex; flex-direction: column; flex: 1; min-height: 96px; max-height: max-content; margin-top: 20px; }
  .folders { margin-bottom: auto; }
  .label { display: flex; align-items: center; justify-content: space-between; padding-left: 14px; }
  .label h2 { font-size: 14px; font-stretch: 100%; font-weight: 640; letter-spacing: 0; color: var(--muted); }
  .label button { padding: 7px; }
  .section nav { overflow: auto; flex: 1; min-height: 56px; }
  .folders small { display: block; margin: 6px 14px; white-space: normal; line-height: 1.5; }
  .folder-notice { display: flex; align-items: center; padding: 8px 0 8px 12px; color: var(--warn); font-size: 13px; }
  .folder-notice button { padding: 6px; margin-left: auto; }
  .folder-menu { position: fixed; inset: auto; margin: 0; padding: 6px; border: 1px solid var(--line); border-radius: 14px; background: var(--surface); color: inherit; box-shadow: 0 16px 40px var(--shadow); }
  .folder-menu:popover-open { display: grid; }
  .folder-menu button { width: 100%; justify-content: start; gap: 11px; }
  .foot { justify-content: start; gap: 13px; padding: 10px 14px; font-weight: 540; flex: none; }
  .me { display: flex; align-items: center; gap: 4px; flex: none; margin: 8px 0 5px; padding-top: 11px; border-top: 1px solid color-mix(in srgb, var(--text) 17%, transparent); }
  .gear { flex: none; padding: 10px; border-radius: 50%; }
  .gear :global(svg) { width: 20px; height: 20px; transition: transform .6s var(--out); }
  .gear:hover :global(svg) { transform: rotate(90deg); }
  @media(max-height: 800px) { .me { margin: 4px 0 2px; padding-top: 8px; } }
  @media(max-width: 760px) { .me { gap: 0; } .gear { padding: 7px; } }
  .warn { color: var(--warn); }
  .new { color: var(--live); font-variant-numeric: tabular-nums; }
  .scan { display: flex; align-items: center; flex: none; }
  .ring { flex: 1; min-width: 0; justify-content: start; gap: 12px; padding: 10px 13px; color: var(--text); }
  .ring:disabled { opacity: 1; }
  .ring span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ring svg { width: 20px; height: 20px; flex: none; transform: rotate(-90deg); }
  circle { fill: none; stroke: var(--line); stroke-width: 3; }
  .arc { stroke: var(--accent); stroke-linecap: round; stroke-dasharray: 1; transition: stroke-dashoffset .4s linear; }

  main { grid-area: main; position: relative; display: flex; flex-direction: column; min-height: 0; min-width: 0; }
  .page { flex: 1; min-height: 0; display: flex; flex-direction: column; padding: 22px var(--gutter) 0; }
  .padded { padding: 0 var(--gutter); }
  .album { overflow-y: auto; }
  .album :global(.list) { min-height: 104px; }
  .heading { display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 10px 18px; }
  .heading h1 { min-width: 0; }
  h1, small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  h1 { padding-bottom: 3px; }
  small { color: var(--muted); flex: none; }
  .back { align-self: start; margin: -8px 0 6px -10px; gap: 4px; padding: 7px 12px 7px 6px; }
  .error { display: flex; align-items: center; justify-content: space-between; padding: 6px var(--gutter); color: var(--warn); background: color-mix(in oklab, var(--bg) 84%, var(--warn)); font-size: 14px; }
  .overlay { position: absolute; inset: 0; z-index: 6; background: color-mix(in srgb, var(--bg) 88%, transparent); backdrop-filter: blur(18px); }
</style>
