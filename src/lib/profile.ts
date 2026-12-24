import { convertFileSrc } from "@tauri-apps/api/core";
import { get, writable } from "svelte/store";
import { commands, type Day } from "./bindings";
import { warn } from "./desk";
import { isEffect, isShape, type Effect, type Shape } from "./letters";
import { isRim, type Rim } from "./rims";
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

export const banners = [["covers", "Album covers"], ["favorite", "Favorite album"], ["colors", "Theme colors"], ["picture", "Your picture"]] as const;
export type Banner = typeof banners[number][0];

const usual: Tile[] = [
  { id: "recaps", width: 4 },
  { id: "plays", width: 1 }, { id: "time", width: 1 }, { id: "streak", width: 1 }, { id: "heard", width: 1 },
  { id: "artists", width: 2 }, { id: "songs", width: 2 }, { id: "badges", width: 4 }, { id: "albums", width: 4 }, { id: "calendar", width: 4 },
  { id: "clock", width: 1 }, { id: "genres", width: 2 }, { id: "moments", width: 1 },
  { id: "weekdays", width: 2 }, { id: "decades", width: 2 }
];
/** The square part of the picture to show, in shares of its width and height. */
export type Crop = { x: number; y: number; w: number; h: number };
/** Where the colors of the name and the frame come from. */
export const tints = [["theme", "Theme"], ["cover", "Favorite cover"], ["own", "My own"]] as const;
export type Tint = typeof tints[number][0];
/** Badges beside the name. Without a choice, the latest ones. */
export const PINS = 6;
const fresh = () => ({
  name: "", about: "", picture: "", image: "", banner: "covers" as Banner, tiles: usual,
  crop: undefined as Crop | undefined, rim: "plain" as Rim, effect: "plain" as Effect, shape: "wide" as Shape,
  tint: "theme" as Tint, colors: ["#5b8cff", "#ff4d7a", "#d4ff4f"], pace: 1, weight: 860, pins: undefined as string[] | undefined
});
export type Profile = ReturnType<typeof fresh>;
type Kept = Pick<Profile, "banner" | "tiles" | "crop" | "rim" | "effect" | "shape" | "tint" | "colors" | "pace" | "weight" | "pins">;

/** Who is listening, and how they like their page. */
export const profile = writable<Profile>(fresh());

const isCrop = (crop: unknown): crop is Crop => {
  if (!crop || typeof crop !== "object") return false;
  const { x, y, w, h } = crop as Crop;
  return [x, y, w, h].every(value => typeof value === "number" && value >= 0 && value <= 1) && w > .01 && h > .01 && x + w < 1.001 && y + h < 1.001;
};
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
    return {
      banner: banners.some(([id]) => id === kept.banner) ? kept.banner : plain.banner, tiles: mine,
      crop: isCrop(kept.crop) ? kept.crop : undefined, rim: isRim(kept.rim) ? kept.rim : plain.rim, effect: isEffect(kept.effect) ? kept.effect : plain.effect, shape: isShape(kept.shape) ? kept.shape : plain.shape,
      tint: tints.some(([id]) => id === kept.tint) ? kept.tint : plain.tint, pace: number(kept.pace, 0, 3, plain.pace), weight: number(kept.weight, 100, 900, plain.weight),
      colors: Array.isArray(kept.colors) && kept.colors.length === 3 && kept.colors.every((color: unknown) => typeof color === "string" && /^#[0-9a-f]{6}$/i.test(color)) ? kept.colors : plain.colors,
      pins: Array.isArray(kept.pins) ? kept.pins.filter((id: unknown) => typeof id === "string").slice(0, PINS) : undefined
    };
  } catch { return plain; }
}

export async function loadProfile() {
  const found = await commands.getProfile();
  const file = (path: string | null) => path ? convertFileSrc(path) : "";
  profile.set({ name: found.name, about: found.about, picture: file(found.picture), image: file(found.banner), ...read(found.layout) });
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
export const usualTiles = () => change({ tiles: usual, banner: "covers" });

/** Lets the listener pick a picture. True if they did. */
export async function choosePicture(banner: boolean) {
  try {
    if (!await commands.pickProfilePicture(banner)) return false;
    // Finish writing the words first, or reading everything back would undo them.
    if (timer) { clearTimeout(timer); await save(); }
    await loadProfile();
    // The part that was cut out belongs to the picture before.
    change(banner ? { banner: "picture" } : { crop: undefined });
    return true;
  } catch { warn("Couldn’t use that picture."); }
  return false;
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
