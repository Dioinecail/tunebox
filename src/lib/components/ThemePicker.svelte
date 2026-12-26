<script lang="ts">
  import { slide } from "svelte/transition";
  import { still } from "../motion";
  import { createTheme, customThemes, inline, theme, themes, wear, type CustomTheme } from "../theme";
  import Icon from "./Icon.svelte";

  const parts = [
    ["bg", "Background"], ["primary", "Primary", "Buttons and links"],
    ["secondary", "Secondary", "Glows and visualizer"], ["accent", "Accent", "What’s playing"]
  ] as const;
  let editing = $derived($customThemes.find(t => t.id === $theme));
  let removed = $state.raw<{ theme: CustomTheme; at: number }>();
  let cards = $derived([...themes.map(t => ({ ...t, style: undefined })), ...$customThemes.map(t => ({ id: t.id, name: t.name.trim() || "Untitled", style: inline(t) }))]);

  function change(part: Partial<CustomTheme>) {
    customThemes.update(list => list.map(t => t.id === $theme ? { ...t, ...part } : t));
  }
  function remove() {
    if (!editing) return;
    removed = { theme: editing, at: $customThemes.indexOf(editing) };
    theme.set("Default");
    customThemes.update(list => list.filter(t => t.id !== removed!.theme.id));
  }
  function restore() {
    const { theme: back, at } = removed!;
    customThemes.update(list => [...list.slice(0, at), back, ...list.slice(at)]);
    theme.set(back.id);
    removed = undefined;
  }
</script>

<fieldset>
  <legend><h3>Theme</h3></legend>
  {#each cards as { id, name, style } (id)}
    <label>
      <input type="radio" name="theme" value={id} checked={$theme === id} onchange={e => wear(id, e.currentTarget.parentElement!)} />
      <span class="mini" data-theme={id} {style} aria-hidden="true">
        <span class="side"><i></i><i></i><i></i></span>
        <span class="head"><i></i><b></b></span>
        <span class="wall"><i></i><i></i><i></i></span>
      </span>
      <span class="name">{name}</span>
    </label>
  {/each}
  <button class="new" onclick={() => { removed = undefined; createTheme(); }}><span class="mini"><Icon name="add" /></span><span class="name">Make your own</span></button>
</fieldset>
{#if editing}
  <div class="editor" transition:slide={{ duration: $still ? 0 : 260 }}>
    <input type="text" aria-label="Theme name" maxlength="24" value={editing.name} oninput={e => change({ name: e.currentTarget.value })} />
    <button title="Delete theme" aria-label="Delete theme" onclick={remove}><Icon name="trash" /></button>
    <div class="colors">
      {#each parts as [part, name, use]}
        <label><input type="color" value={editing[part]} oninput={e => change({ [part]: e.currentTarget.value })} /><span>{name}<small>{use ?? "Behind everything"}</small></span></label>
      {/each}
    </div>
    <p>Text and in-between shades follow these four. If the background is too close to the text, it’s shifted just enough to stay readable.</p>
  </div>
{:else if removed}
  <p class="undo" role="status">Deleted {removed.theme.name || "Untitled"}. <button onclick={restore}>Undo</button></p>
{/if}

<style>
  fieldset { display: grid; grid-template-columns: repeat(auto-fill, minmax(102px, 1fr)); gap: 12px 10px; margin: 0; padding: 0; border: 0; min-width: 0; }
  legend { padding: 0; margin-bottom: 14px; }
  fieldset label, .new { position: relative; display: grid; gap: 7px; min-width: 0; cursor: pointer; }
  fieldset input { position: absolute; inset: 0; margin: 0; opacity: 0; cursor: pointer; }
  /* A small drawing of the app in the theme's own colors. */
  .mini {
    --ring: var(--link);
    display: grid; grid-template: "side head" 34% "side wall" 1fr / 27% 1fr; aspect-ratio: 16 / 10.5; overflow: hidden;
    border-radius: 12px; background: var(--bg); box-shadow: 0 0 0 1px var(--line); transition: transform .4s var(--spring), box-shadow .2s;
  }
  label:hover .mini, .new:hover .mini { transform: translateY(-3px); }
  label:has(:checked) .mini { box-shadow: 0 0 0 2px var(--bg), 0 0 0 4px var(--ring); }
  label:has(:focus-visible) .mini { outline: 2px solid var(--text); outline-offset: 5px; }
  .side { grid-area: side; display: grid; align-content: start; gap: 5px; padding: 9px 6px; background: linear-gradient(var(--panel)); }
  .side i { height: 4px; border-radius: 4px; background: var(--faint); }
  .side i:first-child { background: var(--glow); }
  .head { grid-area: head; display: flex; align-items: center; gap: 5px; padding: 0 7px; background: linear-gradient(90deg, var(--panel)); }
  .head i { width: 13px; aspect-ratio: 1; border-radius: 50%; background: radial-gradient(circle, var(--bg) 14%, var(--secondary) 18%); }
  .head b { flex: 1; height: 4px; border-radius: 4px; background: linear-gradient(90deg, var(--accent) 58%, var(--line) 58%); }
  .wall { grid-area: wall; display: grid; grid-template-columns: repeat(3, 1fr); align-content: center; gap: 5px; padding: 0 7px; }
  .wall i { aspect-ratio: 1; border-radius: 4px; background: var(--raised); }
  .wall i:nth-child(1) { background: var(--primary); }
  .wall i:nth-child(2) { background: var(--accent); }
  .name { font-size: 13px; font-weight: 560; text-align: center; color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  label:has(:checked) .name, .new:hover .name { color: var(--text); font-weight: 700; }
  .new { padding: 0; align-content: start; justify-content: stretch; }
  .new:hover:enabled { background: none; }
  .new .mini { place-items: center; grid-template: none; background: none; box-shadow: none; border: 1.5px dashed var(--faint); box-sizing: border-box; color: var(--text); }

  .editor { display: grid; grid-template-columns: 1fr auto; gap: 14px 10px; margin-top: 18px; padding: 16px; border-radius: 16px; background: var(--raised); }
  .editor input[type=text] { min-width: 0; width: 100%; font-weight: 640; }
  .editor > button { padding: 9px; color: var(--text); }
  .editor > button:hover:enabled { color: var(--warn); background: color-mix(in srgb, var(--warn) 16%, transparent); }
  .colors { grid-column: 1 / -1; display: grid; grid-template-columns: repeat(auto-fit, minmax(128px, 1fr)); gap: 12px; }
  .colors label { display: flex; align-items: center; gap: 10px; font-size: 14px; font-weight: 620; line-height: 1.25; cursor: pointer; }
  small { display: block; color: var(--muted); font-size: 12px; font-weight: 480; }
  input[type=color] { flex: none; width: 40px; height: 40px; padding: 0; border: 0; border-radius: 50%; background: none; cursor: pointer; transition: transform .35s var(--spring); }
  input[type=color]:hover { transform: scale(1.1); }
  input[type=color]::-webkit-color-swatch-wrapper { padding: 0; }
  input[type=color]::-webkit-color-swatch { border: 0; border-radius: 50%; box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--text) 30%, transparent); }
  .editor p { grid-column: 1 / -1; margin: 0; font-size: 13px; }
  .undo { margin: 14px 0 0; font-size: 14px; }
  .undo button { padding: 5px 10px; color: var(--link); }
</style>
