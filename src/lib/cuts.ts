/** The stones the badges are cut from: every badge has a shape of its own. */
export type Point = [number, number];
type Kind = "fill" | "white" | "line" | "thin" | "dark";
export type Cut = {
  /** The outline in a field of 100 by 100, as a path of M, L, C, Q and Z. */
  edge: string;
  /** How wide the cut edge is around the dark middle. */
  band?: number;
  /** What is drawn on the dark middle, and behind the stone. */
  marks?: [Kind, string][]; behind?: [Kind, string][];
  /** The middle and size of an icon, or of the number a level asks for. */
  icon?: [number, number, number]; text?: [number, number, number];
};
const round = (value: number) => Math.round(value * 10) / 10;
const circle = (x: number, y: number, r: number) => `M${x - r} ${y}a${r} ${r} 0 1 0 ${r * 2} 0a${r} ${r} 0 1 0 ${-r * 2} 0Z`;
const at = (x: number, y: number, r: number, turn: number): Point => [round(x + Math.sin(turn * Math.PI * 2) * r), round(y - Math.cos(turn * Math.PI * 2) * r)];
const join = (points: Point[]) => `M${points.map(point => point.join(" ")).join("L")}Z`;
/** A star or burst whose points come in turns of these radii. */
const burst = (count: number, radii: number[], x = 50, y = 50) => join(Array.from({ length: count }, (_, i) => at(x, y, radii[i % radii.length], i / count)));
/** Round petals around the middle. */
const petals = (count: number, dip: number, rise: number, x = 50, y = 50) => `M${at(x, y, dip, 0).join(" ")}${Array.from({ length: count }, (_, i) =>
  `C${at(x, y, rise, (i + .1) / count).join(" ")} ${at(x, y, rise, (i + .9) / count).join(" ")} ${at(x, y, dip, (i + 1) / count).join(" ")}`).join("")}Z`;
const disc = join(Array.from({ length: 30 }, (_, i) => at(50, 50, 46, i / 30)));

