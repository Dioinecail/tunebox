// Decorations around the round profile picture. Everything is drawn from -100
// to 100, and the picture is the circle in the middle with this radius.
export const FACE = 72;

export const rims = {
  plain: "Simple ring", glow: "Theme glow", record: "Record", sound: "Sound waves", gem: "Cut gem", laurel: "Laurels", crown: "Crown",
  flower: "Flower", orbit: "Orbit", flame: "Flames", ice: "Ice", pixel: "8-bit", hearts: "Hearts", spooky: "Spooky", lights: "String lights"
} as const;
export type Rim = keyof typeof rims;
export const isRim = (value: unknown): value is Rim => typeof value === "string" && Object.hasOwn(rims, value);

/** A point on a circle. Zero degrees is at the top. */
export function at(radius: number, degrees: number): [number, number] {
  const turn = (degrees - 90) / 180 * Math.PI;
  return [Math.cos(turn) * radius, Math.sin(turn) * radius];
}
const text = (points: [number, number][]) => points.map(([x, y]) => `${x.toFixed(1)} ${y.toFixed(1)}`);
const shape = (points: [number, number][]) => `M${text(points).join("L")}Z`;
/** The same number again and again, but one that looks random. */
export const chance = (i: number) => { const n = Math.sin(i * 78.233 + 3.7) * 43758.5453; return n - Math.floor(n); };
export const around = <T>(count: number, make: (degrees: number, i: number) => T) => Array.from({ length: count }, (_, i) => make(i / count * 360, i));

/** Facets of a ring of stone, with how much light each one gets. */
export const facets = around(20, (turn, i) => {
  const step = 18;
  const [a, b, c, d, e] = [at(98, turn), at(98, turn + step), at(87, turn + step / 2), at(74, turn), at(74, turn + step)];
  const light = (lean: number) => Math.max(0, Math.min(1, .5 + .5 * Math.cos((turn + lean + 45) / 180 * Math.PI) + (chance(i * 3 + lean) - .5) * .5));
  return [{ d: shape([a, b, c]), light: light(0) }, { d: shape([a, c, d]), light: light(70) }, { d: shape([b, c, e]), light: light(-70) }, { d: shape([c, d, e]), light: light(180) }];
}).flat();

/** Leaves along both sides, from the bottom to the top. */
export const leaves = [-1, 1].flatMap(side => Array.from({ length: 9 }, (_, i) => {
  const turn = side * (166 - i * 16.5);
  return [{ turn, radius: 90, lean: side * -32, size: 1 - i * .035, side }, { turn: turn - side * 5, radius: 79, lean: side * 28, size: .8 - i * .03, side }];
}).flat());

export const petals = around(12, (turn, i) => ({ turn, size: i % 2 ? .88 : 1 }));

export const spikes = around(30, (turn, i) => {
  const long = 9 + chance(i) * 17, wide = 3 + chance(i + 40) * 2.4;
  const [left, tip, right, middle] = [at(70, turn - wide), at(75 + long, turn + (chance(i + 9) - .5) * 5), at(70, turn + wide), at(70, turn)];
  return { left: shape([left, tip, middle]), right: shape([middle, tip, right]), i };
});

/** One tongue of fire, standing up at the top of the picture. */
export const tongues = around(22, (turn, i) => ({ turn, tall: .72 + chance(i + 5) * .5, wait: chance(i + 17), i }));

export const blocks = around(44, (turn, i) => {
  // Snapped to a grid, so the ring has steps instead of a smooth edge.
  const [x, y] = at(85, turn);
  return { x: Math.round(x / 8) * 8 - 4, y: Math.round(y / 8) * 8 - 4, i };
}).filter((block, i, all) => all.findIndex(other => other.x === block.x && other.y === block.y) === i);

export const bulbs = around(18, (turn, i) => ({ turn: turn + 10, i }));
/** The wire sags between the bulbs. */
export const wire = `${around(18, (turn, i) => {
  const from = at(79, turn + 10), low = at(88, turn + 20), to = at(79, turn + 30);
  return `${i ? "" : `M${text([from])}`}Q${text([low, to]).join(" ")}`;
}).join("")}`;

export const beating = around(14, (turn, i) => ({ turn, size: .62 + chance(i + 3) * .55, wait: chance(i + 30), i }));
export const HEART = "M0 8C-8 2-10-1-10-5A5 5 0 0 1 0-6 5 5 0 0 1 10-5C10-1 8 2 0 8Z";
export const LEAF = "M0-11C6-5 6 4 0 11-6 4-6-5 0-11Z";
export const BAT = "M0-3 2-7 3-4C7-9 14-9 20-6 16-5 15-2 15 2 12-1 9 0 8 4 5 1 2 3 0 8-2 3-5 1-8 4-9 0-12-1-15 2-15-2-16-5-20-6-14-9-7-9-3-4L-2-7Z";
export const TONGUE = "M-9 6C-11-4-5-8-6-17-1-13 0-10 1-7 3-10 3-13 2-19 9-12 12-3 9 6Z";

/** A cobweb in the upper left: threads from the corner, and rounds between them. */
const threads = [-88, -70, -52, -34, -16, 2];
const corner = (radius: number, degrees: number): [number, number] => { const [x, y] = at(radius, degrees + 178); return [-93 + x, -93 + y]; };
export const web = `${threads.map(turn => `M${text([corner(0, turn), corner(88, turn)]).join("L")}`).join("")}${[22, 40, 60, 80].map(radius =>
  threads.slice(1).map((turn, i) => `M${text([corner(radius, threads[i])])}Q${text([corner(radius * .84, (threads[i] + turn) / 2), corner(radius, turn)]).join(" ")}`).join("")).join("")}`;
