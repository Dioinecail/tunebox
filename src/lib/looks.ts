// Visualizers after the ones Windows Media Player had. Each look says how the
// last picture moves and what is drawn on top of it; feedback.ts does the rest.
import { calm, type Pen, type Warp } from "./feedback";

export type Moment = {
  pen: Pen; warp: Warp;
  /** Seconds of music so far, and since this look began. */
  clock: number; age: number; dt: number;
  levels: Float32Array; wave: Float32Array;
  bass: number; mid: number; high: number;
  /** True on the frame a kick lands. */
  beat: boolean;
  /** Counts the kicks. */
  beats: number;
  /** Half the width and height of the view. */
  wide: number; tall: number;
};
/** Colors from faint to dense, then those of the two line layers. */
export type Own = { ramp: [string, string, string, string, string]; first: string; second: string };
export type Look = { own: Own; gain?: number; bands?: number; draw: (m: Moment) => void };

const TAU = Math.PI * 2;
const chance = () => Math.random() * 2 - 1;
/** Wanders between -1 and 1 without jumps, differently for every seed. */
const drift = (seed: number, time: number) => Math.sin(time + seed * 12.9) * .55 + Math.sin(time * 1.73 + seed * 4.7) * .45;
/** The same number for the same seed, from 0 to 1. */
const fixed = (seed: number) => { const x = Math.sin(seed * 127.1 + 11.7) * 43758.5453; return x - Math.floor(x); };
/** A waveform whose end meets its start. */
function loop(wave: Float32Array, at: number) {
  const i = Math.floor(at * 127) % 128;
  const join = Math.max(0, (at - .85) / .15);
  return wave[i] * (1 - join) + wave[0] * join;
}
function ring({ pen, wave }: Moment, x: number, y: number, rx: number, ry: number, shake: number, width: number, points = 96, turn = 0) {
  pen.curve(points, i => {
    const at = i / points;
    const r = 1 + loop(wave, at) * shake;
    return [x + Math.cos(at * TAU + turn) * rx * r, y + Math.sin(at * TAU + turn) * ry * r];
  }, width, true);
}
function set(warp: Warp, values: Partial<Warp>) { Object.assign(warp, calm, values); }

