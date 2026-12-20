<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { commands, type EqCurve_Serialize as EqCurve, type EqError, type EqProfile } from "../bindings";
  import EqResponse from "./EqResponse.svelte";
  import { player } from "../stores/player";
  import Icon from "./Icon.svelte";

  const flat: EqCurve = {
    preamp: 0, bands: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    frequencies: [31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000]
  };
  const errors: Record<EqError, string> = {
    InvalidName: "Choose a name with 1–64 characters.",
    DuplicateName: "That profile name is already in use.",
    InvalidGain: "One or more gains are outside the supported range.",
    InvalidFrequency: "Enter a whole frequency from 20 to 20,000 Hz.",
    MissingProfile: "This profile no longer exists.",
    UnsupportedLayout: "This profile uses a different EQ layout.",
    Storage: "Couldn’t access the saved profiles.",
    Unavailable: "The audio player is unavailable.",
  };
  let panel: HTMLDialogElement;
  let open = $state(false);
  let rate = $derived($player?.output_rate ?? 48000);
  let profiles = $state<EqProfile[]>([]);
  let eq = $derived($player?.eq);
  let selected = $derived(profiles.find(p => p.id === eq?.profile_id));
  let draft = $state.raw<EqCurve | null>(null);
  let curve = $derived(draft ?? eq?.curve ?? flat);
  let dirty = $derived(!!draft || !!eq?.dirty);
  let busy = $state(false);
  let error = $state("");
  let mode = $state<"Save as" | "Rename" | "Delete" | null>(null);
  let name = $state("");
  let pending: EqCurve | null = null;
  let sending: Promise<void> | null = null;

  function report(reason: unknown) {
    error = errors[reason as EqError] ?? "Couldn’t update the equalizer.";
  }

  async function refresh() {
    try { profiles = await commands.listEqProfiles(); } catch (e) { report(e); }
  }

  onMount(() => {
    const listener = listen("eq://profiles_changed", refresh);
    listener.then(refresh).catch(report);
    return () => { void listener.then(stop => stop()).catch(() => {}); };
  });

  // Show the local drag until the same curve arrives from the player.
  $effect(() => {
    if (draft && eq && draft.preamp === eq.curve.preamp &&
        draft.frequencies.every((hz, i) => hz === eq?.curve.frequencies[i]) &&
        draft.bands.every((gain, i) => gain === eq?.curve.bands[i])) draft = null;
  });

  async function drain() {
    try {
      while (pending) {
        const next = pending;
        pending = null;
        await commands.setEqSettings(next);
      }
    } catch (e) {
      pending = draft = null;
      report(e);
    } finally {
      sending = null;
    }
  }

  function change(next: EqCurve) {
    error = "";
    pending = draft = next;
    if (!sending) sending = drain();
  }

  function band(index: number, gain: number) {
    const bands: EqCurve["bands"] = [...curve.bands];
    bands[index] = gain;
    change({ ...curve, bands });
  }

  function frequency(index: number, input: HTMLInputElement) {
    if (!input.validity.valid) {
      input.value = String(curve.frequencies[index]);
      error = errors.InvalidFrequency;
      return;
    }
    const frequencies: EqCurve["frequencies"] = [...curve.frequencies];
    frequencies[index] = input.valueAsNumber;
    change({ ...curve, frequencies });
  }

  async function run(action: () => Promise<unknown>) {
    if (busy) return;
    busy = true;
    error = "";
    try {
      await sending;
      if (error) return;
      await action();
      draft = null;
      mode = null;
    } catch (e) { report(e); }
    finally { busy = false; }
  }

  function submit() {
    if (mode === "Save as") void run(() => commands.saveEqProfile(name));
    if (!selected) return;
    const id = selected.id;
    if (mode === "Rename") void run(() => commands.renameEqProfile(id, name));
    if (mode === "Delete") void run(() => commands.deleteEqProfile(id));
  }

  function db(value: number) {
    return `${value > 0 ? "+" : ""}${value}`;
  }
</script>

<button class="open" class:enabled={eq?.enabled} onclick={() => { open = true; panel.showModal(); }}>
  <Icon name="eq" />Equalizer
</button>

