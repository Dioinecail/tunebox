import type { ComponentProps } from "svelte";
import { derived, get, writable } from "svelte/store";
import { commands, type Badge } from "./bindings";
import type Icon from "./components/Icon.svelte";
import { say } from "./desk";
import { dayName, PINS, profile } from "./profile";

type About = { name: string; icon: ComponentProps<typeof Icon>["name"]; /** What a level asks for. */ ask: (goal: number) => string; /** The same once it is done. */ did: (goal: number) => string; /** What the badge is about. */ why: string; unit?: string; /** For the ones that only have one level. */ colors?: [string, string] };
const count = (value: number) => value.toLocaleString();

/** The names and pictures of the badges. badges.rs knows how to earn them. */
export const abouts: Record<string, About> = {
  plays: { name: "On the record", icon: "music", why: "Counts every song you have listened to.", did: goal => `You listened to ${count(goal)} songs`, ask: goal => `Listen to ${count(goal)} songs` },
  hours: { name: "Long player", icon: "hourglass", why: "All the time you have spent with your music.", did: goal => `You listened for ${count(goal)} hours`, ask: goal => `Listen for ${count(goal)} hours`, unit: "hours" },
  streak: { name: "Every single day", icon: "flame", why: "For keeping the music going day after day, without a gap.", did: goal => `You played music ${goal} days in a row`, ask: goal => `Play music ${goal} days in a row`, unit: "days" },
  marathon: { name: "Marathon", icon: "clock", why: "For long days of music. What you play until 5 AM still counts for the evening before.", did: goal => `You listened for ${goal} hours in a day`, ask: goal => `Listen for ${goal} hours in a day`, unit: "hours" },
  songs: { name: "Curious ears", icon: "compass", why: "For trying new songs instead of only the ones you know.", did: goal => `You heard ${count(goal)} different songs`, ask: goal => `Hear ${count(goal)} different songs` },
  artists: { name: "Good company", icon: "Artist", why: "For letting many artists have a turn.", did: goal => `You heard ${count(goal)} different artists`, ask: goal => `Hear ${count(goal)} different artists` },
  genres: { name: "All sorts", icon: "Genre", why: "For a taste that doesn’t stay in one place.", did: goal => `You heard ${goal} genres`, ask: goal => `Hear ${goal} genres` },
  decades: { name: "Time traveler", icon: "return", why: "For listening across the years, going by when the music came out.", did: goal => `You heard music from ${goal} decades`, ask: goal => `Hear music from ${goal} decades` },
  library: { name: "No song left behind", icon: "library", why: "For getting around to all the songs you own.", did: goal => goal === 100 ? "You heard every song in your library" : `You heard ${goal}% of your library`, ask: goal => goal === 100 ? "Hear every song in your library" : `Hear ${goal}% of your library`, unit: "%" },
  records: { name: "Front to back", icon: "Album", why: "For hearing every song of an album on the same day. It needs at least five songs.", did: goal => goal === 1 ? "You heard a whole album in one sitting" : `You heard ${count(goal)} whole albums, each in one sitting`, ask: goal => goal === 1 ? "Hear a whole album in one sitting" : `Hear ${count(goal)} whole albums, each in one sitting` },
  repeat: { name: "On a loop", icon: "repeat", why: "For the song you couldn’t let go of that day.", did: goal => `You played one song ${goal} times in a day`, ask: goal => `Play one song ${goal} times in a day` },
  favorite: { name: "True love", icon: "music", why: "For the song you keep coming back to.", did: goal => `You played one song ${count(goal)} times`, ask: goal => `Play one song ${count(goal)} times` },
  devoted: { name: "Biggest fan", icon: "trophy", why: "For sticking with the artist you love the most.", did: goal => `You played one artist ${count(goal)} times`, ask: goal => `Play one artist ${count(goal)} times` },
  comeback: { name: "Old friends", icon: "refresh", why: "For songs you hadn’t played in six months, and then did.", did: goal => goal === 1 ? "You played a song again after half a year" : `You brought back ${goal} songs after half a year`, ask: goal => goal === 1 ? "Play a song again after half a year" : `Bring back ${goal} songs after half a year` },
  night: { name: "Night owl", icon: "moon", why: "For listening while everyone else is asleep.", did: goal => `You played ${goal} songs between midnight and 5 AM`, ask: goal => `Play ${goal} songs between midnight and 5 AM` },
  early: { name: "Early bird", icon: "sun", why: "For starting the day with music.", did: goal => `You played ${goal} songs between 5 and 8 AM`, ask: goal => `Play ${goal} songs between 5 and 8 AM` },
  halloween: { name: "Trick or treat", icon: "ghost", why: "Only comes out on October 31.", did: () => "You played music on Halloween", ask: () => "Play music on Halloween", colors: ["#ff7a18", "#5b1fa8"] },
  october: { name: "Pumpkin season", icon: "pumpkin", why: "For filling a whole October with music.", did: goal => `You played ${goal} songs in one October`, ask: goal => `Play ${goal} songs in one October`, colors: ["#ffa62b", "#c2410c"] },
  holidays: { name: "Home for the holidays", icon: "snow", why: "For music during the holidays.", did: () => "You played music between December 24 and 26", ask: () => "Play music between December 24 and 26", colors: ["#5fd0a5", "#c4213a"] },
  newyear: { name: "First song of the year", icon: "spark", why: "For starting a new year with a song, between midnight and 1 AM on January 1.", did: () => "You played music in the first hour of a year", ask: () => "Play music in the first hour of a year", colors: ["#ffe08a", "#7a5cff"] },
  valentine: { name: "Mixtape for two", icon: "heart", why: "For love songs, or any songs, on February 14.", did: () => "You played music on Valentine’s Day", ask: () => "Play music on Valentine’s Day", colors: ["#ff8fb0", "#d1134f"] },
  anniversary: { name: "Going steady", icon: "calendar", why: "Counts the years since the first song you played here.", did: goal => goal === 1 ? "You kept listening for a year" : `You kept listening for ${goal} years`, ask: goal => goal === 1 ? "Listen for a year since your first song" : `Listen for ${goal} years since your first song`, unit: "years" }
};
export const sections = [
  { name: "Listening", ids: ["plays", "hours", "streak", "marathon", "repeat", "anniversary"] },
  { name: "Exploring", ids: ["songs", "artists", "genres", "decades", "records", "library"] },
  { name: "Devotion", ids: ["favorite", "devoted", "comeback"] },
  { name: "Right on time", ids: ["night", "early", "halloween", "october", "holidays", "newyear", "valentine"] }
];
/** Every level is another stone in a finer setting. */
export const stones = [
  { name: "Quartz", colors: ["#e9cfd6", "#8d6f84"] }, { name: "Amethyst", colors: ["#c79bff", "#5a22b8"] },
  { name: "Sapphire", colors: ["#7cc4ff", "#1741c9"] }, { name: "Soulgem", colors: ["#d4ff4f", "#ff4d7a"] }
] as const;

