import { tick } from "svelte";
import { get, writable } from "svelte/store";
import { still } from "./motion";
import { build, type Colors } from "./palette";

/** Built-in theme ids match the data-theme rules in themes.css. */
export const themes = [
  { id: "Default", name: "Soulgem" },
  { id: "Mono", name: "Monochrome" },
  { id: "Mint", name: "Mint" },
  { id: "Amber", name: "Amber" },
  { id: "Lilac", name: "Lilac" },
  { id: "Navy", name: "Navy" },
  { id: "Clay", name: "Clay" },
  { id: "Paper", name: "Paper" },
  { id: "Sky", name: "Sky" },
  { id: "Linen", name: "Linen" },
  { id: "Sage", name: "Sage" },
  { id: "YouTube", name: "YouTube Music" },
  { id: "Spotify", name: "Spotify" },
  { id: "Apple", name: "Apple Music" },
  { id: "SoundCloud", name: "SoundCloud" },
  { id: "Winamp", name: "Winamp" }
];

export function saved<T extends string>(key: string, options: readonly T[]) {
  const value = localStorage.getItem(key) as T;
  const store = writable(options.includes(value) ? value : options[0]);
  store.subscribe(next => localStorage.setItem(key, next));
  return store;
}

export type CustomTheme = Colors & { id: string; name: string };
const COLOR = /^#[0-9a-f]{6}$/i;
function readCustom(): CustomTheme[] {
  try {
    const list: unknown = JSON.parse(localStorage.getItem("custom-themes") ?? "[]");
    return Array.isArray(list) ? list.filter(t => t && typeof t.id === "string" && typeof t.name === "string" &&
      [t.bg, t.primary, t.secondary, t.accent].every(c => COLOR.test(c))) : [];
  } catch {
    return [];
  }
}
export const customThemes = writable(readCustom());
// The two colors saved by the earlier color pickers become a theme of their own.
const [main, picked] = ["theme.main", "theme.accent"].map(key => localStorage.getItem(key) ?? "");
if (localStorage.getItem("theme") === "Custom" && COLOR.test(main) && COLOR.test(picked) && !get(customThemes).some(t => t.id === "Custom")) {
  customThemes.update(list => [...list, { id: "Custom", name: "Custom", bg: main, primary: picked, secondary: picked, accent: picked }]);
}
export const theme = saved("theme", [...themes, ...get(customThemes)].map(t => t.id));

/** Counts up after the colors on screen change, for anything drawn on a canvas. */
export const look = writable(0);
let set: string[] = [];
function dress() {
  const root = document.documentElement;
  const id = get(theme);
  const custom = get(customThemes).find(t => t.id === id);
  root.dataset.theme = id;
  set.forEach(name => root.style.removeProperty(name));
  const properties = custom ? Object.entries(build(custom)) : [];
  set = properties.map(([name, value]) => { root.style.setProperty(name, value); return name; });
  look.update(n => n + 1);
}
theme.subscribe(dress);
customThemes.subscribe(list => { localStorage.setItem("custom-themes", JSON.stringify(list)); dress(); });

/** The colors of a theme as an inline style, for its card in Settings. */
export const inline = (colors: Colors) => Object.entries(build(colors)).map(([name, value]) => `${name}:${value}`).join(";");

/** Switch themes, spreading the new colors out from the given element. */
export function wear(id: string, from: Element) {
  if (get(still) || !document.startViewTransition) return theme.set(id);
  const box = from.getBoundingClientRect();
  const x = box.x + box.width / 2;
  const y = box.y + box.height / 2;
  const reach = Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight - y));
  const change = document.startViewTransition(async () => { theme.set(id); await tick(); });
  change.ready.then(() => document.documentElement.animate(
    { clipPath: [`circle(0 at ${x}px ${y}px)`, `circle(${reach}px at ${x}px ${y}px)`] },
    { duration: 620, easing: "cubic-bezier(.32, .72, 0, 1)", pseudoElement: "::view-transition-new(root)" }
  ), () => { /* Another change replaced this one. */ });
}

/** Start a new theme from the colors on screen. */
export function createTheme() {
  const style = getComputedStyle(document.documentElement);
  const color = (name: string) => style.getPropertyValue(name).trim();
  const list = get(customThemes);
  const id = `custom-${Date.now().toString(36)}`;
  let number = 1;
  const name = () => number > 1 ? `My theme ${number}` : "My theme";
  while (list.some(t => t.name === name())) number++;
  customThemes.set([...list, { id, name: name(), bg: color("--bg"), primary: color("--primary"), secondary: color("--secondary"), accent: color("--accent") }]);
  theme.set(id);
  return id;
}