const horizon: Look = {
  own: { ramp: ["#08082a", "#1b1980", "#1c5f9c", "#2fe0a8", "#a8ffe4"], first: "#7dffd2", second: "#7dffd2" }, gain: 1.7,
  draw(m) {
    const { pen, warp, clock, bass, mid, wave, wide, tall } = m;
    const size = 1 + bass * .22;
    const [rx, ry] = [.36 * size, .2 * size];
    set(warp, { zoom: .24 + bass * .3, spin: .05 * Math.sin(clock * .2), flow: .16, grain: 1.7, smoke: .62, holeX: rx, holeY: ry, ripple: .02 });
    pen.ink(0, .8 + bass * .7);
    ring(m, 0, 0, rx * 1.08, ry * 1.1, .05, .022);
    // A bolt of lightning that closes around the middle.
    pen.ink(0, .75 + mid * .6);
    const points = 44;
    pen.curve(points, i => {
      const at = i / points;
      const jag = drift(fixed(i * 3.1) * 40, clock * 1.6) * .1 + loop(wave, at) * .3 + Math.sin(at * TAU * 3 + clock * .7) * .1;
      return [Math.cos(at * TAU) * wide * (.74 + jag), Math.sin(at * TAU) * tall * (.68 + jag)];
    }, .014, true);
  }
};
const anemone: Look = {
  own: { ramp: ["#1d5552", "#2f8a80", "#a87f74", "#ff6b60", "#ff2fb4"], first: "#ff5f8a", second: "#ffd0c0" }, gain: 1,
  draw({ pen, warp, clock, wave, bass, mid, beat, wide }) {
    set(warp, { zoom: .62 + bass * .5, spin: .34 * Math.sin(clock * .23), swirl: .12, flow: .34, grain: 1.7, smoke: 1.05, first: 1.6 });
    for (let arm = 0; arm < 6; arm++) {
      const angle = arm / 6 * TAU + Math.sin(clock * .13 + arm) * .5;
      const bend = Math.sin(clock * .31 + arm * 1.7) * 1.1;
      pen.ink(arm % 3 ? 0 : 1, .45 + mid * .5);
      const reach = wide * (.3 + bass * .7);
      pen.curve(24, i => {
        const at = i / 23;
        const a = angle + bend * at + wave[(i * 5 + arm * 9) % 128] * .16;
        return [Math.cos(a) * reach * at, Math.sin(a) * reach * at];
      }, .009);
    }
    pen.ink(0, 1 + bass);
    pen.dot(0, 0, .05 + bass * .06);
    if (beat) for (let i = 0; i < 7; i++) {
      const angle = Math.random() * TAU;
      pen.dot(Math.cos(angle) * .16, Math.sin(angle) * .1, .03 + Math.random() * .06);
    }
  }
};
const orbit: Look = {
  own: { ramp: ["#04071d", "#1431a4", "#54487c", "#e5792a", "#ffdcaa"], first: "#ffc27a", second: "#ffe8c8" }, gain: 1.35,
  draw(m) {
    const { pen, warp, clock, bass, mid, high, wave, wide, tall } = m;
    set(warp, { zoom: .1, driftX: .16 * Math.sin(clock * .17), driftY: .05, flow: .62, grain: 3.1, smoke: .42, first: 2.6, second: 3.4, crisp: .22, spin: .06 });
    const x = Math.sin(clock * .19) * .2;
    const [rx, ry] = [wide * (.5 + bass * .12), tall * (.44 + bass * .1)];
    pen.ink(1, .8);
    ring(m, x, 0, rx, ry, .035, .007);
    ring(m, x + .05, .02, rx * .93, ry * .92, .035, .006);
    // Sparks that leave the ring and burn.
    pen.ink(0, .7 + mid);
    for (let i = 0; i < 10 + high * 30; i++) {
      const angle = Math.random() * TAU;
      const heat = .5 + .5 * Math.sin(angle * 2 + clock * .4);
      if (Math.random() > heat) continue;
      const [px, py] = [x + Math.cos(angle) * rx, Math.sin(angle) * ry];
      pen.line(px, py, px + chance() * .16, py + chance() * .05, .012 + mid * .02);
    }
    pen.ink(0, .8 + bass);
    pen.curve(20, i => [x - rx + i / 19 * rx * .9, -.06 + wave[i * 6] * .12], .012);
  }
};
const mosaic: Look = {
  own: { ramp: ["#070100", "#381000", "#a43a04", "#ff6c14", "#ffbf7a"], first: "#3fd6ff", second: "#ff8a3c" }, gain: 1.6,
  draw(m) {
    const { pen, warp, clock, bass, mid, beats, wide, tall } = m;
    const tile = [.62, .44, .8][Math.floor(beats / 24) % 3];
    set(warp, { tile, seed: Math.floor(beats / 6) % 97, smoke: .7, first: 1.5, second: 1.2, crisp: .12, zoom: .05 });
    pen.ink(1, .9);
    const lean = Math.sin(clock * .21) * .3;
    ring(m, lean, .1, wide * (.62 + mid * .2), tall * .62, .04, .006);
    pen.ink(2, .6);
    ring(m, -lean - .3, -.3, wide * .8, tall * .5, .04, .005);
    pen.ink(0, .7 + bass);
    for (let i = 0; i < 4; i++) {
      const seed = Math.floor(clock * 1.3 + i * .25) * 7 + i * 31;
      const [cx, cy] = [Math.round((fixed(seed) * 2 - 1) * wide / tile) * tile, Math.round((fixed(seed + 3) * 2 - 1) * tall / tile) * tile];
      const size = tile * (.12 + .3 * fixed(seed + 5)) * (.6 + bass);
      const square = [[-1, -1], [1, -1], [1, 1], [-1, 1]];
      pen.curve(4, k => [cx + square[k][0] * size, cy + square[k][1] * size * .8], .018, true);
    }
  }
};
const vapor: Look = {
  own: { ramp: ["#05120d", "#1d6b45", "#1a36cc", "#8d5fb4", "#ff7cf2"], first: "#ffb0f8", second: "#ffffff" }, gain: 1.15,
  draw({ pen, warp, clock, bass, mid, wave }) {
    set(warp, { zoom: .42 + bass * .35, spin: .22 * Math.sin(clock * .11), flow: .42, grain: 1.05, smoke: .3, driftY: -.05, first: 1.6 });
    const angle = clock * .5 + Math.sin(clock * .9) * 1.4;
    pen.ink(0, 1.1 + bass);
    for (let i = 0; i < 9; i++) {
      const at = i / 9;
      pen.dot(Math.cos(angle) * at * .24 + drift(i, clock * 2) * .02, Math.sin(angle) * at * .24 + drift(i + 50, clock * 2) * .02, .03 + (bass + .15) * .1 * (1 - at * .5));
    }
    pen.ink(1, .5 + mid);
    pen.curve(16, i => [Math.cos(angle + Math.PI) * i / 15 * .3, Math.sin(angle + Math.PI) * i / 15 * .3 + wave[i * 7] * .07], .006);
  }
};

