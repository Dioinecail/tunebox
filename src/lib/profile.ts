import { convertFileSrc } from "@tauri-apps/api/core";
import { get, writable } from "svelte/store";
import { commands, type Day } from "./bindings";
import { warn } from "./desk";
import { isEffect, isShape, type Effect, type Shape } from "./letters";
import { isRim, type Rim } from "./rims";
import { isScene, type Scene } from "./scenery";
import { saved } from "./theme";

/** The parts of the profile page, with the widths each one can take. */
export const parts = {
  plays: { name: "Plays", widths: [1, 2], rows: 4 },
  time: { name: "Listening time", widths: [1, 2], rows: 4 },
  streak: { name: "Streak", widths: [1, 2], rows: 4 },
  heard: { name: "Library heard", widths: [1, 2], rows: 4 },
  recaps: { name: "Recaps", widths: [4, 2], rows: 8 },
  badges: { name: "Achievements", widths: [2, 4], rows: 6 },
  artists: { name: "Top artists", widths: [2, 4], rows: 8 },
  songs: { name: "Top songs", widths: [2, 4], rows: 8 },
  albums: { name: "Top albums", widths: [2, 4], rows: 6 },
  calendar: { name: "Your year", widths: [4, 2], rows: 6 },
  clock: { name: "Time of day", widths: [1, 2], rows: 6 },
  genres: { name: "Genres", widths: [1, 2], rows: 6 },
  moments: { name: "Moments", widths: [1, 2], rows: 6 },
  weekdays: { name: "Weekdays", widths: [1, 2], rows: 5 },
  decades: { name: "Decades", widths: [1, 2], rows: 5 }
} as const satisfies Record<string, { name: string; widths: readonly number[]; rows: number }>;
export type Part = keyof typeof parts;
export type Tile = { id: Part; width: number };

/** What can be behind the name, besides a picture. */
export const banners = [
  ["covers", "Album covers"], ["records", "Records"], ["favorite", "Favorite album"], ["colors", "Theme colors"],
  ["waves", "Waves"], ["stars", "Night sky"], ["sunset", "Sunset"], ["dots", "Halftone"]
] as const;
export type Banner = typeof banners[number][0] | Scene | "picture";

const usual: Tile[] = [
  { id: "recaps", width: 4 },
  { id: "plays", width: 1 }, { id: "time", width: 1 }, { id: "streak", width: 1 }, { id: "heard", width: 1 },
  { id: "artists", width: 2 }, { id: "songs", width: 2 }, { id: "badges", width: 4 }, { id: "albums", width: 4 }, { id: "calendar", width: 4 },
  { id: "clock", width: 1 }, { id: "genres", width: 2 }, { id: "moments", width: 1 },
  { id: "weekdays", width: 2 }, { id: "decades", width: 2 }
];
/** The square part of the picture to show, in shares of its width and height. */
export type Crop = { x: number; y: number; w: number; h: number };
/** The point of a wide picture that stays in view, in shares, and how much larger it is drawn. */
export type Spot = { x: number; y: number; zoom: number };
export const MIDDLE: Spot = { x: .5, y: .4, zoom: 1 };
/** Where the colors of the name or the frame come from. */
export const tints = ["theme", "cover", "own"] as const;
export type Tint = typeof tints[number];
/** Ready-made colors. The first one counts most. */
export const mixes = [
  ["#f2f4fb", "#aab4cc", "#dfe6ff"], ["#25e56b", "#b4ff5e", "#00b7a8"], ["#1e9cf0", "#6fe0ff", "#5b5bff"], ["#c026ff", "#ff6ad5", "#6a5cff"], ["#e3064f", "#ff7a8c", "#8a2be2"],
  ["#ff4a22", "#ffb02e", "#e0115f"], ["#d1ad10", "#ffe36b", "#e07a10"], ["#ff6fb5", "#ffc2dd", "#b98cff"], ["#5ff0c0", "#c8ffe9", "#2fa8ff"], ["#ff7a3d", "#ff3d81", "#7b2ff7"],
  ["#0fb5c9", "#9af7e8", "#2b6bff"], ["#a9a4ff", "#ffd1f7", "#74e2ff"], ["#ffe94a", "#7dff6a", "#ff9d2e"]
];
/** The colors to draw with. Those of the theme need nothing. */
export const inksOf = (tint: Tint, colors: string[], cover?: string[]) => tint === "own" ? colors : tint === "cover" ? cover : undefined;
/** Three colors in place of the theme's, as a style for the element around. */
export const dyed = (inks?: string[]) => inks && `--primary:${inks[0]};--secondary:${inks[1]};--accent:${inks[2]}`;
/** Badges beside the name. Without a choice, the latest ones. */
export const PINS = 6;
const fresh = () => ({
  name: "", about: "", picture: "", image: "", banner: "covers" as Banner, tiles: usual,
  crop: undefined as Crop | undefined, rim: "plain" as Rim, effect: "plain" as Effect, shape: "wide" as Shape,
  tint: "theme" as Tint, colors: ["#5b8cff", "#ff4d7a", "#d4ff4f"], pace: 1, weight: 860, pins: undefined as string[] | undefined,
  // The frame has colors of its own.
  rimTint: "theme" as Tint, rimColors: ["#5b8cff", "#ff4d7a", "#d4ff4f"],
  spot: MIDDLE,
  // How pictures used before were placed, by their file.
  crops: {} as Record<string, Crop>, spots: {} as Record<string, Spot>
});
export type Profile = ReturnType<typeof fresh>;
type Kept = Omit<Profile, "name" | "about" | "picture" | "image">;

