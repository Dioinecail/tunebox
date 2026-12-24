import { convertFileSrc } from "@tauri-apps/api/core";
import { commands } from "./bindings";
import { swatches as find } from "./swatches";

type Job = { id: number; large: boolean; done: (url: string) => void };
// The artwork worker has a short queue and drops requests that do not fit, so
// every cover in the interface waits its turn here.
const LIMIT = 3;
const urgent = new Set<Job>();
const waiting = new Set<Job>();
let running = 0;

async function load({ id, large, done }: Job) {
  let url = "";
  try {
    const path = await commands.getCover(id, large);
    url = path ? convertFileSrc(path) : "";
  } catch { /* Keep the placeholder when the cache is unavailable. */ }
  running--;
  pump();
  done(url);
}

function pump() {
  while (running < LIMIT) {
    const line = urgent.size ? urgent : waiting;
    const [job] = line;
    if (!job) return;
    line.delete(job);
    running++;
    void load(job);
  }
}

/** Ask for a song's cover. Call the result to withdraw the request. */
export function requestCover(id: number, large: boolean, first: boolean, done: (url: string) => void) {
  let wanted = true;
  const job = { id, large, done: (url: string) => { if (wanted) done(url); } };
  const line = first ? urgent : waiting;
  line.add(job);
  pump();
  return () => { wanted = false; line.delete(job); };
}

export function coverUrl(id: number | undefined): Promise<string> {
  return id ? new Promise(done => requestCover(id, true, true, done)) : Promise.resolve("");
}

const tints = new Map<string, Promise<string>>();
let palettes: { id: number; colors: Promise<string[] | undefined> } | undefined;

/** Three colors from a song's cover, bright enough to draw with. */
export function swatches(id: number | undefined) {
  if (!id) return Promise.resolve(undefined);
  if (palettes?.id !== id) palettes = { id, colors: coverUrl(id).then(async url => url ? find(await pixels(url, 48)) : undefined).catch(() => undefined) };
  return palettes.colors;
}

/** The same three colors for any picture. */
export const paint = (url: string) => url ? pixels(url, 48).then(find, () => undefined) : Promise.resolve(undefined);

/** The cover's dominant hue as a CSS color, or an empty string. */
export function tint(url: string): Promise<string> {
  if (!url) return Promise.resolve("");
  let result = tints.get(url);
  if (!result) tints.set(url, result = measure(url).catch(() => ""));
  return result;
}

let shown: { id: number; cover: Promise<HTMLCanvasElement | undefined> } | undefined;

/** A song's cover as a small square picture to draw with. */
export function picture(id: number | undefined) {
  if (!id) return Promise.resolve(undefined);
  if (shown?.id !== id) shown = { id, cover: coverUrl(id).then(async url => url ? (await sketch(url, 256)).canvas : undefined).catch(() => undefined) };
  return shown.cover;
}

const pixels = async (url: string, size = 24) => (await sketch(url, size)).getImageData(0, 0, size, size).data;

async function sketch(url: string, size: number) {
  const image = new Image();
  image.crossOrigin = "anonymous";
  image.src = url;
  await image.decode();
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = size;
  const context = canvas.getContext("2d", { willReadFrequently: true })!;
  context.drawImage(image, 0, 0, size, size);
  return context;
}

// Vote for hues by saturation, so a small vivid shape beats a grey backdrop.
function survey(data: Uint8ClampedArray) {
  const votes = new Float32Array(24);
  const saturation = new Float32Array(24);
  const lightness = new Float32Array(24);
  let total = 0;
  for (let i = 0; i < data.length; i += 4) {
    const [r, g, b] = [data[i], data[i + 1], data[i + 2]];
    const max = Math.max(r, g, b);
    const min = Math.min(r, g, b);
    const range = max - min;
    if (range < 18) continue;
    const hue = max === r ? ((g - b) / range + 6) % 6 : max === g ? (b - r) / range + 2 : (r - g) / range + 4;
    const sector = Math.floor(hue * 4) % 24;
    const weight = range / 255 * (range / max);
    votes[sector] += weight;
    saturation[sector] += weight * range / (255 - Math.abs(max + min - 255));
    lightness[sector] += weight * (max + min) / 510;
    total += weight;
  }
  votes.forEach((vote, i) => { if (vote) { saturation[i] /= vote; lightness[i] /= vote; } });
  return { votes, saturation, lightness, colorful: total / (data.length / 4) };
}

async function measure(url: string) {
  const { votes, colorful } = survey(await pixels(url));
  const spread = Math.min(1, colorful * 3);
  let best = 0;
  let strength = -1;
  votes.forEach((vote, i) => {
    const sum = vote + (votes[(i + 1) % 24] + votes[(i + 23) % 24]) / 2;
    if (sum > strength) { strength = sum; best = i; }
  });
  // Mix in a fixed lightness so white text stays readable on any cover.
  return `hsl(${best * 15 + 7} ${Math.round(spread * 58)}% 50%)`;
}
