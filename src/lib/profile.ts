import { convertFileSrc } from "@tauri-apps/api/core";
import { get, writable } from "svelte/store";
import { commands, type Day } from "./bindings";
import { warn } from "./desk";
import { saved } from "./theme";

/** The parts of the profile page, with the widths each one can take. */
export const parts = {
  plays: { name: "Plays", widths: [1, 2], rows: 4 },
  time: { name: "Listening time", widths: [1, 2], rows: 4 },
  streak: { name: "Streak", widths: [1, 2], rows: 4 },
  heard: { name: "Library heard", widths: [1, 2], rows: 4 },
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
  { id: "plays", width: 1 }, { id: "time", width: 1 }, { id: "streak", width: 1 }, { id: "heard", width: 1 },
  { id: "artists", width: 2 }, { id: "songs", width: 2 }, { id: "albums", width: 4 }, { id: "calendar", width: 4 },
  { id: "clock", width: 1 }, { id: "genres", width: 2 }, { id: "moments", width: 1 },
  { id: "weekdays", width: 2 }, { id: "decades", width: 2 }
];
const fresh = () => ({ name: "", about: "", picture: "", image: "", banner: "covers" as Banner, tiles: usual });
export type Profile = ReturnType<typeof fresh>;

/** Who is listening, and how they like their page. */
export const profile = writable<Profile>(fresh());

function read(text: string | null): Pick<Profile, "banner" | "tiles"> {
  const { banner, tiles } = fresh();
  try {
    const kept = JSON.parse(text ?? "null");
    if (!kept || !Array.isArray(kept.tiles)) return { banner, tiles };
    const seen = new Set<string>();
    return {
      banner: banners.some(([id]) => id === kept.banner) ? kept.banner : banner,
      tiles: kept.tiles.filter((tile: Tile) => tile && Object.hasOwn(parts, tile.id) && !seen.has(tile.id) && seen.add(tile.id))
        .map(({ id, width }: Tile) => ({ id, width: (parts[id].widths as readonly number[]).includes(width) ? width : parts[id].widths[0] }))
    };
  } catch { return { banner, tiles }; }
}

export async function loadProfile() {
  const found = await commands.getProfile();
  const file = (path: string | null) => path ? convertFileSrc(path) : "";
  profile.set({ name: found.name, about: found.about, picture: file(found.picture), image: file(found.banner), ...read(found.layout) });
}

let timer = 0;
async function save() {
  timer = 0;
  const { name, about, banner, tiles } = get(profile);
  try { await commands.saveProfile(name, about, JSON.stringify({ banner, tiles })); }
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

export async function choosePicture(banner: boolean) {
  try {
    if (!await commands.pickProfilePicture(banner)) return;
    // Finish writing the words first, or reading everything back would undo them.
    if (timer) { clearTimeout(timer); await save(); }
    await loadProfile();
    if (banner) change({ banner: "picture" });
  } catch { warn("Couldn’t use that picture."); }
}
export async function removePicture(banner: boolean) {
  try {
    await commands.forgetProfilePicture(banner);
    profile.update(now => banner ? { ...now, image: "" } : { ...now, picture: "" });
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
