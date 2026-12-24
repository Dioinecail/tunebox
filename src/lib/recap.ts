import { writable } from "svelte/store";
import type { ComponentProps } from "svelte";
import type { Backdrop, Wipe } from "./backdrops";
import type { Badge, Day, Recap_Serialize as Recap } from "./bindings";
import type Icon from "./components/Icon.svelte";
import type { Effect } from "./letters";
import { songs as songCount } from "./play";
import { dayName } from "./profile";

export const formats = [["stories", "Stories"], ["countdown", "Countdown"], ["journey", "Journey"]] as const;
/** How a recap plays out: page by page, as a countdown to number one, or as a
 *  flight from the first song to the last. */
export type Format = typeof formats[number][0];

/** Background, two colors to draw with and the color of words. */
export type Mood = readonly [string, string, string, string];
/** How a recap is painted, how pages change and how words arrive. */
export type Look = { backdrop: Backdrop; moods: readonly Mood[]; wipe: Wipe; effect: Effect; enter: "rise" | "creep" | "hang" | "swell" | "lean" | "open"; rider: ComponentProps<typeof Icon>["name"]; /** Room to leave free at the bottom. */ under?: string };
export type World = "year" | "thaw" | "bloom" | "heat" | "dusk" | "spooky" | "holidays" | "valentine" | "newyear";
/** Every holiday comes in three looks, and nobody knows which one is next. */
export const looks: Record<World, readonly Look[]> = {
  year: [{ backdrop: "year", wipe: "gem", effect: "gem", enter: "rise", rider: "Album", moods: [["#0b0b0c", "#5b8cff", "#ff4d7a", "#ffffff"], ["#d4ff4f", "#5b8cff", "#0b0b0c", "#0b0b0c"], ["#ff4d7a", "#0b0b0c", "#d4ff4f", "#170309"], ["#5b8cff", "#d4ff4f", "#0b0b0c", "#04081a"]] }],
  thaw: [{ backdrop: "thaw", wipe: "circle", effect: "frost", enter: "rise", rider: "Album", moods: [["#0b1f4d", "#3a6bff", "#bfe3ff", "#ffffff"], ["#cfe6ff", "#1d49ff", "#ffffff", "#06123a"], ["#1d49ff", "#0b1f4d", "#9fd0ff", "#ffffff"]] }],
  bloom: [{ backdrop: "bloom", wipe: "flower", effect: "aurora", enter: "open", rider: "Album", moods: [["#0f3d2e", "#ff8fb8", "#b8f26b", "#fffdf4"], ["#ffd1e0", "#ff4f8b", "#2fa06a", "#3b0a20"], ["#b8f26b", "#0f6b45", "#ff8fb8", "#0c2a1f"]] }],
  heat: [{ backdrop: "heat", wipe: "burst", effect: "molten", enter: "open", rider: "Album", moods: [["#4a0f1c", "#ff5a1f", "#ffc629", "#fff4e0"], ["#ffc629", "#ff7a1f", "#e0237a", "#3a0d12"], ["#ff6a2b", "#ffc629", "#7a0f3a", "#2b060d"]] }],
  dusk: [{ backdrop: "dusk", wipe: "wave", effect: "hologram", enter: "lean", rider: "Album", moods: [["#1a1033", "#7a3cff", "#ff7a45", "#ffffff"], ["#ff8a55", "#5a22b8", "#ffd9b8", "#1a1033"], ["#6a2cf0", "#1a1033", "#ffb38a", "#ffffff"]] }],
  spooky: [
    { backdrop: "spooky", wipe: "drip", effect: "slime", enter: "creep", rider: "ghost", moods: [["#120a1f", "#ff7a18", "#7b2ff7", "#ffe9c9"], ["#ff8426", "#1a0b24", "#ffd23f", "#1a0620"], ["#0d1a10", "#8cff3b", "#2f7a3f", "#eaffd8"], ["#2a0f45", "#b06bff", "#ff7a18", "#fff2dd"]] },
    { backdrop: "patch", under: "11vh", wipe: "burst", effect: "flame", enter: "open", rider: "pumpkin", moods: [["#2b1330", "#ff8a1f", "#ffd9a0", "#fff3df"], ["#ff9a2e", "#3a1238", "#fff1d6", "#260a24"], ["#f7e6c8", "#e8590c", "#5b2a6e", "#2b1330"], ["#3d1f5c", "#ffb52e", "#ff6a3d", "#fff1dd"]] },
    { backdrop: "tape", wipe: "slash", effect: "glitch", enter: "lean", rider: "ghost", moods: [["#08080c", "#ff2a3c", "#3ff0ff", "#f4f4f4"], ["#0b1330", "#4d86ff", "#ff2a3c", "#eaf2ff"], ["#a5101c", "#0a0a0a", "#ffd9d2", "#ffffff"]] }
  ],
  holidays: [
    { backdrop: "holidays", wipe: "snow", effect: "frost", enter: "hang", rider: "snow", moods: [["#0b2f26", "#e2384b", "#f4d58d", "#fffaf0"], ["#a3152b", "#f4d58d", "#ffd9c2", "#fff6e8"], ["#0c1d3d", "#5fd0c5", "#a98bff", "#f2f8ff"], ["#f3ead8", "#0f6b4f", "#c1272d", "#12251e"]] },
    { backdrop: "wrap", under: "14vh", wipe: "slash", effect: "gem", enter: "swell", rider: "spark", moods: [["#a81228", "#f7efe0", "#e9b949", "#fff8ec"], ["#f7d9d4", "#c8203a", "#1f7a5a", "#3c0a14"], ["#14583f", "#f3b6b0", "#e9c46a", "#fffaf0"], ["#f6efe2", "#c8203a", "#17684b", "#2a0e10"]] },
    { backdrop: "knit", under: "12vh", wipe: "wave", effect: "gold", enter: "rise", rider: "heart", moods: [["#7c1f24", "#f4ead6", "#e0a94f", "#fff6e6"], ["#23402f", "#f4ead6", "#e0704a", "#fbf4e4"], ["#efe3cc", "#a8322c", "#2f5d4a", "#33150f"], ["#22324e", "#f4ead6", "#e2675d", "#f5f1e6"]] }
  ],
  valentine: [
    { backdrop: "valentine", wipe: "heart", effect: "hologram", enter: "swell", rider: "heart", moods: [["#3d0a21", "#ff4d7e", "#ffb3c7", "#fff0f4"], ["#ffc9d8", "#ff4d7e", "#ffffff", "#4a0620"], ["#d3174a", "#ffc2d4", "#7d0f33", "#ffffff"]] },
    { backdrop: "letter", wipe: "slash", effect: "aurora", enter: "rise", rider: "heart", moods: [["#f9ecdf", "#c81e4a", "#5b6fb5", "#4a1020"], ["#c81e4a", "#fbe3e0", "#5a0f28", "#fff6f1"], ["#f6c9cf", "#a3153c", "#ffffff", "#470d1e"]] },
    { backdrop: "neon", wipe: "heart", effect: "neon", enter: "lean", rider: "heart", moods: [["#12061f", "#ff3d9a", "#41e3ff", "#fff0fa"], ["#2a0748", "#ff6ad0", "#ffd84a", "#fff2fb"], ["#061a33", "#41e3ff", "#ff4fa3", "#eefbff"]] }
  ],
  newyear: [
    { backdrop: "newyear", wipe: "star", effect: "galaxy", enter: "swell", rider: "spark", moods: [["#0c0d1c", "#ffd76a", "#a08cff", "#fffaf0"], ["#ffd76a", "#7a4a00", "#ffffff", "#17120a"], ["#1a1f5c", "#ffd76a", "#ff7ec7", "#ffffff"]] },
    { backdrop: "deco", wipe: "flower", effect: "gold", enter: "open", rider: "spark", moods: [["#0d0d0d", "#d9b25f", "#f6ecd2", "#fbf3df"], ["#0c3a33", "#e2bd6c", "#f3e6c8", "#fdf6e6"], ["#ecd9ab", "#151311", "#8a6420", "#151311"]] },
    { backdrop: "disco", wipe: "circle", effect: "hologram", enter: "lean", rider: "Album", moods: [["#170a33", "#ff5fd2", "#5fe8ff", "#ffffff"], ["#ff5aa6", "#2b0a4d", "#fff27a", "#25031b"], ["#2b1bd0", "#ff7adf", "#8ffcff", "#ffffff"]] }
  ]
};
const formatOf: Record<World, Format> = { year: "stories", thaw: "stories", bloom: "countdown", heat: "journey", dusk: "countdown", spooky: "journey", holidays: "stories", valentine: "journey", newyear: "countdown" };

