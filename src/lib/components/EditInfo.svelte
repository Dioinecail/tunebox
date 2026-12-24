<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { commands, type CoverPreview, type EditFailure, type TrackDetail_Serialize as Detail } from "../bindings";
  import { dialog, places } from "../desk";
  import { blocked, edit, fields, numeric, problems, values, write, type Field, type Values } from "../edits";
  import { songs as amount } from "../play";
  import { measure, source } from "../previews";
  import Cover from "./Cover.svelte";
  import CoverSearch from "./CoverSearch.svelte";
  import Icon from "./Icon.svelte";
  import Sheet from "./Sheet.svelte";

  let { ids, cover: finding = false, done, closed }: { ids: number[]; cover?: boolean; done?: () => void; closed: () => void } = $props();
  /** More songs than this are only edited together. */
  const LISTED = 200;
  let sheet: Sheet;
  let songs = $state.raw<Detail[]>();
  let now = $state.raw<Values[]>([]);
  let error = $state("");
  let form = $state<Partial<Values>>({});
  // Fields whose songs disagree. They stay as they are until typed in.
  let mixed = $state<Field[]>([]);
  let clear = $state<Field[]>([]);
  let own = $state<{ title: string; track_no: string }[]>([]);
  let searching = $state(untrack(() => finding));
  let picture = $state.raw<CoverPreview | "remove">();
  let written = $state<number>();
  let failures = $state.raw<EditFailure[]>([]);

  let one = $derived(songs?.length === 1);
  let absent = $derived(songs ? ids.length - songs.length : 0);
  let common = $derived((Object.keys(fields) as Field[]).filter(f => one || (f !== "title" && f !== "track_no")));
  onMount(() => {
    void (async () => {
      try {
        const all = (await commands.getDetails(ids)).filter(s => !s.track.missing);
        now = all.map(values);
        const start: Partial<Values> = {};
        for (const field of Object.keys(fields) as Field[]) {
          const same = now.every(v => v[field] === now[0][field]);
          start[field] = same ? now[0]?.[field] ?? "" : "";
          if (!same) mixed.push(field);
        }
        form = start;
        own = now.map(({ title, track_no }) => ({ title, track_no }));
        songs = all;
      } catch { error = "Couldn’t load these songs. Close and try again."; }
    })();
    const listener = listen<number>("library://edit_progress", event => { if (written !== undefined) written = event.payload; });
    return () => { void listener.then(stop => stop()); };
  });

  const wrong = (field: Field, value: string) => numeric(field) && !/^\d{0,4}$/.test(value.trim());
  let invalid = $derived(common.some(f => wrong(f, form[f] ?? "")) || own.some(o => wrong("track_no", o.track_no)));
  let edits = $derived((songs ?? []).map((song, i) => {
    const next: Partial<Values> = {};
    for (const field of common) {
      if (clear.includes(field)) next[field] = "";
      else if (!mixed.includes(field) || form[field]) next[field] = form[field];
    }
    if (!one && songs!.length <= LISTED) Object.assign(next, own[i]);
    return edit(song.track.id, now[i], next);
  }));
  let count = $derived(picture ? songs?.length ?? 0 : edits.filter(Boolean).length);
  let title = $derived(!songs ? "Edit file tags" : one ? "Edit file tags" : `Edit file tags of ${amount(songs.length)}`);

  async function choose() {
    error = "";
    try { picture = await commands.pickCover() ?? picture; }
    catch { error = "This picture can’t be used. Choose a JPEG, PNG, WebP, BMP or GIF up to 16 MB."; }
  }
  async function save() {
    if (!songs || invalid || !count) return;
    error = "";
    written = 0;
    const list = edits.flatMap((e, i) => e ? [e] : picture ? [{ id: songs![i].track.id }] : []);
    try {
      failures = await write(list, picture === "remove" ? "Remove" : picture ? { Set: picture.hash } : "Keep");
      done?.();
      if (failures.length) return;
      for (const [field, kind] of [["album", "Album"], ["artist", "Artist"], ["genre", "Genre"]] as const) {
        const to = form[field]?.trim();
        if (to && !mixed.includes(field) && to !== now[0][field]) places.renamed(kind, now[0][field], to);
      }
      sheet.shut();
    } catch (e) { error = blocked(e); }
    finally { written = undefined; }
  }
  function toggleClear(field: Field) {
    form[field] = "";
    clear = clear.includes(field) ? clear.filter(f => f !== field) : [...clear, field];
  }
</script>