const urchin: Look = {
  own: { ramp: ["#070410", "#26104f", "#4d2488", "#6f63b8", "#a7a4e6"], first: "#33e272", second: "#58ecec" }, gain: 1.1, bands: 0,
  draw({ pen, warp, clock, bass, mid, high, levels, wide, tall }) {
    const [px, py] = [Math.sin(clock * .23) * wide * .3, Math.cos(clock * .31) * tall * .3];
    set(warp, { x: wide * .35, y: 0, zoom: .1, spin: .85, swirl: .2, smoke: .34, first: 2, second: 1, crisp: .3 });
    // Wide dark and light bands wound up by the turning.
    pen.ink(0, .5 + .5 * Math.sin(clock * 2.1));
    pen.dot(px * 1.4 - wide * .5, py * 1.2, .16 + mid * .14);
    pen.ink(1, 1);
    for (let i = 0; i < 58; i++) {
      const angle = fixed(i) * TAU + drift(i, clock * .9) * .4;
      const length = .08 + levels[i % 32] * .5 * (.55 + .45 * drift(i + 90, clock * 1.3)) + bass * .1;
      const [mx, my] = [px + Math.cos(angle) * length * .55, py + Math.sin(angle) * length * .55];
      pen.line(px, py, mx, my, .0055);
      pen.line(mx, my, mx + Math.cos(angle + drift(i + 7, clock * 1.7) * .8) * length * .5, my + Math.sin(angle + drift(i + 7, clock * 1.7) * .8) * length * .5, .004);
    }
    pen.ink(2, .9);
    for (const side of [1, -1]) {
      const a = clock * .8 * side + side;
      const [ex, ey] = [Math.cos(a) * wide * .66, Math.sin(a) * tall * .66];
      const size = .05 + high * .09;
      pen.curve(20, i => [ex + Math.cos(i / 20 * TAU) * size, ey + Math.sin(i / 20 * TAU) * size * .5], .005, true);
    }
  }
};
const tentacles: Look = {
  own: { ramp: ["#4b2a5c", "#6a4a7c", "#5c7a86", "#58a888", "#8cf0b4"], first: "#78eaa0", second: "#2f6cc8" }, gain: 1,
  draw({ pen, warp, clock, wave, bass, mid, wide, tall }) {
    const [px, py] = [Math.sin(clock * .27) * wide * .4, .1 + Math.sin(clock * .41) * tall * .35];
    set(warp, { driftX: .16 * Math.sin(clock * .1), driftY: -.26, zoom: .08, flow: .1, grain: 2.2, smoke: .35, first: .75, second: .8, crisp: .25 });
    pen.ink(0, .4 + mid * .5);
    pen.dot(px * -.6, py, .2 + bass * .2);
    for (let i = 0; i < 9; i++) {
      const angle = i / 9 * TAU + Math.sin(clock * .4 + i) * .5;
      const reach = (.5 + bass * 1.1) * (.6 + fixed(i) * .7);
      pen.ink(i % 2 ? 1 : 2, .85);
      pen.curve(18, k => {
        const at = k / 17;
        const side = (Math.sin(at * 7 + clock * 1.6 + i) * .09 + wave[(k * 7 + i * 13) % 128] * .16) * at;
        return [px + Math.cos(angle) * reach * at - Math.sin(angle) * side, py + Math.sin(angle) * reach * at * .7 + Math.cos(angle) * side];
      }, .0065);
    }
    pen.ink(1, 1);
    const size = .13 + bass * .1;
    pen.curve(70, i => {
      const a = i / 70 * TAU;
      const r = size * (i % 2 ? 1 : 1.05 + drift(i, clock * 2.2) * .35);
      return [px + Math.cos(a) * r, py + Math.sin(a) * r];
    }, .005, true);
  }
};
const ribbons: Look = {
  own: { ramp: ["#04060f", "#0e2c58", "#16708e", "#38c0a0", "#e6ffd0"], first: "#ffe06a", second: "#ff7ac0" }, gain: 1.2,
  draw({ pen, warp, clock, wave, bass, wide }) {
    set(warp, { zoom: -.32, spin: .5 * Math.sin(clock * .19), swirl: .25, flow: .1, grain: 1.4, smoke: .5, first: .85, second: .85, crisp: .2 });
    for (const [layer, side] of [[1, 1], [2, -1], [0, 0]] as const) {
      const angle = clock * .3 * (side || .5) + side;
      const [c, s] = [Math.cos(angle), Math.sin(angle)];
      pen.ink(layer, .9);
      pen.curve(64, i => {
        const x = (i / 63 * 2 - 1) * wide * .8;
        const y = wave[i * 2] * (.3 + bass * .3) + side * .24;
        return [x * c - y * s, x * s + y * c];
      }, .008 + bass * .01);
    }
  }
};

