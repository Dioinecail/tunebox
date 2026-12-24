<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { commands, type EqCurve_Serialize as EqCurve, type EqError, type EqProfile } from "../bindings";
  import EqResponse, { bandColor, DEFAULT_Q } from "./EqResponse.svelte";
  import { player } from "../stores/player";
  import Icon from "./Icon.svelte";

  const flat: EqCurve = {
    preamp: 0, bands: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    frequencies: [31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000],
    q: Array(10).fill(DEFAULT_Q) as EqCurve["q"],
    highpass: { enabled: false, frequency: 20, q: DEFAULT_Q },
    lowpass: { enabled: false, frequency: 20000, q: DEFAULT_Q }
  };
  const passes = ["highpass", "lowpass"] as const;
  type Pass = typeof passes[number];
  const errors: Record<EqError, string> = {
    InvalidName: "Choose a name with 1–64 characters.",
    DuplicateName: "That profile name is already in use.",
    InvalidGain: "One or more gains are outside the supported range.",
    InvalidFrequency: "Enter a whole frequency from 20 to 20,000 Hz.",
    InvalidQ: "Enter a Q from 0.1 to 10 with up to two decimal places.",
    MissingProfile: "This profile no longer exists.",
    UnsupportedLayout: "This profile uses a different EQ layout.",
    Storage: "Couldn’t access the saved profiles.",
    Unavailable: "The audio player is unavailable.",
  };
  let panel: HTMLDialogElement;
  let open = $state(false);
  let showBands = $state(localStorage.getItem("eq.showBands") === "true");
  $effect(() => localStorage.setItem("eq.showBands", String(showBands)));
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
        draft.q.every((q, i) => q === eq?.curve.q[i]) &&
        draft.bands.every((gain, i) => gain === eq?.curve.bands[i]) &&
        passes.every(key => draft?.[key].enabled === eq?.curve[key].enabled &&
          draft?.[key].frequency === eq?.curve[key].frequency &&
          draft?.[key].q === eq?.curve[key].q)) draft = null;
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

  function sharpness(index: number, input: HTMLInputElement) {
    if (!input.validity.valid) {
      input.value = (curve.q[index] ?? DEFAULT_Q).toFixed(2);
      error = errors.InvalidQ;
      return;
    }
    const q: EqCurve["q"] = [...curve.q];
    q[index] = input.valueAsNumber;
    change({ ...curve, q });
  }

  function editPass(key: Pass, field: "frequency" | "q", input: HTMLInputElement) {
    if (!input.validity.valid) {
      input.value = String(curve[key][field]);
      error = field === "q" ? errors.InvalidQ : errors.InvalidFrequency;
      return;
    }
    change({ ...curve, [key]: { ...curve[key], [field]: input.valueAsNumber } });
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
    <button class="toggle show-bands" type="button" role="switch" aria-checked={showBands}
      title="Dashed curves show each boost or cut without preamp. The solid line is the combined response."
      onclick={() => showBands = !showBands}>
      Show individual bands<span></span>
    </button>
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
    {#if open}<EqResponse {curve} {rate} {change} {showBands} disabled={busy} />{/if}
    <div class="passes">
      {#each passes as key, i}
        {@const filter = curve[key]}
        {@const name = i === 0 ? "High-pass" : "Low-pass"}
        <div class="pass">
          <button type="button" class="toggle" role="switch" aria-checked={filter.enabled}
            title={i === 0 ? "Cut frequencies below the cutoff" : "Cut frequencies above the cutoff"}
            style:color={showBands && filter.enabled ? bandColor(10 + i) : undefined}
            disabled={busy} onclick={() => change({ ...curve, [key]: { ...filter, enabled: !filter.enabled } })}>
            {name}<span></span>
          </button>
          <label><input type="number" min="20" max="20000" step="1" required disabled={busy}
            value={filter.frequency} aria-label="{name} cutoff in Hz"
            onfocus={e => e.currentTarget.select()} onchange={e => editPass(key, "frequency", e.currentTarget)}
            onkeydown={e => { if (e.key === "Enter") e.currentTarget.blur(); }} /> Hz</label>
          <label>Q <input type="number" min="0.1" max="10" step="0.01" required disabled={busy}
            value={(filter.q ?? DEFAULT_Q).toFixed(2)} aria-label="{name} Q" title="Resonance at cutoff in dB (0.1–10)"
            onfocus={e => e.currentTarget.select()} onchange={e => editPass(key, "q", e.currentTarget)}
            onkeydown={e => { if (e.key === "Enter") e.currentTarget.blur(); }} /></label>
        </div>
      {/each}
    </div>
    <div class="sliders">
      <div class="bands" class:bypassed={!eq?.enabled}>
        <div class="scale" aria-hidden="true"><span>+12</span><span>0</span><span>−12</span></div>
        {#each curve.frequencies as hz, i}
          {@const gain = curve.bands[i] ?? 0}
          <div class="band">
            <span style:color={showBands ? bandColor(i) : undefined}>{db(gain)}</span>
            <input type="range" min="-12" max="12" step="0.5" value={gain} disabled={busy}
              aria-label="{hz} Hz" aria-valuetext="{db(gain)} dB"
              style:--level="{50 + gain * 100 / 24}%"
              oninput={e => band(i, e.currentTarget.valueAsNumber)} ondblclick={() => band(i, 0)} />
            <input type="number" min="20" max="20000" step="1" required value={hz} disabled={busy}
              aria-label="Band {i+1} frequency in Hz" title="Center frequency in Hz (20–20000)"
               onfocus={e => e.currentTarget.select()} onchange={e => frequency(i, e.currentTarget)}
               onkeydown={e => { if (e.key === "Enter") e.currentTarget.blur(); }} />
            <input type="number" min="0.1" max="10" step="0.01" required disabled={busy}
              value={(curve.q[i] ?? DEFAULT_Q).toFixed(2)}
              aria-label="Band {i+1} sharpness (Q)" title="Q: 0.1 (broad) to 10 (sharp)"
              onfocus={e => e.currentTarget.select()} onchange={e => sharpness(i, e.currentTarget)}
              onkeydown={e => { if (e.key === "Enter") e.currentTarget.blur(); }} />
          </div>
        {/each}
        <div class="units" aria-hidden="true">dB<span>Hz</span><span>Q</span></div>
      </div>
    </div>
    <div class="hint">Drag diamonds for cutoff, dots for frequency and gain. Scroll over either to change Q.</div>
  </div>
  {#if curve.frequencies.some(hz => hz >= rate / 2) || passes.some(key => curve[key].enabled && curve[key].frequency >= rate / 2)}
    <p>Filters at or above {rate / 2} Hz are skipped at this output rate.</p>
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
  .heading { margin-bottom: 10px; flex-wrap: wrap; }
  .heading h2 { margin-right: auto; font-size: 24px; }
  .toggle span { display: flex; align-items: center; background: var(--track); border-radius: 20px; padding: 3px; width: 30px; }
  .toggle span::after { content: ""; border-radius: 50%; background: white; width: 15px; height: 15px; }
  .toggle[aria-checked=true] span { background: var(--accent-fill); justify-content: end; }
  .toggle[aria-checked=true] span::after { background: var(--on-accent); }
  form, .profiles, .actions { flex-wrap: wrap; }
  form { margin-top: 12px; }
  form span { flex: 1; }
  select, input[type=text] { background: var(--main); border: 1px solid var(--border); color: inherit; border-radius: 8px; padding: 9px 12px; font: inherit; }
  select { width: min(240px, 45%); }
  input[type=text] { min-width: 100px; flex: 1; }
  small { margin-left: auto; color: var(--warning); font-size: 13px; }
  .editor { background: var(--main); border-radius: 12px; margin-block: 12px; }
  .passes { display: flex; justify-content: space-between; gap: 4px 12px; flex-wrap: wrap; padding: 2px 12px; }
  .pass, .pass label { display: flex; align-items: center; gap: 5px; }
  .pass { gap: 12px; font-size: 12px; color: var(--muted); }
  .pass .toggle { font-size: 13px; padding: 6px 4px; }
  .pass input[type=number] { width: 54px; }
  .sliders { overflow-x: auto; }
  .bands {
    --length: clamp(90px, 18vh, 195px);
    --gain: var(--accent);
    padding: 8px 8px 12px;
    min-width: 550px;
    display: grid;
    grid-template-columns: 28px repeat(10,minmax(0,1fr)) 22px;
    font: 12px "Segoe UI", sans-serif;
    font-variant-numeric: tabular-nums;
  }
  .bypassed { --gain: var(--muted); }
  .band, .scale, .units { display: flex; flex-direction: column; align-items: center; justify-content: space-between; }
  .band { gap: 7px; }
  .band span { color: var(--gain); }
  input[type=number] { box-sizing: border-box; width: calc(100% - 4px); max-width: 56px; text-align: center; padding: 5px 0; background: var(--field); color: inherit; border: 1px solid var(--border); border-radius: 5px; font: inherit; }
  input[type=number]::-webkit-inner-spin-button { appearance: none; }
  input[type=number]:invalid { border-color: var(--error); }
  .scale, .units { color: var(--muted); }
  .scale { margin-top: 22px; height: var(--length); }
  .units { gap: 7px; }
  .units span { line-height: 27px; }
  .units span:first-child { margin-top: auto; }
  .hint { color: var(--muted); padding: 0 12px 10px; text-align: center; font-size: 12px; }
  input[type=range] { cursor: pointer; margin: 0; accent-color: var(--accent); }
  .bands input[type=range] { appearance: none; background: transparent; writing-mode: vertical-lr; direction: rtl; width: 24px; height: var(--length); }
  .bands input::-webkit-slider-runnable-track {
    width: 5px; border-radius: 4px;
    background: linear-gradient(to top, var(--border) min(50%,var(--level)), var(--gain) min(50%,var(--level)), var(--gain) max(50%,var(--level)), var(--border) max(50%,var(--level)));
  }
  .bands input::-webkit-slider-thumb {
    appearance: none; width: 18px; height: 12px; margin-left: -6.5px; background: var(--gain); border-radius: 4px; box-shadow: 0 1px 4px #0008;
  }
  .preamp { gap: 18px; }
  .preamp input { flex: 1; min-width: 60px; }
  .preamp span { width: 64px; text-align: right; font-variant-numeric: tabular-nums; }
  .meter { color: var(--muted); font-size: 13px; margin: 10px 0; }
  .meter::before { content: ""; border-radius: 50%; width: 7px; height: 7px; background: currentColor; }
  .hot, p { color: var(--error); }
  .actions { border-top: 1px solid var(--line); padding-top: 10px; }
  .actions button:first-child { margin-right: auto; }
  @media(max-height: 740px) {
    dialog { padding-block: 12px; }
    .heading { margin-bottom: 4px; }
    .editor { margin-block: 6px; }
    .bands { --length: clamp(80px, 14vh, 104px); padding-block: 4px 8px; }
    .meter { margin-block: 6px; }
    .actions { padding-top: 6px; }
  }
  @media(max-width: 600px) {
    .bands { font-size: 11px; padding-inline: 2px; }
    button { padding-inline: 8px; }
  }
</style>