<dialog bind:this={panel} aria-labelledby="eq-title" onclose={() => { open = false; mode = null; error = ""; }}>
  <div class="heading">
    <h2 id="eq-title">Equalizer</h2>
    <button class="toggle" role="switch" aria-label="Enable equalizer" aria-checked={!!eq?.enabled}
      disabled={busy || !eq} onclick={() => run(() => commands.setEqEnabled(!eq?.enabled))}>
      {eq?.enabled ? "On" : "Bypassed"}<span></span>
    </button>
    <button aria-label="Close equalizer" onclick={() => panel.close()}><Icon name="close" /></button>
  </div>

  <div class="profiles">
    <select aria-label="EQ profile" disabled={busy || !!mode} value={eq?.profile_id ?? ""}
      onchange={event => {
        const id = Number(event.currentTarget.value);
        event.currentTarget.value = String(eq?.profile_id ?? "");
        void run(() => commands.loadEqProfile(id));
      }}>
      <option disabled value="">{dirty ? "Custom" : "Flat"}</option>
      {#each profiles as profile (profile.id)}
        <option value={profile.id}>{profile.name}</option>
      {/each}
    </select>
    <button disabled={!selected || busy || !!mode} onclick={() => { name = selected?.name ?? ""; mode = "Rename"; }}>Rename</button>
    <button disabled={!selected || busy || !!mode} onclick={() => mode = "Delete"}>Delete</button>
    {#if dirty}<small>Unsaved changes</small>{/if}
  </div>

  {#if mode}
    <form onsubmit={e => { e.preventDefault(); submit(); }}>
      {#if mode === "Delete"}
        <span>Delete “{selected?.name}”? The current sound will stay active.</span>
      {:else}
        <input aria-label="Profile name" type="text" placeholder="Profile name" bind:value={name} maxlength="64" required />
      {/if}
      <button type="button" disabled={busy} onclick={() => { mode = null; error = ""; }}>Cancel</button>
      <button class="primary" disabled={busy || (mode !== "Delete" && !name.trim())}>{mode}</button>
    </form>
  {/if}
  {#if error}<p role="alert">{error}</p>{/if}

  <div class="editor">
    {#if open}<EqResponse {curve} {rate} />{/if}
    <div class="sliders">
      <div class="bands" class:bypassed={!eq?.enabled}>
        <div class="scale" aria-hidden="true"><span>+12</span><span>0</span><span>−12</span></div>
        {#each curve.frequencies as hz, i}
          {@const gain = curve.bands[i] ?? 0}
          <div class="band">
            <span>{db(gain)}</span>
            <input type="range" min="-12" max="12" step="0.5" value={gain} disabled={busy}
              aria-label="{hz} Hz" aria-valuetext="{db(gain)} dB"
              style:--level="{50 + gain * 100 / 24}%"
              oninput={e => band(i, e.currentTarget.valueAsNumber)} ondblclick={() => band(i, 0)} />
            <input type="number" min="20" max="20000" step="1" required value={hz} disabled={busy}
              aria-label="Band {i+1} frequency in Hz" title="Center frequency in Hz (20–20000)"
              onfocus={e => e.currentTarget.select()} onchange={e => frequency(i, e.currentTarget)}
              onkeydown={e => { if (e.key === "Enter") e.currentTarget.blur(); }} />
          </div>
        {/each}
        <div class="units" aria-hidden="true">dB<span>Hz</span></div>
      </div>
    </div>
  </div>
  {#if curve.frequencies.some(hz => hz >= rate / 2)}
    <p>Bands at or above {rate / 2} Hz are skipped at this output rate.</p>
  {/if}

  <label class="preamp">
    Preamp
    <input type="range" min="-24" max="12" step="0.5" value={curve.preamp ?? 0} disabled={busy}
      aria-label="Preamp" aria-valuetext="{db(curve.preamp ?? 0)} dB"
      oninput={e => change({ ...curve, preamp: e.currentTarget.valueAsNumber })}
      ondblclick={() => change({ ...curve, preamp: 0 })} />
    <span>{db(curve.preamp ?? 0)} dB</span>
  </label>
  <div class="meter" class:hot={$player?.eq_clipping} role="status">
    {#if $player?.eq_clipping}EQ peak above 0 dBFS. Lower the preamp.
    {:else if eq?.enabled}EQ active · Double-click a slider to zero it.
    {:else}Bypassed · Turn on the EQ to hear your changes.{/if}
  </div>
  <div class="actions">
    <button disabled={busy || !!mode} onclick={() => change(flat)}>Reset to flat</button>
    {#if selected && dirty}
      <button disabled={busy || !!mode} onclick={() => run(() => commands.loadEqProfile(selected!.id))}>Revert</button>
    {/if}
    <button disabled={busy || !!mode} onclick={() => { name = ""; mode = "Save as"; }}>Save as…</button>
    <button class="primary" disabled={busy || !!mode || !dirty || !selected} onclick={() => run(() => commands.saveEqProfile(null))}>Save</button>
  </div>
</dialog>

<style>
  .open { margin-left: auto; }
  .open.enabled { color: var(--accent); }
  dialog { width: min(760px, 89vw); max-height: 94vh; box-sizing: border-box; padding: clamp(14px, 2vw, 24px); font: 14px "Segoe UI", sans-serif; letter-spacing: normal; }
  .heading, .toggle, .profiles, form, .actions, .preamp, .meter { display: flex; align-items: center; gap: 8px; }
  .heading { margin-bottom: 10px; }
  .heading h2 { margin-right: auto; font-size: 24px; }
  .toggle span { display: flex; align-items: center; background: #47504c; border-radius: 20px; padding: 3px; width: 30px; }
  .toggle span::after { content: ""; border-radius: 50%; background: white; width: 15px; height: 15px; }
  .toggle[aria-checked=true] span { background: var(--accent); justify-content: end; }
  .toggle[aria-checked=true] span::after { background: #172319; }
  form, .profiles, .actions { flex-wrap: wrap; }
  form { margin-top: 12px; }
  form span { flex: 1; }
  select, input[type=text] { background: #101512; border: 1px solid #39413c; color: inherit; border-radius: 8px; padding: 9px 12px; font: inherit; }
  select { width: min(240px, 45%); }
  input[type=text] { min-width: 100px; flex: 1; }
  small { margin-left: auto; color: #eacd93; font-size: 13px; }
  .editor { background: #111512; border-radius: 12px; margin-block: 12px; }
  .sliders { overflow-x: auto; }
  .bands {
    --length: clamp(90px, 22vh, 195px);
    --gain: var(--accent);
    padding: 8px 8px 12px;
    min-width: 550px;
    display: grid;
    grid-template-columns: 28px repeat(10,minmax(0,1fr)) 22px;
    font: 12px "Segoe UI", sans-serif;
    font-variant-numeric: tabular-nums;
  }
  .bypassed { --gain: #a7b4ac; }
  .band, .scale, .units { display: flex; flex-direction: column; align-items: center; justify-content: space-between; }
  .band { gap: 7px; }
  .band span { color: var(--gain); }
  input[type=number] { box-sizing: border-box; width: calc(100% - 4px); max-width: 56px; text-align: center; padding: 5px 0; background: #1c231f; color: inherit; border: 1px solid #36403a; border-radius: 5px; font: inherit; }
  input[type=number]::-webkit-inner-spin-button { appearance: none; }
  input[type=number]:invalid { border-color: #ff9a77; }
  .scale, .units { color: #96a49b; }
  .scale { align-self: center; height: var(--length); }
  input[type=range] { cursor: pointer; margin: 0; accent-color: var(--accent); }
  .bands input[type=range] { appearance: none; background: transparent; writing-mode: vertical-lr; direction: rtl; width: 24px; height: var(--length); }
  .bands input::-webkit-slider-runnable-track {
    width: 5px; border-radius: 4px;
    background: linear-gradient(to top, #374039 min(50%,var(--level)), var(--gain) min(50%,var(--level)), var(--gain) max(50%,var(--level)), #374039 max(50%,var(--level)));
  }
  .bands input::-webkit-slider-thumb {
    appearance: none; width: 18px; height: 12px; margin-left: -6.5px; background: var(--gain); border-radius: 4px; box-shadow: 0 1px 4px #0008;
  }
  .preamp { gap: 18px; }
  .preamp input { flex: 1; min-width: 60px; }
  .preamp span { width: 64px; text-align: right; font-variant-numeric: tabular-nums; }
  .meter { color: #a6b0ac; font-size: 13px; margin: 10px 0; }
  .meter::before { content: ""; border-radius: 50%; width: 7px; height: 7px; background: currentColor; }
  .hot, p { color: #ff9a77; }
  .actions { border-top: 1px solid #333c36; padding-top: 10px; }
  .actions button:first-child { margin-right: auto; }
  @media(max-width: 600px) {
    .bands { font-size: 11px; padding-inline: 2px; }
    button { padding-inline: 8px; }
  }
</style>