const water: Look = {
  own: { ramp: ["#03101c", "#0a3358", "#1a6d9c", "#5cc0d6", "#eafcff"], first: "#c8f4ff", second: "#ffffff" }, gain: 1.15,
  draw({ pen, warp, clock, wave, bass, wide }) {
    set(warp, { zoom: .16, flow: .34, grain: 1.2, ripple: .12 + bass * .3, spin: .08 * Math.sin(clock * .2), smoke: .3, first: 1.4 });
    pen.ink(0, .7 + bass);
    const y = Math.sin(clock * .3) * .3;
    pen.curve(56, i => [(i / 55 * 2 - 1) * wide, y + wave[i * 2] * .34 + Math.sin(i * .16 + clock) * .08], .02 + bass * .03);
  }
};
const dream: Look = {
  own: { ramp: ["#120518", "#4a1452", "#a03468", "#f08a5c", "#fff0b8"], first: "#ffd69a", second: "#ffffff" }, gain: 1.05,
  draw(m) {
    const { pen, warp, clock, bass, mid } = m;
    set(warp, { zoom: .2 * Math.sin(clock * .16), spin: .3, swirl: .5, flow: .3, grain: .9, smoke: .32, first: 1.2 });
    for (let i = 0; i < 3; i++) {
      const a = clock * (.35 + i * .11) + i * 2.1;
      pen.ink(0, .8 + bass);
      pen.dot(Math.cos(a) * .7, Math.sin(a * 1.3) * .5, .07 + [bass, mid, bass][i] * .16);
    }
    pen.ink(1, .5);
    ring(m, 0, 0, .3 + mid * .3, .3 + mid * .3, .4, .006);
  }
};

const spike: Look = {
  own: { ramp: ["#000000", "#08300f", "#1c8a30", "#6be860", "#f4ffd4"], first: "#eaff8a", second: "#6be860" }, gain: 1.5,
  draw({ pen, warp, levels, clock, bass }) {
    set(warp, { zoom: .55 + bass * .7, spin: .35, smoke: 1.15, first: 3, crisp: .1 });
    const points = 128;
    const at = (i: number): [number, number] => {
      const mirrored = i < 64 ? i : 127 - i;
      const level = levels[Math.floor(mirrored / 2)];
      const r = .16 + (i % 2 ? level ** 1.6 * .62 : level * .07);
      const a = i / points * TAU + clock * .22;
      return [Math.cos(a) * r, Math.sin(a) * r];
    };
    pen.ink(0, 1.3);
    pen.curve(points, at, .009, true);
    pen.ink(1, .8);
    pen.curve(points, at, .0035, true);
  }
};
const amoeba: Look = {
  own: { ramp: ["#020010", "#1a1070", "#5a24c0", "#d050d8", "#ffd6f4"], first: "#ffb0ee", second: "#ffffff" }, gain: 1.4,
  draw({ pen, warp, levels, clock, bass }) {
    set(warp, { zoom: .34 + bass * .3, flow: .14, grain: 1.6, spin: -.2, smoke: .85, first: 1.8 });
    pen.ink(0, 1.1);
    pen.curve(90, i => {
      const a = i / 90 * TAU;
      const r = .28 + levels[4] * .14 * Math.sin(a * 3 + clock) + levels[12] * .12 * Math.sin(a * 5 - clock * 1.4) + levels[20] * .08 * Math.sin(a * 9 + clock * 2) + bass * .18;
      return [Math.cos(a) * r, Math.sin(a) * r];
    }, .024, true);
  }
};