/** Who is listening, and how they like their page. */
export const profile = writable<Profile>(fresh());

const isCrop = (crop: unknown): crop is Crop => {
  if (!crop || typeof crop !== "object") return false;
  const { x, y, w, h } = crop as Crop;
  return [x, y, w, h].every(value => typeof value === "number" && value >= 0 && value <= 1) && w > .01 && h > .01 && x + w < 1.001 && y + h < 1.001;
};
const isSpot = (spot: unknown): spot is Spot => {
  if (!spot || typeof spot !== "object") return false;
  const { x, y, zoom } = spot as Spot;
  return [x, y].every(value => typeof value === "number" && value >= 0 && value <= 1) && typeof zoom === "number" && zoom >= 1 && zoom <= 6;
};
const isMix = (colors: unknown): colors is string[] => Array.isArray(colors) && colors.length === 3 && colors.every(color => typeof color === "string" && /^#[0-9a-f]{6}$/i.test(color));
const isTint = (tint: unknown): tint is Tint => tints.some(known => known === tint);
const only = <T>(all: unknown, is: (one: unknown) => one is T) => Object.fromEntries(Object.entries(all && typeof all === "object" ? all : {}).filter((entry): entry is [string, T] => is(entry[1])).slice(-9));
// Pages arranged before these existed don't know them yet.
const first = (Object.keys(parts) as Part[]).filter(id => id !== "recaps" && id !== "badges");

function read(text: string | null): Kept {
  const { name: _, about: __, picture: ___, image: ____, ...plain } = fresh();
  const number = (value: unknown, least: number, most: number, usual: number) => typeof value === "number" && value >= least && value <= most ? value : usual;
  try {
    const kept = JSON.parse(text ?? "null");
    if (!kept || !Array.isArray(kept.tiles)) return plain;
    const seen = new Set<string>();
    const mine: Tile[] = kept.tiles.filter((tile: Tile) => tile && Object.hasOwn(parts, tile.id) && !seen.has(tile.id) && seen.add(tile.id))
      .map(({ id, width }: Tile) => ({ id, width: (parts[id].widths as readonly number[]).includes(width) ? width : parts[id].widths[0] }));
    // Something new goes where it usually is, once. After that it can be hidden.
    const known: string[] = Array.isArray(kept.known) ? kept.known : first;
    usual.forEach((tile, i) => { if (!known.includes(tile.id) && !seen.has(tile.id)) mine.splice(Math.min(i, mine.length), 0, tile); });
    const tint = isTint(kept.tint) ? kept.tint : plain.tint, colors = isMix(kept.colors) ? kept.colors : plain.colors;
    const effect = isEffect(kept.effect) ? kept.effect : plain.effect;
    // The name and the frame used to share their colors, and plain letters had none.
    const apart = isTint(kept.rimTint);
    return {
      banner: kept.banner === "picture" || banners.some(([id]) => id === kept.banner) || isScene(kept.banner) ? kept.banner : plain.banner, tiles: mine,
      spot: isSpot(kept.spot) ? kept.spot : plain.spot, crops: only(kept.crops, isCrop), spots: only(kept.spots, isSpot),
      rimTint: apart ? kept.rimTint : tint, rimColors: isMix(kept.rimColors) ? kept.rimColors : colors,
      crop: isCrop(kept.crop) ? kept.crop : undefined, rim: isRim(kept.rim) ? kept.rim : plain.rim, effect, shape: isShape(kept.shape) ? kept.shape : plain.shape,
      tint: apart || effect !== "plain" ? tint : plain.tint, colors, pace: number(kept.pace, 0, 3, plain.pace), weight: number(kept.weight, 100, 900, plain.weight),
      pins: Array.isArray(kept.pins) ? kept.pins.filter((id: unknown) => typeof id === "string").slice(0, PINS) : undefined
    };
  } catch { return plain; }
}

const file = (path: string | null) => path ? convertFileSrc(path) : "";
export async function loadProfile(adjust?: (found: Profile) => Partial<Profile>) {
  const { name, about, picture, banner, layout } = await commands.getProfile();
  const found = { name, about, picture: file(picture), image: file(banner), ...read(layout) };
  profile.set({ ...found, ...adjust?.(found) });
}

let timer = 0;
async function save() {
  timer = 0;
  const { name, about, picture: _, image: __, ...rest } = get(profile);
  try { await commands.saveProfile(name, about, JSON.stringify({ ...rest, known: Object.keys(parts) })); }
  catch { warn("Couldn’t save your profile."); }
}
/** Changes the page at once and keeps it a moment later. */
export function change(next: Partial<Profile>) {
  profile.update(now => ({ ...now, ...next }));
  clearTimeout(timer);
  timer = window.setTimeout(save, 400);
}
addEventListener("pagehide", () => { if (timer) { clearTimeout(timer); void save(); } });
export const usualTiles = () => change({ tiles: usual });

/** The same picture has the same name wherever it is used. */
const nameOf = (url: string) => /artist-([0-9a-f]{16})/.exec(url)?.[1] ?? "";
const four = (value: number) => Math.round(value * 1e4) / 1e4;
function remember<T>(all: Record<string, T>, url: string, one: T): Record<string, T> {
  const { [nameOf(url)]: _, ...rest } = all;
  return Object.fromEntries([...Object.entries(rest), [nameOf(url), one] as const].slice(-9));
}
/** Keeps which part of the picture is shown, also for when it is used again. */
export function cropPicture({ x, y, w, h }: Crop) {
  const crop = { x: four(x), y: four(y), w: four(w), h: four(h) };
  const { crops, picture } = get(profile);
  change({ crop, crops: remember(crops, picture, crop) });
}
export function placeBanner({ x, y, zoom }: Spot) {
  const spot = { x: four(x), y: four(y), zoom: four(zoom) };
  const { spots, image } = get(profile);
  change({ spot, spots: remember(spots, image, spot) });
}
/** Shows a picture that was just put in place, the way it was shown before. */
async function changed(banner: boolean) {
  // Finish writing the words first, or reading everything back would undo them.
  if (timer) { clearTimeout(timer); await save(); }
  await loadProfile(({ picture, image, crops, spots }) => banner ? { banner: "picture", spot: spots[nameOf(image)] ?? MIDDLE } : { crop: crops[nameOf(picture)] });
  change({});
}
/** Lets the listener pick a picture. True if they did. */
export async function choosePicture(banner: boolean) {
  try {
    if (!await commands.pickProfilePicture(banner)) return false;
    await changed(banner);
    return true;
  } catch { warn("Couldn’t use that picture."); }
  return false;
}
export type Recent = { id: number; url: string };
export const recentPictures = async (banner: boolean): Promise<Recent[]> => (await commands.getRecentPictures(banner)).map(({ id, file: path }) => ({ id, url: file(path) }));
export async function reusePicture(banner: boolean, id: number) {
  try { await commands.useRecentPicture(id); await changed(banner); }
  catch { warn("Couldn’t use that picture."); }
}
export async function removePicture(banner: boolean) {
  try {
    await commands.forgetProfilePicture(banner);
    if (banner) profile.update(now => ({ ...now, image: "" }));
    else change({ picture: "", crop: undefined });
    if (banner && get(profile).banner === "picture") change({ banner: "covers" });
  } catch { warn("Couldn’t remove the picture."); }
}

export const periods = [["Week", "7 days"], ["Month", "30 days"], ["Year", "12 months"], ["All", "All time"]] as const;
/** How far back the numbers go. */
export const period = saved("profile-span", ["Month", "Week", "Year", "All"]);

export const dayDate = (day: number) => new Date(day * 86_400_000);
export const dayName = (day: number, options: Intl.DateTimeFormatOptions = { month: "short", day: "numeric" }) =>
  dayDate(day).toLocaleDateString("en", { ...options, timeZone: "UTC" });

/** A length of time as numbers and their units, the largest two. */
export function length(ms: number): [string, string][] {
  const minutes = Math.round(ms / 60_000);
  const hours = Math.floor(minutes / 60);
  if (hours >= 100) return [[hours.toLocaleString(), "hr"]];
  return hours ? [[String(hours), "hr"], ...(minutes % 60 ? [[String(minutes % 60), "min"] as [string, string]] : [])] : [[String(minutes), "min"]];
}
export const lengthText = (ms: number) => length(ms).flat().join(" ");
export const times = (count: number) => `${count.toLocaleString()} ${count === 1 ? "play" : "plays"}`;

export type Bar = { label: string; tick?: string; value: number; ms: number };
/** Groups days into columns: every day, week or month, whichever reads best. */
export function trend(days: Day[], today: number, reach: number | null): Bar[] {
  const known = new Map(days.map(day => [day.day, day]));
  // A young history starts with its first day, not with weeks of nothing.
  const first = Math.max(reach ? today - reach + 1 : -Infinity, Math.min(days[0]?.day ?? today, today - 6));
  const count = today - first + 1;
  const bars: Bar[] = [];
  const add = (from: number, to: number, label: string, tick?: string) => {
    const bar: Bar = { label, tick, value: 0, ms: 0 };
    for (let day = from; day <= to; day++) {
      const at = known.get(day);
      if (at) { bar.value += at.plays; bar.ms += at.heard_ms ?? 0; }
    }
    bars.push(bar);
  };
  if (count <= 31) {
    for (let day = first; day <= today; day++) add(day, day, dayName(day, { weekday: "short", month: "short", day: "numeric" }),
      count <= 7 ? dayName(day, { weekday: "short" }) : (today - day) % 7 === 0 ? dayName(day) : undefined);
  } else if (count <= 200) {
    for (let to = today - Math.floor((count - 1) / 7) * 7; to <= today; to += 7)
      add(to - 6, to, `${dayName(to - 6)} – ${dayName(to)}`, ((today - to) / 7) % 4 === 0 ? dayName(to) : undefined);
  } else {
    const start = dayDate(first);
    const months = (dayDate(today).getUTCFullYear() - start.getUTCFullYear()) * 12 + dayDate(today).getUTCMonth() - start.getUTCMonth();
    const step = months > 60 ? 12 : 1;
    const from = step === 12 ? 0 : start.getUTCMonth();
    for (let i = 0; i <= (step === 12 ? months + start.getUTCMonth() : months); i += step) {
      const at = Date.UTC(start.getUTCFullYear(), from + i, 1) / 86_400_000;
      const end = Date.UTC(start.getUTCFullYear(), from + i + step, 1) / 86_400_000 - 1;
      const year = String(dayDate(at).getUTCFullYear());
      if (step === 12) add(at, end, year, year);
      else add(Math.max(at, first), Math.min(end, today), dayName(at, { month: "long", year: "numeric" }), months <= 13 || dayDate(at).getUTCMonth() % 6 === 0 ? dayName(at, months <= 13 ? { month: "short" } : { month: "short", year: "2-digit" }) : undefined);
    }
  }
  return bars;
}