const picks = new Map<string, number>();
/** Counts up whenever a recap gets another look. */
export const rolls = writable(0);
/** The look a recap opens with next time. Its poster already shows it. */
export function lookOf({ id, world }: Edition): Look {
  if (!picks.has(id)) picks.set(id, Math.floor(Math.random() * looks[world].length));
  return looks[world][picks.get(id)!];
}
/** Draws one of the other looks for the next time. */
export function reroll({ id, world }: Edition) {
  const many = looks[world].length;
  if (many < 2) return;
  picks.set(id, ((picks.get(id) ?? 0) + 1 + Math.floor(Math.random() * (many - 1))) % many);
  rolls.update(count => count + 1);
}

export type Edition = {
  id: string; world: World; format: Format; year: number;
  /** What it says in large letters, and what stands below. */
  title: string; detail: string; name: string;
  /** The same without the year. */
  when: string;
  from: number; to: number; plays: number;
  /** The first day it can be watched, and how many plays it takes. */
  opens: number; need: number;
  /** Unlocked while its time still runs, finished, or not unlocked yet. */
  state: "now" | "ready" | "locked";
};
const day = (year: number, month: number, date: number) => Date.UTC(year, month - 1, date) / 86_400_000;
const quarters = ["thaw", "bloom", "heat", "dusk"] as const;
const spans = ["January to March", "April to June", "July to September", "October to December"];
const ordinals = ["first", "second", "third", "fourth"];

