<script lang="ts">
  import { fly, scale } from "svelte/transition";
  import { backOut } from "svelte/easing";
  import { commands, type Progress, type Track_Serialize as Track } from "../bindings";
  import { still } from "../motion";
  import { songs } from "../play";
  import Disc from "./Disc.svelte";
  import Icon from "./Icon.svelte";

  let { phase, progress, revision, busy = false, add, hide, finish }: {
    phase: "empty" | "drop" | "importing" | "done"; progress?: Progress; revision: number; busy?: boolean;
    add?: () => void; hide?: () => void; finish?: () => void;
  } = $props();

  // Reading tags and fingerprinting files each fill half the ring. The song
  // count can grow while a folder is still being counted, so never go back.
  let measured = $derived.by(() => {
    if (phase === "done") return 1;
    if (phase !== "importing" || !progress) return 0;
    if (progress.hashing) return .5 + .5 * (progress.to_hash ? Math.min(1, progress.hashed / progress.to_hash) : 1);
    return progress.total ? .5 * Math.min(1, progress.scanned / progress.total) : 0;
  });
  let portion = $state(0);
  $effect(() => { portion = phase === "importing" || phase === "done" ? Math.max(measured, portion) : 0; });
  let percent = $derived(Math.floor(portion * 100));

  // The label on the record shows whatever song just arrived.
  let latest = $state.raw<Track>();
  $effect(() => {
    void revision;
    if (phase !== "importing" && phase !== "done") { latest = undefined; return; }
    let live = true;
    commands.getTracks({ folder: null, subfolder: "", group: null, query: "", sort: "Added", descending: true, tag_ids: [], match_all: false }, 0, 1)
      .then(([track]) => { if (live && track) latest = track; }, () => {});
    return () => { live = false; };
  });
  $effect(() => {
    if (phase !== "done" || !finish) return;
    const timer = setTimeout(finish, 2600);
    return () => clearTimeout(timer);
  });
</script>

<div class="import" data-phase={phase}>
  <div class="record">
    <svg viewBox="0 0 200 200" aria-hidden="true">
      <defs><linearGradient id="ring" x1="0" y1="1" x2="1" y2="0"><stop stop-color="var(--secondary)" /><stop offset=".5" stop-color="var(--primary)" /><stop offset="1" stop-color="var(--accent)" /></linearGradient></defs>
      <circle class="track" cx="100" cy="100" r="94" pathLength="1" />
      <circle class="arc" cx="100" cy="100" r="94" pathLength="1" style:stroke-dashoffset={1 - portion} class:none={!portion} />
    </svg>
    <div class="disc"><Disc id={latest?.id} playing={phase === "importing" || phase === "done"} seconds={phase === "done" ? 2 : 3.4} /></div>
    {#if phase === "importing"}
      <div class="head" style:transform="rotate({portion}turn)" in:scale={{ duration: $still ? 0 : 400, easing: backOut }}>
        <span style:transform="rotate({-portion}turn)">{progress?.total || portion ? `${percent}%` : "…"}</span>
      </div>
    {/if}
  </div>
  <div class="copy">
    {#key phase}
      <div in:fly={{ y: 16, duration: $still ? 0 : 380, delay: $still ? 0 : 80 }}>
        {#if phase === "empty"}
          <h1>Bring your music in</h1>
          <p>Choose a folder, or drop one anywhere in this window.<br />Soulgem includes songs in subfolders, too.</p>
          <button class="start" disabled={busy} onclick={add}><Icon name="add" />Add music</button>
        {:else if phase === "drop"}
          <h1>{busy ? "One moment" : "Drop it on the deck"}</h1>
          <p>{busy ? "Wait for the library update to finish, then drop again." : "Release to add these folders to your library."}</p>
        {:else if phase === "importing"}
          <h1>{progress?.hashing ? "Checking every file" : "Adding your music"}</h1>
          <p role="status">
            {#if progress?.hashing}{progress.hashed.toLocaleString()} of {songs(progress.to_hash)}
            {:else if progress?.total}{progress.scanned.toLocaleString()} of {songs(progress.total)}
            {:else}Counting songs{/if}
          </p>
          <p class="latest">{#key latest?.id}<span in:fly={{ y: 10, duration: $still ? 0 : 240 }}>{latest ? `${latest.title} · ${latest.artist}` : ""}</span>{/key}</p>
          <button onclick={hide}>Keep browsing</button>
        {:else}
          <h1>Ready to play</h1>
          <p role="status">{progress?.updated ? `${songs(progress.updated)} added.` : "Your library is up to date."}</p>
          <button class="primary" onclick={finish}>Start listening</button>
        {/if}
      </div>
    {/key}
  </div>
</div>

<style>
  .import { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: clamp(14px, 3.4vh, 34px); width: 100%; height: 100%; padding: 20px; box-sizing: border-box; text-align: center; }
  .record { position: relative; width: clamp(150px, 38vh, 330px); aspect-ratio: 1; flex: none; }
  svg { position: absolute; inset: 0; width: 100%; height: 100%; overflow: visible; transform: rotate(-90deg); }
  circle { fill: none; stroke-width: 2.4; stroke-linecap: round; }
  .track { stroke: var(--line); opacity: 0; transition: opacity .5s; }
  .arc { stroke: url(#ring); stroke-dasharray: 1; transition: stroke-dashoffset .5s linear; }
  .arc.none { opacity: 0; }
  [data-phase=importing] .track, [data-phase=done] .track { opacity: 1; }
  .disc { position: absolute; inset: 0; transition: inset .7s var(--spring); filter: drop-shadow(0 26px 40px #000b); }
  [data-phase=importing] .disc { inset: 13%; }
  [data-phase=done] .disc { inset: 6%; }
  [data-phase=drop] .disc { inset: -4%; }
  /* The percentage rides on the end of the arc. */
  .head { position: absolute; inset: 0; transition: transform .5s linear; }
  .head span { position: absolute; top: 3%; left: 50%; margin: -14px 0 0 -25px; width: 50px; box-sizing: border-box; padding: 5px 0; border-radius: 99px; background: var(--accent); color: var(--on-accent); font-size: 13px; font-weight: 760; line-height: 18px; font-variant-numeric: tabular-nums; transition: transform .5s linear; }
  .copy { min-height: 178px; }
  h1 { font-size: clamp(25px, 4.4vh, 38px); font-weight: 820; }
  p { margin: 10px 0 18px; }
  p[role=status] { margin-block: 8px 4px; font-variant-numeric: tabular-nums; }
  [data-phase=done] p { margin-bottom: 18px; }
  .latest { height: 24px; margin: 0 0 14px; color: var(--faint); font-size: 14px; }
  .latest span { display: block; max-width: min(440px, 70vw); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .start { position: relative; padding: 14px 28px; border-radius: 99px; color: var(--text); font-weight: 680; font-size: 15px; background: var(--raised); isolation: isolate; }
  .start::before { content: ""; position: absolute; inset: 0; padding: 1.5px; border-radius: inherit; background: var(--glow); mask: linear-gradient(#000 0 0) content-box exclude, linear-gradient(#000 0 0); }
  .start::after { content: ""; position: absolute; z-index: -1; inset: 60% 10% -14px; background: var(--glow); filter: blur(16px); opacity: .55; transition: opacity .3s, inset .4s var(--out); }
  .start:hover:enabled { background: color-mix(in oklab, var(--raised) 80%, var(--primary)); transform: translateY(-2px); }
  .start:hover::after { opacity: 1; inset: 50% 2% -20px; }
</style>