/** Shows what a badge is about while the pointer or the focus is on it.
 * Dialogs.svelte draws the card. */
export const peeked = writable<{ badge: Badge; from: Element } | undefined>();
export function peek(element: HTMLElement, badge: Badge) {
  let timer = 0;
  const show = (wait: number) => { clearTimeout(timer); timer = window.setTimeout(() => peeked.set({ badge, from: element }), wait); };
  const hide = () => { clearTimeout(timer); peeked.update(now => now?.from === element ? undefined : now); };
  const enter = (event: PointerEvent) => { if (event.pointerType !== "touch") show(get(peeked) ? 0 : 130); };
  const focus = () => { if (element.matches(":focus-visible, :has(:focus-visible)")) show(0); };
  const events = { pointerenter: enter, pointerleave: hide, pointerdown: hide, focusin: focus, focusout: hide };
  for (const [name, run] of Object.entries(events)) element.addEventListener(name, run as EventListener);
  return { update: (next: Badge) => { badge = next; }, destroy: hide };
}
/** The same in words, for screen readers. */
export function story(badge: Badge) {
  const { name, ask, did } = abouts[badge.id], level = badge.earned.length;
  return `${name}. ${level ? `${did(badge.goals[level - 1])}, ${dayName(last(badge), { month: "long", day: "numeric", year: "numeric" })}` : `Not earned yet: ${ask(badge.goals[0])}`}.`;
}
const amount = (value: number) => (Math.floor(value * 10) / 10).toLocaleString();
/** How far along the next level is. */
export function far(badge: Badge) {
  const goal = badge.goals[badge.earned.length], unit = abouts[badge.id].unit ?? "";
  return unit === "%" ? `${amount(badge.value ?? 0)}% of ${goal}%` : `${amount(badge.value ?? 0)} of ${goal.toLocaleString()}${unit && ` ${unit}`}`;
}

export const badges = writable<{ today: number; list: Badge[] } | undefined>();
export const last = (badge: Badge) => badge.earned.at(-1) ?? -1;
/** From 0 to 1, how much of the next level is done. */
export function progress({ value, goals, earned }: Badge) {
  const goal = goals[earned.length];
  return goal ? Math.max(0, Math.min(1, (value ?? 0) / goal)) : 1;
}
export const levels = (list: Badge[]) => list.reduce((sum, badge) => sum + badge.earned.length, 0);

/** The ones beside the name: chosen, or else the latest and rarest. */
export const pinned = derived([badges, profile], ([$badges, { pins }]) => {
  const earned = ($badges?.list ?? []).filter(badge => badge.earned.length && Object.hasOwn(abouts, badge.id));
  if (pins) return pins.flatMap(id => earned.filter(badge => badge.id === id));
  return [...earned].sort((a, b) => last(b) - last(a) || b.earned.length - a.earned.length).slice(0, 5);
});
/** Shows a badge beside the name or takes it away. Nothing if there is no room,
 *  or if it hasn't been earned yet. */
export function pin(id: string) {
  if (!get(badges)?.list.some(badge => badge.id === id && badge.earned.length)) return;
  const now = get(pinned).map(badge => badge.id);
  if (!now.includes(id) && now.length >= PINS) return;
  return now.includes(id) ? now.filter(other => other !== id) : [...now, id];
}

/** Opens the list of badges. Dialogs.svelte shows it. */
export const showing = writable<{ id?: string } | undefined>();

let asking: Promise<void> | undefined;
/** Counts again and congratulates on new badges. */
export function countBadges() {
  return asking ??= (async () => {
    try {
      const found = await commands.getBadges();
      badges.set(found);
      const fresh = found.list.filter(badge => badge.fresh && Object.hasOwn(abouts, badge.id));
      if (!fresh.length) return;
      const [one] = fresh;
      const goals = one.goals.length > 1 ? `, ${stones[one.earned.length - 1].name}` : "";
      say(fresh.length > 1 ? `You’ve earned ${fresh.length} badges` : `New badge: ${abouts[one.id].name}${goals}`,
        { label: "Show", run: () => showing.set({ id: fresh.length > 1 ? undefined : one.id }) });
    } catch { /* They are counted again after the next song. */ }
    finally { asking = undefined; }
  })();
}