type Plan = Pick<Edition, "world" | "title" | "when" | "detail" | "name" | "from" | "to" | "opens" | "need">;
/** The recaps of a year in the order they open. */
function plans(year: number): Plan[] {
  return [
    { world: "year" as const, title: String(year), when: "Your whole year", detail: "Your whole year", name: `your ${year}`, from: day(year, 1, 1), to: day(year, 12, 31), opens: day(year, 12, 1), need: 50 },
    // A quarter opens in its last week.
    ...quarters.map((world, i) => ({ world, title: `Q${i + 1}`, when: spans[i], detail: `${spans[i]} ${year}`, name: `your ${ordinals[i]} quarter of ${year}`, from: day(year, i * 3 + 1, 1), to: day(year, i * 3 + 4, 1) - 1, opens: day(year, i * 3 + 4, 1) - 7, need: 25 })),
    { world: "valentine" as const, title: "Valentine’s", when: "February 1 to 14", detail: `February 1 to 14, ${year}`, name: `Valentine’s ${year}`, from: day(year, 2, 1), to: day(year, 2, 14), opens: day(year, 2, 14), need: 10 },
    { world: "spooky" as const, title: "October", when: "Spooky season", detail: `Spooky season ${year}`, name: `October ${year}`, from: day(year, 10, 1), to: day(year, 10, 31), opens: day(year, 10, 25), need: 10 },
    { world: "holidays" as const, title: "Holidays", when: "December 1 to 26", detail: `December 1 to 26, ${year}`, name: `the holidays ${year}`, from: day(year, 12, 1), to: day(year, 12, 26), opens: day(year, 12, 24), need: 10 },
    { world: "newyear" as const, title: "New Year", when: `Into ${year + 1}`, detail: `Into ${year + 1}`, name: `the turn to ${year + 1}`, from: day(year, 12, 27), to: day(year + 1, 1, 2), opens: day(year, 12, 31), need: 10 }
  ].sort((a, b) => a.opens - b.opens);
}

/** The recaps by year, newest year first: the unlocked ones, and those that can
 *  still be unlocked. */
