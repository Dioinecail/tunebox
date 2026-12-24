import { derived, get, readable, writable } from "svelte/store";
import { originals } from "./classics";
import { swatches } from "./covers";
import { looks } from "./looks";
import { still } from "./motion";
import { blend, bytes, hex, hsl, type RGB } from "./palette";
import { player } from "./stores/player";
import { look, saved } from "./theme";

export const visuals = [
  ["ink", "Ink"], ["bokeh", "Bokeh"], ["frost", "Frost"], ["riff", "Riff"], ["orbit", "Orbit"], ["spiral", "Spiral"], ["bars", "Bars"], ["scope", "Scope"],
  ["stars", "Starfield"], ["tunnel", "Tunnel"], ["plasma", "Plasma"],
  ["alchemy", "Alchemy"], ["battery", "Battery"], ["ambience", "Ambience"], ["particle", "Particle"],
  ["plenoptic", "Plenoptic"], ["spikes", "Spikes"], ["thanks", "Thanks"],
  ["blazing", "Blazing Colors"], ["eclectic", "Eclectic Colors"], ["musical", "Musical Colors"],
  ["gforce", "G-Force"], ["celestial", "Celestial"], ["winter", "Winter Wave"],
  ["pixeltrip", "PixelTrip"], ["animator", "Animator"]
] as const;
export type Visual = typeof visuals[number][0];
export const visual = saved("visual", visuals.map(([id]) => id));

const old = (id: Visual) => id in originals || id in looks;
export const groups = [
  { label: "Soulgem", items: visuals.filter(([id]) => !old(id)) },
  { label: "After Windows Media Player", items: visuals.filter(([id]) => old(id)) }
];

export const sources = [["theme", "Theme"], ["original", "Original"], ["cover", "Album cover"], ["random", "Random"]] as const;
/** Where the visualizer gets its colors. */
export const source = saved("visual-colors", sources.map(([id]) => id));

const after = <T>(list: readonly (readonly [T, string])[], id: T) => list[(list.findIndex(([key]) => key === id) + 1) % list.length][0];
export const nextVisual = () => visual.update(id => after(visuals, id));
export const nextSource = () => source.update(id => after(sources, id));

/** The full window shows only the visualizer, without the record and controls. */
export const bare = writable(localStorage.getItem("bare") === "on");
bare.subscribe(on => localStorage.setItem("bare", on ? "on" : "off"));

/** How the full window shows the cover of the playing song. */
export const shape = saved("stage-cover", ["disc", "square"]);
/** What the full window shows beside the record. */
export const beside = saved("stage-beside", ["nothing", "lyrics", "tracks"]);
/** Which songs the tracklist there holds. "album" is the playlist while one plays. */
export const listing = saved("stage-tracks", ["album", "next"]);

/** The visualizer behind the player can be turned off to save battery. */
export const ambient = writable(localStorage.getItem("ambient") !== "off");
ambient.subscribe(on => localStorage.setItem("ambient", on ? "on" : "off"));

function mixed(colors: number[][], shine: number, text: string) {
  return {
    css: colors.map(hex), bytes: colors as RGB[], shine, text,
    linear: colors.map(color => color.map(c => (c / 255) ** 2.2) as RGB),
    /** How colorful the three are, from grey at 0. */
    vivid: Math.max(...colors.map(c => (Math.max(...c) - Math.min(...c)) / 255))
  };
}
export type Inks = ReturnType<typeof mixed>;

function themed() {
  const style = getComputedStyle(document.documentElement);
  return mixed(style.getPropertyValue("--inks").trim().split(/\s+/).map(bytes), Number(style.getPropertyValue("--shine")) || 1, style.getPropertyValue("--text").trim());
}

// Three hues well apart, with one lighter than the rest.
function random() {
  const hue = Math.random() * 360;
  const gap = 70 + Math.random() * 80;
  return [hsl(hue, .9, .6), hsl((hue + gap) % 360, .85, .56), hsl((hue + gap * 2) % 360, .95, .68)];
}

const song = derived(player, $player => $player?.track?.id);

/** The three visualizer colors. They fade when the theme or song changes them. */
export const ink = readable<Inks>(themed(), set => {
  let shown = themed();
  let first = true;
  let frame = 0;
  let turn = 0;
  let drawn: { song: number | undefined; colors: string[] } | undefined;

  function fade(to: Inks) {
    cancelAnimationFrame(frame);
    if (first || get(still)) { first = false; set(shown = to); return; }
    const from = shown;
    const start = performance.now();
    (function step(now: number) {
      const at = Math.min(1, Math.max(0, (now - start) / 700));
      set(shown = at < 1 ? mixed(from.bytes.map((c, i) => blend(c, to.bytes[i], at)), from.shine + (to.shine - from.shine) * at, to.text) : to);
      if (at < 1) frame = requestAnimationFrame(step);
    })(start);
  }
  const stop = derived([source, song, look], values => values).subscribe(async ([from, id]) => {
    const mine = ++turn;
    const base = themed();
    let colors: string[] | undefined;
    if (from === "random") {
      if (!drawn || drawn.song !== id) drawn = { song: id, colors: random() };
      colors = drawn.colors;
    } else {
      drawn = undefined;
      if (from === "cover") colors = await swatches(id);
    }
    if (mine === turn) fade(colors ? mixed(colors.map(bytes), .9, base.text) : base);
  });
  return () => { turn++; stop(); cancelAnimationFrame(frame); };
});