export const cuts: Record<string, Cut> = {
  // A record.
  plays: { edge: disc, band: 6, marks: [["thin", circle(50, 50, 35)], ["thin", circle(50, 50, 30)], ["thin", circle(50, 50, 25)], ["line", "M27 32A29 29 0 0 1 38 23.500M73 68A29 29 0 0 1 62 76.5"], ["fill", circle(50, 50, 17)], ["dark", circle(50, 50, 3.5)]] },
  // An hourglass.
  hours: { edge: "M20 5L80 5L80 17C80 34 66 41 60 50C66 59 80 66 80 83L80 95L20 95L20 83C20 66 34 59 40 50C34 41 20 34 20 17Z", band: 7,
    marks: [["fill", "M33 25L67 25C64 32 57 37 50 43C43 37 36 32 33 25Z"], ["fill", "M30 86C32 77 42 72 50 66C58 72 68 77 70 86Z"], ["line", "M50 43L50 66"]] },
  // A flame with the number of days.
  streak: { edge: "M52 3C57 17 78 28 84 50C90 74 74 97 50 97C26 97 10 77 16 54C19 43 27 37 29 24C36 28 40 34 41 41C49 32 54 18 52 3Z", band: 9, text: [50, 69, 26] },
  // A stopwatch with the hours.
  marathon: { edge: "M41 4L59 4L59 13C67 14.5 73 17 78 21L84 15L91 22L85 28C91 35 94 44 94 54C94 79 74 97 50 97C26 97 6 79 6 54C6 44 9 35 15 28L9 22L16 15L22 21C27 17 33 14.5 41 13Z", band: 8,
    marks: [["line", "M50 25L50 30M79 54L74 54M50 83L50 78M21 54L26 54"]], text: [50, 55, 27] },
  // The rose of a compass.
  songs: { edge: burst(16, [48, 25, 34, 25]), band: 7, marks: [["fill", "M50 26L56 50L44 50Z"], ["white", "M50 74L56 50L44 50Z"], ["dark", circle(50, 50, 2.6)]] },
  // A guitar pick.
  artists: { edge: "M50 97C41 97 8 45 6 27C4 11 26 5 50 5C74 5 96 11 94 27C92 45 59 97 50 97Z", icon: [50, 39, 37] },
  // A flower with all sorts of petals.
  genres: { edge: petals(6, 35, 59), band: 7, icon: [50, 50, 38] },
  // A cassette.
  decades: { edge: "M10 17L90 17C94 17 97 20 97 24L97 78C97 82 94 85 90 85L10 85C6 85 3 82 3 78L3 24C3 20 6 17 10 17Z", band: 6,
    marks: [["fill", "M16 29L84 29L84 36L16 36Z"], ["line", circle(32, 54, 9)], ["line", circle(68, 54, 9)], ["white", circle(32, 54, 3)], ["white", circle(68, 54, 3)], ["thin", "M41 54L59 54"], ["thin", "M27 78L32 69L68 69L73 78"]] },
  // A shield full of books.
  library: { edge: "M50 4C61 12 75 15 91 15C93 53 82 81 50 97C18 81 7 53 9 15C25 15 39 12 50 4Z", icon: [50, 46, 38] },
  // An album with the record looking out.
  records: { edge: "M6 11L69 11L69 89L6 89Z", band: 7, behind: [["dark", circle(64, 50, 33)], ["thin", circle(64, 50, 27)], ["thin", circle(64, 50, 21)], ["fill", circle(64, 50, 11)]],
    marks: [["fill", circle(37.5, 41, 17)], ["dark", "M18 44L57 44L57 46L18 46ZM18 50L57 50L57 53L18 53Z"], ["line", "M22 69L53 69"], ["thin", "M22 77L41 77"]] },
  // A loop without an end.
  repeat: { edge: "M50 33C57 22 65 18 74 18C89 18 98 32 98 50C98 68 89 82 74 82C65 82 57 78 50 67C43 78 35 82 26 82C11 82 2 68 2 50C2 32 11 18 26 18C35 18 43 22 50 33Z", band: 8,
    marks: [["line", "M50 50C58 40 65 35 73 35C81 35 85 42 85 50C85 58 81 65 73 65C65 65 58 60 50 50C42 40 35 35 27 35C19 35 15 42 15 50C15 58 19 65 27 65C35 65 42 60 50 50Z"]] },
  favorite: { edge: "M50 95C34 82 3 63 3 34C3 17 15 7 28 7C38 7 46 12 50 21C54 12 62 7 72 7C85 7 97 17 97 34C97 63 66 82 50 95Z", band: 9, icon: [50, 45, 34] },
  // A star for the one star.
  devoted: { edge: burst(10, [50, 29], 50, 53), band: 8, icon: [50, 52, 29] },
  // A boomerang.
  comeback: { edge: "M5 82C5 55 16 12 42 7C66 3 95 36 96 62C96 76 80 78 74 67C68 53 58 36 47 36C37 37 31 60 30 83C28 97 6 96 5 82Z", band: 7,
    marks: [["line", "M13 73L22 75M16 60L25 63M79 47L71 53M71 37L63 43"], ["fill", "M43 16L49 21L43 27L37 22Z"]] },
  // An owl.
  night: { edge: "M12 5C22 15 34 17 50 17C66 17 78 15 88 5C93 17 91 28 90 38C92 72 76 97 50 97C24 97 8 72 10 38C9 28 7 17 12 5Z", band: 7,
    marks: [["white", circle(34, 43, 12)], ["white", circle(66, 43, 12)], ["dark", circle(36, 44, 6)], ["dark", circle(64, 44, 6)], ["fill", "M50 49L56 57L50 66L44 57Z"], ["line", "M33 72C36 76 40 76 43 72M43 82C46 86 54 86 57 82M57 72C60 76 64 76 67 72"]] },
  // A bird that is up already.
  early: { edge: "M3 26C14 32 22 40 30 41C35 23 49 11 65 12C78 13 86 22 88 32L99 38L88 45C89 72 74 91 50 91C28 91 12 75 11 55C10 43 6 35 3 26Z", band: 7,
    marks: [["white", circle(70, 34, 5)], ["dark", circle(71, 34, 2.2)], ["fill", "M27 54C37 50 50 50 60 56C58 72 40 80 27 54Z"], ["line", "M37 60C42 59 47 60 51 62"]] },
  halloween: { edge: "M50 4C74 4 86 22 86 46L88 94L75 84L63 96L50 85L37 96L25 84L12 94L14 46C14 22 26 4 50 4Z", band: 8, marks: [["white", "M31 40C31 32 43 32 43 40C43 49 31 49 31 40Z"], ["white", "M57 40C57 32 69 32 69 40C69 49 57 49 57 40Z"], ["white", "M43 60C43 52 57 52 57 60C57 71 43 71 43 60Z"]] },
  october: { edge: "M44 20L47 5L58 7L56 20C64 15 72 16 78 21C92 24 98 40 97 56C96 76 85 90 71 91C64 96 56 95 50 92C44 95 36 96 29 91C15 90 4 76 3 56C2 40 8 24 22 21C28 16 36 15 44 20Z", band: 8,
    marks: [["fill", "M24 48L34 33L43 48Z"], ["fill", "M57 48L66 33L76 48Z"], ["fill", "M20 58C32 65 68 65 80 58C76 76 64 82 50 82C36 82 24 76 20 58Z"], ["dark", "M38 60L48 62L47 70L39 69ZM55 82L55 75L64 74L63 80Z"]] },
  // A house in the snow.
  holidays: { edge: "M50 4L70 21L70 9L83 9L83 32L97 45L87 52L87 95L13 95L13 52L3 45Z", band: 8, marks: [["white", "M50 17L77 40C72 47 67 38 62 45C58 50 54 42 50 47C46 52 41 42 37 46C32 49 28 39 23 40Z"], ["fill", "M41 85L41 66C41 55 59 55 59 66L59 85Z"], ["fill", "M25 58L35 58L35 68L25 68ZM65 58L75 58L75 68L65 68Z"]] },
  // A firework.
  newyear: { edge: burst(24, [49, 33, 41, 33]), band: 6, marks: [["line", Array.from({ length: 12 }, (_, i) => `M${at(50, 50, 9, i / 12).join(" ")}L${at(50, 50, i % 2 ? 15 : 23, i / 12).join(" ")}`).join("")], ["fill", circle(50, 50, 4)]] },
  // A letter sealed with a heart.
  valentine: { edge: "M5 17L95 17L95 85L5 85Z", band: 6, marks: [["line", "M13 25L50 56L87 25M13 77L38 47M87 77L62 47"], ["fill", "M50 73C43 67 33 60 33 50C33 40 46 38 50 47C54 38 67 40 67 50C67 60 57 67 50 73Z"]] },
  // A rosette with the years.
  anniversary: { edge: petals(12, 31, 41, 50, 40), band: 7, behind: [["fill", "M31 60L22 98L36 90L45 99L50 66Z"], ["fill", "M69 60L78 98L64 90L55 99L50 66Z"]], text: [50, 41, 28] }
};