export function editions(days: Day[], today: number): { year: number; list: Edition[] }[] {
  // The turn of the year belongs to the old one.
  const first = new Date((days[0]?.day ?? today) * 86_400_000).getUTCFullYear() - 1;
  const last = new Date(today * 86_400_000).getUTCFullYear();
  return Array.from({ length: last - first + 1 }, (_, i) => last - i).map(year => ({
    year, list: plans(year).map((plan): Edition => {
      const plays = days.reduce((sum, at) => at.day >= plan.from && at.day <= plan.to ? sum + at.plays : sum, 0);
      const open = today >= plan.opens && plays >= plan.need;
      return { ...plan, year, id: `${plan.world}-${plan.from}`, plays, format: formatOf[plan.world], state: !open ? "locked" : plan.to >= today ? "now" : "ready" };
    }).filter(edition => edition.state !== "locked" || edition.to >= today)
  })).filter(({ list }) => list.length);
}

/** The unlocked recaps, the latest one first. */
export const unlocked = (years: ReturnType<typeof editions>) => years.flatMap(({ list }) => list.filter(edition => edition.state !== "locked")).sort((a, b) => b.opens - a.opens);

/** The recap to point out on the home page: one that has just been unlocked. */
export const recent = ({ opens }: Edition, today: number) => today - opens <= 21;
export const current = (days: Day[], today: number) => unlocked(editions(days, today)).find(edition => recent(edition, today));

/** What it takes to unlock a recap. */
export function waits({ opens, need, plays, from, to }: Edition, today: number) {
  const date = (at: number) => dayName(at, { month: "long", day: "numeric" });
  const left = Math.max(0, need - plays);
  return {
    short: today < opens ? date(opens) : `${plays} of ${need} songs`,
    title: today < opens ? `Opens ${date(opens)}` : `${songCount(left)} to go`,
    ask: !left ? "You’ve played enough for it. Now it only takes time." : from > today ? `Play ${songCount(need)} between ${date(from)} and ${date(to)}.` : `Play ${songCount(left)}${plays ? " more" : ""} by ${date(to)}.`
  };
}

const kept = (() => { try { const list = JSON.parse(localStorage.getItem("recaps-watched") ?? "[]"); return Array.isArray(list) ? list.map(String) : []; } catch { return []; } })();
/** Recaps that have been opened. The others are marked as new. */
export const watched = writable<string[]>(kept);
watched.subscribe(list => localStorage.setItem("recaps-watched", JSON.stringify(list)));

/** The recap on screen. Dialogs.svelte shows it. */
export const watching = writable<Edition | undefined>();
export function watch(edition: Edition) {
  watched.update(list => list.includes(edition.id) ? list : [...list, edition.id]);
  watching.set(edition);
}

export type Scene = {
  at: "ready" | "title" | "time" | "busy" | "genres" | "artist" | "artists" | "song" | "songs" | "album" | "found" | "repeat" | "clock" | "year" | "months" | "type" | "badges" | "place" | "first" | "last" | "end";
  seconds: number; place?: number; of?: "song" | "artist";
};

/** The pages of a recap, leaving out what there is nothing to say about. */
export function script(recap: Recap, format: Format, world: World, badges: Badge[]): Scene[] {
  const { stats } = recap;
  const artists = stats.top_artists.length, songs = stats.top_songs.length;
  const has: Partial<Record<Scene["at"], boolean>> = {
    busy: stats.days.length > 0 && !!stats.best_day && stats.best_day.plays > 1 && stats.songs > 1, genres: stats.genres.length > 1, artist: artists > 0, artists: artists > 2, song: songs > 0, songs: songs > 2,
    album: stats.top_albums.length > 0, found: !!recap.found && stats.discovered > 0, repeat: (stats.repeat?.plays ?? 0) > 2, clock: stats.plays > 4, year: !!recap.year && stats.decades.length > 0,
    months: recap.months.length > 2, badges: badges.length > 0, first: !!recap.first, last: !!recap.last && recap.last.id !== recap.first?.id
  };
  const pages = (...list: [Scene["at"], number][]): Scene[] => list.filter(([at]) => has[at] ?? true).map(([at, seconds]) => ({ at, seconds }));
  if (format === "countdown") {
    const down = (of: "song" | "artist", most: number, seconds: number): Scene[] => {
      const count = Math.min(most, of === "song" ? songs : artists);
      return Array.from({ length: count }, (_, i) => ({ at: "place", place: count - i, of, seconds: count - i === 1 ? seconds + 2.4 : seconds }));
    };
    return [...pages(["ready", 3.1], ["title", 4.6], ["time", 5]), ...down("artist", 3, 3.4), ...pages(["genres", 5.4]), ...down("song", 5, 3.4), ...pages(["type", 6], ["end", 0])];
  }
  if (format === "journey") return pages(["title", 5], ["first", 5], ["busy", 6], ["found", 5.6], ["months", 7], ["repeat", 5.4], ["artist", 5.8], ["album", 5.4], ["clock", 5.8], ["song", 6], ["badges", 5.4], ["last", 5], ["type", 6.4], ["end", 0]);
  return pages(["title", 5], ["time", 5.6], ["busy", 6], ["genres", 5.8], ["artist", 5.6], ["artists", 6], ...(world === "year" ? [["months", 7] as [Scene["at"], number]] : []), ["found", 5.6], ["repeat", 5.4], ["song", 6], ["songs", 6], ["album", 5.4], ["clock", 5.8], ["year", 5.4], ["badges", 5.4], ["type", 6.4], ["end", 0]);
}

