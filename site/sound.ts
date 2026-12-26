// What the page hears. With the sound on that is the song, measured the same way
// the app does it. Without, it is a made-up beat, so that nothing stands still.
import { writable, get } from "svelte/store";
import { BANDS, meter } from "../src/lib/spectrum";
import { every } from "./clock";
import file from "./assets/rainy-day-jazz.mp3";

const WINDOW = 2048;
const levels = new Float32Array(BANDS);
const wave = new Float32Array(128);
export const music = meter(levels, wave);

/** Whether the song is on. */
export const playing = writable(false);
/** Set while something on screen wants a guitar to follow. */
export const wish = { guitar: false };

let context: AudioContext | undefined;
let analyser: AnalyserNode;
let volume: GainNode;
/** It only loads once somebody wants to hear it. */
const song = new Audio();
song.preload = "none";
song.loop = true;
song.src = file;
let edges: number[] = [];
const bins = new Float32Array(WINDOW / 2);
const samples = new Float32Array(WINDOW);

function open() {
  const made = new AudioContext({ latencyHint: "playback" });
  analyser = made.createAnalyser();
  analyser.fftSize = WINDOW;
  analyser.smoothingTimeConstant = 0;
  volume = made.createGain();
  volume.gain.value = 0;
  analyser.connect(volume).connect(made.destination);
  made.createMediaElementSource(song).connect(analyser);
  const top = Math.min(16_000, made.sampleRate * .45);
  edges = Array.from({ length: BANDS + 1 }, (_, i) => Math.round(32 * (top / 32) ** (i / BANDS) * WINDOW / made.sampleRate));
  for (let i = 1; i < edges.length; i++) edges[i] = Math.min(WINDOW / 2, Math.max(edges[i], edges[i - 1] + 1));
  return made;
}

export async function toggle() {
  const on = !get(playing);
  playing.set(on);
  if (on) {
    context ??= open();
    volume.gain.cancelScheduledValues(context.currentTime);
    volume.gain.setTargetAtTime(.7, context.currentTime, .08);
    // After a failure it needs a fresh start.
    if (song.error) song.load();
    // Both have to start in the click itself, or a browser may refuse.
    try { await Promise.all([context.resume(), song.play()]); }
    catch (error) {
      // Paused before it had loaded, which is fine. Anything else means there is no song.
      if ((error as Error).name !== "AbortError") playing.set(false);
    }
  } else if (context) {
    volume.gain.setTargetAtTime(0, context.currentTime, .12);
    const quiet = context;
    setTimeout(() => { if (!get(playing)) { song.pause(); void quiet.suspend(); } }, 700);
  }
}
// Nobody wants to look for the tab that makes noise.
document.addEventListener("visibilitychange", () => { if (document.hidden && get(playing)) void toggle(); });

function listen() {
  analyser.getFloatFrequencyData(bins);
  for (let i = 0; i < BANDS; i++) {
    let peak = -200;
    for (let at = edges[i]; at < Math.max(edges[i + 1], edges[i] + 1); at++) peak = Math.max(peak, bins[at]);
    // The browser weighs its window differently, which the first number undoes.
    levels[i] = Math.min(1, Math.max(0, (peak + 13.6 + i * .55 + 66) / 54));
  }
  analyser.getFloatTimeDomainData(samples);
  const stride = Math.max(1, Math.min(8, Math.floor(context!.sampleRate / 8000)));
  let start = WINDOW - 128 * stride - 1;
  while (start > 1 && !(samples[start - 1] <= 0 && samples[start] > 0)) start--;
  for (let i = 0; i < 128; i++) {
    let sum = 0;
    for (let k = 0; k < stride; k++) sum += samples[start + i * stride + k];
    wave[i] = sum / stride;
  }
}

/** The made-up beat at a moment, in seconds. */
export function pretend(time: number) {
  const kick = Math.exp(-(time % .5) * 6);
  const snare = Math.exp(-((time + .5) % 1) * 8);
  const tune = 15 + Math.sin(time * 1.9) * 5 + Math.sin(time * 3.1) * 2;
  // It breathes, or it would look like a machine.
  const swell = .82 + .18 * Math.sin(time * .37);
  for (let i = 0; i < BANDS; i++) {
    const low = Math.max(0, 1 - i / 7) * (.32 + .55 * kick);
    const middle = .4 + .17 * Math.sin(i * 1.7 + time * 2.3) + .42 * Math.exp(-(((i - tune) / 2.2) ** 2));
    const guitar = wish.guitar && i > 8 && i < 26 ? .92 * Math.exp(-(time % .75) * 1.1) * (time % 6 < 4.8 ? 1 : .1) : 0;
    levels[i] = Math.max(guitar, Math.min(1, (low + middle * (1 - i / 60) + (i > 19 ? .3 * snare : 0)) * swell));
  }
  for (let i = 0; i < 128; i++) {
    const at = i / 127 * Math.PI * 2;
    wave[i] = (.5 * Math.sin(at * 2 + time * 1.3) + .26 * Math.sin(at * 5 - time * 2.1) + .13 * Math.sin(at * 11 + time * 3)) * (.55 + .45 * kick);
  }
}

/** Keeps the levels up to date. Runs before everything that looks at them. */
export function hear() {
  every(now => {
    // The beat goes on until enough of the song has arrived.
    if (get(playing) && context?.state === "running" && !song.paused && song.readyState > 2) listen();
    else pretend(now / 1000);
  });
}