const smoke: Look = {
  own: { ramp: ["#020104", "#2a1440", "#7a2c5c", "#e8783c", "#fff2b0"], first: "#ffcf7a", second: "#ffffff" }, gain: 1.1,
  draw({ pen, warp, clock, wave, bass, mid, wide, tall }) {
    set(warp, { flow: .32, grain: 1.8, driftY: .12, zoom: .06, smoke: .55, first: 1.6 });
    // Beams that sweep across each other and leave their smoke behind.
    for (let i = 0; i < 5; i++) {
      const a = clock * (.2 + i * .07) * (i % 2 ? -1 : 1) + i * 1.26;
      const [x, y] = [Math.cos(a) * wide * .8, Math.sin(a) * tall * .8];
      const [u, v] = [Math.cos(a * 1.7 + 2) * wide * .8, Math.sin(a * 1.7 + 2) * tall * .8];
      pen.ink(i === 2 ? 1 : 0, .45 + [bass, mid, bass, mid, bass][i]);
      pen.curve(22, k => {
        const t = k / 21;
        const sway = wave[(k * 6 + i * 20) % 128] * .12 * Math.sin(t * Math.PI);
        return [x + (u - x) * t + sway, y + (v - y) * t + sway];
      }, .008 + bass * .008);
    }
  }
};
const halo: Look = {
  own: { ramp: ["#000205", "#063a4c", "#1090a0", "#a0e060", "#ffffe0"], first: "#f0ffa8", second: "#ffffff" }, gain: 1.1,
  draw(m) {
    const { pen, warp, clock, bass, mid, high, wide, tall } = m;
    set(warp, { flow: .24, grain: 2, zoom: .22, spin: .12, smoke: .6, first: 1.4 });
    for (let i = 0; i < 4; i++) {
      const a = clock * .4 + i * TAU / 4;
      pen.ink(i % 2 ? 1 : 0, .5 + [bass, mid, high, mid][i]);
      const size = .1 + [bass, mid, high, mid][i] * .3;
      ring(m, Math.cos(a) * wide * .45, Math.sin(a * 1.4) * tall * .4, size, size, .25, .008, 60);
    }
  }
};