type Lines = Partial<Record<Exclude<Scene["at"], "ready" | "place">, string>>;
const usual = (edition: Edition, recap: Recap): Required<Lines> => ({
  title: edition.world === "year" ? "This was" : "This was your",
  time: "You listened for", busy: "Your biggest day was", genres: "This is what you played",
  artist: "Nobody came close to", artists: "Your top five artists", song: "And your number one is", songs: "Your top five songs", album: "The album you lived in",
  found: recap.stats.discovered === 1 ? "One song was new to you" : `${songCount(recap.stats.discovered)} were new to you`,
  repeat: "Some songs you just can’t leave alone", clock: "Your music is loudest around", year: "On average, your music came out in", months: "A different favorite every month",
  type: "That makes you", badges: "You earned something on the way", first: "It all started with", last: "The latest one was", end: edition.title
});
const themed: Partial<Record<World, (recap: Recap) => Lines>> = {
  spooky: recap => ({
    title: "Something stirred in your", time: "Your speakers were possessed for", busy: "The night the neighbors heard it", genres: "What was bubbling in the cauldron",
    artist: "One name kept whispering", artists: "At midnight, they gather", song: "It would not stay buried", songs: "Five songs that rose again", album: "Behind the creaking door",
    found: `${songCount(recap.stats.discovered)} crept in for the first time`, repeat: "It came back. And back. And back.", clock: "The hour you appear", year: "Your music was dug up from",
    months: "Every moon had a master", type: "Unmasked, you are", badges: "You found these in the crypt", first: "It began with a creak and", last: "Then the lights went out", end: "October, unearthed"
  }),
  holidays: recap => ({
    title: "Unwrap your", time: "Music kept the house warm for", busy: "The merriest day of all", genres: "What went into the cookie dough",
    artist: "The star on top of your tree", artists: "Five names on the nice list", song: "The bell you rang the most", songs: "Five gifts you kept unwrapping", album: "The one by the fireplace",
    found: `${songCount(recap.stats.discovered)} unwrapped for the first time`, repeat: "Once more, with sleigh bells", clock: "When the lights come on", year: "Your ornaments date back to",
    type: "This season, you were", badges: "In your stocking", first: "First through the chimney", last: "Still playing by the fire", end: "Happy holidays"
  }),
  valentine: recap => ({
    title: "Will you be my", time: "You two spent", busy: "The day you fell hardest", genres: "Your type",
    artist: "Your one true love", artists: "Five you keep close", song: "They’re playing your song", songs: "Five songs you fell for", album: "The one you stayed in with",
    found: `${songCount(recap.stats.discovered)} had a first date with you`, repeat: "You couldn’t get enough", clock: "Your heart beats loudest around", year: "An old flame from",
    type: "In love, you are", badges: "Signed, sealed, delivered", first: "Love at first listen", last: "And you’re still holding on to", end: "Yours, always"
  }),
  newyear: recap => ({
    title: "Three, two, one", time: "You danced across midnight for", busy: "The night of the big party", genres: "On the dance floor",
    artist: "First on the guest list", artists: "The guest list", song: "The one everybody sang", songs: "Five songs at midnight", album: "The one that kept spinning",
    found: `${songCount(recap.stats.discovered)} you’ll take along`, repeat: "Encore, encore", clock: "The party peaks around", year: "Your midnight throwbacks are from",
    type: "This year, you’ll be", badges: "To take into the new year", first: "The first cork popped for", last: "And the last dance went to", end: "Here’s to the next one"
  })
};
export const lines = (edition: Edition, recap: Recap) => ({ ...usual(edition, recap), ...themed[edition.world]?.(recap) });

