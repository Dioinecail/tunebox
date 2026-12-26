import { listen } from "@tauri-apps/api/event";
import { derived, get, writable } from "svelte/store";
import { commands, type YouTubeFormat, type YouTubeFound_Serialize, type YouTubeJob_Serialize, type YouTubePart, type YouTubeProblem, type YouTubeState_Serialize, type YouTubeVideo_Serialize } from "./bindings";
import { warn } from "./desk";
import { saved } from "./theme";

export type Job = YouTubeJob_Serialize;
export type Video = YouTubeVideo_Serialize;
export type State = YouTubeState_Serialize;

export const youtube = writable<State>();

/** Follow the downloads on every screen: they go on after leaving the page. */
export function followYouTube() {
  const stop = listen<State>("youtube://changed", event => youtube.set(event.payload));
  void stop.then(async () => youtube.set(await commands.youtubeState())).catch(() => { /* The page says that YouTube isn’t there. */ });
  return () => void stop.then(stop => stop());
}

export const over = (job: Job) => job.stage === "Done" || job.stage === "Failed";
export const going = (state?: State) => state?.jobs.filter(job => !over(job)).length ?? 0;

export const kinds = [["audio", "Audio"], ["video", "Video"], ["both", "Both"]] as const;
export const kind = saved("youtube-kind", kinds.map(([key]) => key));
export const sounds = [["M4a", "Original (M4A)"], ["Mp3", "MP3"]] as const;
export const sound = saved("youtube-sound", sounds.map(([key]) => key));
export const sights = [["P1080", "Up to 1080p"], ["P720", "Up to 720p"], ["Best", "Highest there is"]] as const;
export const sight = saved("youtube-sight", sights.map(([key]) => key));
/** What a click on a download button gets. */
export const formats = derived([kind, sound, sight], ([$kind, $sound, $sight]): YouTubeFormat[] =>
  $kind === "audio" ? [$sound] : $kind === "video" ? [$sight] : [$sound, $sight]);

export const tags: Record<YouTubeFormat, string> = { M4a: "M4A", Mp3: "MP3", Best: "Video", P1080: "Video 1080p", P720: "Video 720p" };
export const isVideo = (format: YouTubeFormat) => format !== "M4a" && format !== "Mp3";

export const parts: Record<YouTubePart, { name: string; about: string }> = {
  YtDlp: { name: "yt-dlp", about: "Searches YouTube and downloads from it" },
  Ffmpeg: { name: "FFmpeg", about: "Puts picture and sound together and makes MP3s" },
  Deno: { name: "Deno", about: "Runs the scripts that YouTube’s player needs" }
};

export const problems: Record<YouTubeProblem, string> = {
  Setup: "yt-dlp or one of its helpers is gone.",
  Private: "This video is private.",
  Removed: "This video isn’t there any more.",
  Age: "YouTube only shows this one to people who are signed in and old enough.",
  Members: "Only members of this channel can see it.",
  Paid: "This one has to be bought on YouTube.",
  Live: "It’s live or hasn’t started. Try again once it’s over.",
  Region: "It isn’t available in your country.",
  Busy: "YouTube wants a break. Try again in a while.",
  Offline: "No answer. Check your internet connection.",
  Changed: "YouTube changed something. A newer yt-dlp usually helps.",
  Disk: "There’s no space left on the drive.",
  Folder: "Soulgem can’t write to the download folder.",
  Damaged: "The file arrived damaged. Try again.",
  Slow: "That took too long. Try again.",
  Failed: "Something went wrong. Try again."
};

export function left(seconds: number | null) {
  if (!seconds) return "";
  return seconds < 60 ? `${seconds} s left` : seconds < 3600 ? `${Math.round(seconds / 60)} min left` : `${Math.round(seconds / 3600)} h left`;
}

/** Days since this yt-dlp was made, which is what its version says. */
export function age(version?: string | null) {
  const [, year, month, day] = /^(\d{4})\.(\d{1,2})\.(\d{1,2})/.exec(version ?? "") ?? [];
  return year ? Math.floor((Date.now() - Date.UTC(+year, +month - 1, +day)) / 86_400_000) : 0;
}

type Look = { text: string; busy: boolean; found?: YouTubeFound_Serialize; problem?: YouTubeProblem };
/** The last search. It stays while the listener is on another page. */
export const look = writable<Look>({ text: "", busy: false });
let turn = 0;

/** Search for words, or open a link. A new search ends the one before it. */
export async function find(text: string) {
  const mine = ++turn;
  look.set({ text, busy: true });
  let next: Partial<Look>;
  try { next = { found: await commands.youtubeFind(text) }; }
  catch (problem) { next = { problem: typeof problem === "string" && problem in problems ? problem as YouTubeProblem : "Failed" }; }
  if (mine === turn) look.set({ text, busy: false, ...next });
}

export function stopFinding() {
  turn++;
  look.update(({ text }) => ({ text, busy: false }));
  // Looking for nothing ends what is running.
  void commands.youtubeFind("").catch(() => {});
}

export async function download(videos: Video[]) {
  try { await commands.youtubeDownload(videos, get(formats)); }
  catch { warn("Couldn’t start the download. Try again."); }
}

/** Get the missing programs, or the newest yt-dlp. Tells whether that worked; the state says why not. */
export const setUp = (newest: boolean) => commands.youtubeSetUp(newest).catch(() => false);
export const update = () => setUp(true);