<Sheet bind:this={sheet} {closed} {title} width={760} locked={written !== undefined} note="Written into the audio files, so every other player sees them too.">
  {#if songs?.length}
    <div class="top">
      <div class="cover">
        <div class="art">
          {#if picture === "remove"}<span class="none"><Icon name="Album" /></span>
          {:else if picture}<img src={source(picture)} alt="New cover" />
          {:else}<Cover id={songs[0].track.id} large tile fallback="Album" />{/if}
        </div>
        <small>{picture === "remove" ? "The cover will be removed" : picture ? `New cover · ${measure(picture)}` : one ? "Cover" : "Cover for all of them"}</small>
        <button class:on={searching} aria-expanded={searching} onclick={() => searching = !searching}><Icon name="search" />Search online</button>
        <button onclick={choose}><Icon name="folder" />From a file…</button>
        {#if picture}<button onclick={() => picture = undefined}><Icon name="refresh" />Undo</button>
        {:else}<button onclick={() => picture = "remove"}><Icon name="trash" />Remove cover</button>{/if}
      </div>
      <form id="edit-info" class="fields" onsubmit={e => { e.preventDefault(); void save(); }}>
        {#each common as field (field)}
          <div class="slot" class:short={numeric(field)}>
            <label class="field">{fields[field]}
              <input type="text" inputmode={numeric(field) ? "numeric" : undefined} aria-invalid={wrong(field, form[field] ?? "")}
                placeholder={clear.includes(field) ? (numeric(field) ? "Empty" : "Will be empty") : mixed.includes(field) ? (numeric(field) ? "Mixed" : "Several values") : ""}
                bind:value={form[field]} oninput={() => clear = clear.filter(f => f !== field)} />
            </label>
            {#if mixed.includes(field) && !form[field]}
              <button type="button" class="clear" onclick={() => toggleClear(field)}>{clear.includes(field) ? "Keep" : "Clear"}</button>
            {/if}
          </div>
        {/each}
      </form>
    </div>
    {#if searching}
      <section>
        <h3>Search for a cover</h3>
        <CoverSearch album={form.album || now[0].album} artist={form.album_artist || form.artist || now[0].artist} count={songs.length} choose={cover => { picture = cover; searching = false; }} />
      </section>
    {/if}
    {#if !one && songs.length <= LISTED}
      <section>
        <h3>Numbers and titles</h3>
        <div class="songs">
          {#each songs as song, i (song.track.id)}
            <input class="number" type="text" inputmode="numeric" aria-label="Track number of {song.track.title}" aria-invalid={wrong("track_no", own[i].track_no)} placeholder="–" bind:value={own[i].track_no} />
            <input type="text" aria-label="Title of {song.track.title}" bind:value={own[i].title} />
          {/each}
        </div>
      </section>
    {/if}
    {#if absent}<p>{absent === 1 ? "One missing song is" : `${absent} missing songs are`} left out.</p>{/if}
  {:else if songs}<p>These files are missing. Rescan or relink them first.</p>
  {:else if !error}<p class="wait">Reading the tags…</p>{/if}
  {#if failures.length}
    <div class="failures" role="alert" {@attach node => node.scrollIntoView({ block: "nearest" })}>
      <strong>{failures.length === 1 ? "One song wasn’t changed" : `${failures.length} songs weren’t changed`}</strong>
      <ul>{#each failures.slice(0, 20) as { id, title, problem } (id)}<li>{title}: {problems[problem]}</li>{/each}</ul>
      {#if failures.length > 20}<p>And {failures.length - 20} more.</p>{/if}
    </div>
  {/if}
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  {#snippet footer()}
    {#if written !== undefined && songs}
      <progress max={count} value={written}></progress><span>{written} of {amount(count)}</span>
    {:else}
      <button class="auto" disabled={!songs?.length} onclick={() => dialog.set({ at: "match", ids, done })}><Icon name="wand" />Auto tag</button>
      {#if invalid}<span class="error">Use whole numbers up to 9999.</span>{/if}
      <button onclick={() => sheet.shut()}>Cancel</button>
    {/if}
    <button class="primary" form="edit-info" disabled={!count || invalid || written !== undefined}>{count > 1 ? `Save ${amount(count)}` : "Save"}</button>
  {/snippet}
</Sheet>

<style>
  .top { display: grid; grid-template-columns: 184px minmax(0, 1fr); gap: 28px; }
  .cover { display: grid; align-content: start; }
  .cover button { justify-content: start; padding: 7px 10px; }
  .cover button.on { color: var(--link); background: var(--raised); }
  .art { aspect-ratio: 1; border-radius: 16px; overflow: hidden; box-shadow: 0 16px 36px -18px #000; }
  .art img { display: block; width: 100%; height: 100%; object-fit: cover; }
  .none { display: grid; place-items: center; height: 100%; color: var(--muted); background: var(--raised); }
  small { margin: 8px 0 6px; color: var(--muted); font-size: 13px; }
  .fields { display: grid; grid-template-columns: repeat(6, minmax(0, 1fr)); align-content: start; gap: 12px; }
  .slot { position: relative; grid-column: span 6; }
  .slot.short { grid-column: span 2; }
  .clear { position: absolute; right: 4px; bottom: 4px; padding: 7px 10px; color: var(--link); font-size: 13px; }
  [aria-invalid=true] { border-color: var(--warn) !important; }
  section { margin-top: 24px; padding-top: 18px; border-top: 1px solid var(--line); }
  h3 { margin-bottom: 14px; font-size: 16px; }
  .songs { display: grid; grid-template-columns: 58px minmax(0, 1fr); gap: 6px 8px; }
  .songs input { padding-block: 8px; }
  .number { text-align: center; font-variant-numeric: tabular-nums; }
  p { font-size: 14px; }
  .error { color: var(--warn); }
  .failures { margin-top: 18px; padding: 14px 18px; border-radius: 14px; background: color-mix(in oklab, var(--bg) 86%, var(--warn)); color: var(--warn); font-size: 14px; }
  ul { margin: 6px 0 0; padding-left: 18px; }
  .auto { margin-right: auto; color: var(--link); }
  progress { flex: 1; accent-color: var(--primary); }
  @media(max-width: 640px) { .top { grid-template-columns: 1fr; } .art { width: 130px; } }
</style>