type Kind = "explorer" | "loyal" | "repeater" | "night" | "early" | "collector" | "mixer" | "weekend";
const kinds: Record<Kind, { name: string; spooky: string; holidays: string; about: string; icon: "compass" | "heart" | "repeat" | "moon" | "sun" | "return" | "mix" | "calendar" }> = {
  explorer: { name: "The Explorer", spooky: "The Ghost Hunter", holidays: "The Sleigh Driver", icon: "compass", about: "You rarely play the same song twice. There’s always another one to find." },
  loyal: { name: "The Loyalist", spooky: "The Familiar", holidays: "The Head Elf", icon: "heart", about: "When you love an artist, you stay. Everyone else gets what’s left." },
  repeater: { name: "The Repeater", spooky: "The Poltergeist", holidays: "The Bell Ringer", icon: "repeat", about: "A good song deserves another go. And another one after that." },
  night: { name: "The Night Owl", spooky: "The Vampire", holidays: "The Chimney Climber", icon: "moon", about: "Your music starts when everyone else’s stops." },
  early: { name: "The Early Bird", spooky: "The Scarecrow", holidays: "The First One Up", icon: "sun", about: "The day hasn’t begun until the first song has." },
  collector: { name: "The Time Traveler", spooky: "The Mummy", holidays: "The Ghost of Songs Past", icon: "return", about: "Your music has been around for a while, and you know exactly why." },
  mixer: { name: "The Mixer", spooky: "The Witch", holidays: "The Eggnog Maker", icon: "mix", about: "One genre is never enough. You throw them all in and stir." },
  weekend: { name: "The Weekender", spooky: "The Werewolf", holidays: "The Snow Angel", icon: "calendar", about: "You save it all up for Saturday and Sunday." }
};
/** What the numbers say about the listener: the trait that stands out most. */
export function listener({ stats, year }: Recap, world: World) {
  const all = Math.max(1, stats.plays);
  const sum = (list: number[]) => list.reduce((a, b) => a + b, 0);
  const now = new Date(stats.today * 86_400_000).getUTCFullYear();
  // Each is about 1 where it starts to be remarkable.
  const scores: Record<Kind, number> = {
    explorer: stats.songs / all / .72 * Math.min(1, all / 20), loyal: (stats.top_artists[0]?.plays ?? 0) / all / .34 * Math.min(1, stats.artists / 3),
    repeater: (stats.top_songs[0]?.plays ?? 0) / all / .16 * Math.min(1, stats.songs / 4), night: sum([...stats.hours.slice(0, 5), ...stats.hours.slice(22)]) / all / .36,
    early: sum(stats.hours.slice(5, 9)) / all / .26, collector: year ? (now - year) / 32 : 0,
    mixer: stats.genres.length >= 5 ? .42 / Math.max(.12, (stats.genres[0]?.plays ?? 0) / all) / 1.6 : 0, weekend: (stats.weekdays[0] + stats.weekdays[6]) / all / .5
  };
  const kind = (Object.keys(scores) as Kind[]).reduce((best, id) => scores[id] > scores[best] ? id : best);
  const { name, spooky, holidays, about, icon } = kinds[kind];
  return { name: world === "spooky" ? spooky : world === "holidays" ? holidays : name, about, icon };
}

/** A comparison that makes a length of time easier to picture. */
export function likeness(ms: number) {
  const minutes = ms / 60_000;
  if (minutes >= 2 * 1440) return `That’s ${(minutes / 1440).toLocaleString("en", { maximumFractionDigits: 1 })} days without a break.`;
  if (minutes >= 400) return `That’s ${Math.round(minutes / 42).toLocaleString()} albums back to back.`;
  if (minutes >= 180) return `Long enough to watch ${Math.round(minutes / 105)} movies.`;
  return "";
}
export const hourName = (hour: number) => `${hour % 12 || 12} ${hour < 12 ? "AM" : "PM"}`;