const machine: Look = {
  own: { ramp: ["#000000", "#06464a", "#25c6cb", "#c87d3c", "#93abe6"], first: "#ffffff", second: "#ffb060" }, gain: 1.2, bands: 1.1,
  draw(m) {
    const { pen, warp, clock, levels, bass, mid, wide } = m;
    set(warp, { zoom: .5 + bass * .5, spin: .16 * Math.sin(clock * .17), swirl: .12, flow: .1, grain: 3.4, smoke: .62, first: 1.6, crisp: .3 });
    // A cogwheel whose teeth follow the bands.
    const base = .24 + bass * .12;
    const points = 128;
    const at = (i: number): [number, number] => {
      const tooth = Math.floor(i / 4);
      const level = levels[tooth < 16 ? tooth * 2 : 62 - tooth * 2];
      const r = base + level * .1 * (tooth % 2 ? 1 : .35);
      const a = i / points * TAU + clock * .1;
      return [Math.cos(a) * r, Math.sin(a) * r];
    };
    // Rings of light and dark that travel outwards.
    pen.ink(0, .16 + (.5 + .5 * Math.sin(clock * 5)) ** 2 * (.5 + mid * .4));
    pen.curve(points, at, .02, true);
    pen.ink(1, .75);
    pen.curve(points, at, .0035, true);
    if (m.beat) { pen.ink(0, 1); ring(m, 0, 0, wide * .5, wide * .5, .1, .012); }
  }
};
const vortex: Look = {
  own: { ramp: ["#000000", "#341060", "#9a20a0", "#ff7030", "#fff080"], first: "#ffffff", second: "#80e0ff" }, gain: 1.4, bands: 1.2,
  draw({ pen, warp, clock, wave, bass, wide }) {
    set(warp, { zoom: .34, spin: .5, swirl: .75, flow: .08, grain: 2.6, smoke: .3, first: 1, crisp: .2 });
    const a = clock * .4;
    const [c, s] = [Math.cos(a), Math.sin(a)];
    pen.ink(0, .9 + bass);
    const at = (i: number): [number, number] => {
      const x = (i / 63 * 2 - 1) * wide * .55;
      const y = wave[i * 2] * (.24 + bass * .4);
      return [x * c - y * s, x * s + y * c];
    };
    pen.curve(64, at, .014);
    pen.ink(1, .7);
    pen.curve(64, at, .003);
  }
};
const petals: Look = {
  own: { ramp: ["#000000", "#0a2a6a", "#2a70d8", "#70e0b0", "#ffffff"], first: "#ffe080", second: "#ffffff" }, gain: 1.4, bands: .9,
  draw({ pen, warp, clock, wave, bass, mid }) {
    set(warp, { zoom: -.24 - bass * .2, spin: .25, flow: .05, grain: 2, smoke: .42, first: .9, crisp: .18, ripple: .05 });
    pen.ink(0, .8 + mid);
    const count = 5 + Math.floor(clock / 14) % 4;
    const at = (i: number): [number, number] => {
      const a = i / 160 * TAU;
      const r = .62 + Math.cos(a * count + clock * .6) * .24 + loop(wave, i / 160) * .2 + bass * .14;
      return [Math.cos(a) * r, Math.sin(a) * r];
    };
    pen.curve(160, at, .012, true);
    pen.ink(1, .5);
    pen.curve(160, at, .003, true);
  }
};

const trip: Look = {
  own: { ramp: ["#000006", "#06063c", "#0c1c92", "#1b62ac", "#34b4c4"], first: "#ff14e2", second: "#ff3a48" }, gain: 1.05,
  draw({ pen, warp, clock, wave, bass, mid, beat, wide, tall }) {
    const [px, py] = [Math.sin(clock * .5) * wide * .5, Math.sin(clock * .83 + 1) * tall * .45];
    set(warp, { x: px, y: py, zoom: .3, driftX: .2 * Math.cos(clock * .13), driftY: -.24 * Math.sin(clock * .17 + 1), flow: .16, grain: 1.3, smoke: .24, first: .5, second: 1.6, crisp: .42 });
    const size = .14 + bass * .2;
    const lean = Math.sin(clock * .6) * .5;
    const hoop = (scale: number) => (i: number): [number, number] => {
      const a = i / 48 * TAU;
      const r = size * scale * (1 + loop(wave, i / 48) * .14);
      const [x, y] = [Math.cos(a) * r, Math.sin(a) * r * .72];
      return [px + x * Math.cos(lean) - y * Math.sin(lean), py + x * Math.sin(lean) + y * Math.cos(lean)];
    };
    pen.ink(1, 1).curve(48, hoop(1), .0045, true);
    if (beat || bass > .55) pen.ink(2, 1).curve(48, hoop(1.05), .005, true);
    pen.ink(0, .35 + mid * .7);
    pen.dot(-px, -py * .8, .14 + mid * .16);
  }
};

export const looks = {
  alchemy: [urchin, tentacles, ribbons],
  battery: [horizon, anemone, orbit, mosaic, vapor],
  ambience: [water, dream],
  spikes: [spike, amoeba],
  plenoptic: [smoke, halo],
  gforce: [machine, vortex, petals],
  pixeltrip: [trip]
} satisfies Record<string, Look[]>;
export type Moving = keyof typeof looks;