/** The corners of an outline. Curves turn into short straight cuts. */
export function corners(edge: string): Point[] {
  const list: Point[] = [];
  for (const [, letter, rest] of edge.matchAll(/([MLCQZ])([^MLCQZ]*)/g)) {
    const n = (rest.match(/-?[\d.]+/g) ?? []).map(Number);
    if (letter === "M" || letter === "L") for (let i = 0; i < n.length; i += 2) list.push([n[i], n[i + 1]]);
    if (letter === "C") for (let i = 0; i < n.length; i += 6) {
      const [x, y] = list.at(-1)!;
      const long = Math.hypot(n[i] - x, n[i + 1] - y) + Math.hypot(n[i + 2] - n[i], n[i + 3] - n[i + 1]) + Math.hypot(n[i + 4] - n[i + 2], n[i + 5] - n[i + 3]);
      const steps = Math.max(2, Math.round(long / 10));
      for (let s = 1; s <= steps; s++) {
        const t = s / steps, u = 1 - t;
        list.push([u * u * u * x + 3 * u * u * t * n[i] + 3 * u * t * t * n[i + 2] + t * t * t * n[i + 4], u * u * u * y + 3 * u * u * t * n[i + 1] + 3 * u * t * t * n[i + 3] + t * t * t * n[i + 5]]);
      }
    }
  }
  const [first, end] = [list[0], list.at(-1)!];
  if (Math.hypot(first[0] - end[0], first[1] - end[1]) < 1) list.pop();
  return list;
}
const text = (points: Point[]) => points.map(([x, y]) => `${x.toFixed(1)},${y.toFixed(1)}`).join(" ");

/** Cuts a stone: its facets with how much light each one catches, and the
 * middle. */
export function cut({ edge, band = 8 }: Cut) {
  const rim = corners(edge), count = rim.length;
  const turns = rim.reduce((sum, [x, y], i) => { const [a, b] = rim[(i + 1) % count]; return sum + x * b - a * y; }, 0) > 0 ? 1 : -1;
  // Which way each side looks.
  const out = rim.map(([x, y], i): Point => {
    const [a, b] = rim[(i + 1) % count], long = Math.hypot(a - x, b - y) || 1;
    return [(b - y) / long * turns, (x - a) / long * turns];
  });
  const inner = rim.map(([x, y], i): Point => {
    const before = out[(i + count - 1) % count], after = out[i];
    const middle: Point = [before[0] + after[0], before[1] + after[1]], long = Math.hypot(...middle) || 1;
    // Sharp corners would reach far in.
    const reach = band / Math.max(.5, long / 2);
    return [x - middle[0] / long * reach, y - middle[1] / long * reach];
  });
  const shine = (way: Point, more: number) => Math.max(0, Math.min(1, (-way[0] * .55 - way[1] * .83) * .42 + .46 + more));
  const facets = rim.flatMap((point, i) => {
    const next = (i + 1) % count, way = out[i], flash = Math.abs(Math.sin(i * 2.4 + 1)) * .2 - .06;
    const middle: Point = [(point[0] + rim[next][0] + inner[i][0] + inner[next][0]) / 4, (point[1] + rim[next][1] + inner[i][1] + inner[next][1]) / 4];
    const lean = (by: number): Point => [way[0] - way[1] * by, way[1] + way[0] * by];
    return [
      { d: text([point, rim[next], middle]), light: shine(way, flash) },
      { d: text([point, middle, inner[i]]), light: shine(lean(-.8), flash * .5) },
      { d: text([rim[next], middle, inner[next]]), light: shine(lean(.8), -flash * .5) },
      { d: text([middle, inner[i], inner[next]]), light: shine([way[0] * -.5, way[1] * -.5], flash + .08) }
    ];
  });
  return { rim: text(rim), facets, table: text(inner) };
}
