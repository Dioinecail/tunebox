// The player along the bottom. Its song is the page: the timeline shows how far
// down you are, and every section is a track with a cover of its own.
import { all, calm, clamp, every, find } from "./clock";
import { turntable } from "./record";
import { playing, toggle } from "./sound";
import { covers } from "./wall";

export function deck(node: HTMLElement) {
  const tracks = all("[data-track]");
  const [title, place] = [find("strong", node), find("small", node)];
  const needle = find<HTMLInputElement>(".needle", node);
  const platter = find(".platter", node);
  const record = find(".record", node);
  let current = -1;
  let filled = -1;
  node.hidden = false;
  document.body.classList.add("decked");
  turntable(record);

  const length = () => document.documentElement.scrollHeight - innerHeight;
  needle.addEventListener("input", () => scrollTo({ top: Number(needle.value) / 1000 * length(), behavior: "instant" }));

  function change(next: number) {
    const first = current < 0;
    current = next;
    const { track, cover } = tracks[next].dataset;
    title.textContent = track!;
    place.textContent = `Track ${next + 1} of ${tracks.length}`;
    const print = Object.assign(new Image(400, 400), { alt: "", src: covers[cover!] });
    if (first || calm()) { platter.replaceChildren(print); return; }
    // The old record is lifted off and the next one put down.
    record.animate([{ transform: "none" }, { transform: "translateY(-26px) rotate(-16deg) scale(.86)", opacity: 0 }], { duration: 170, easing: "cubic-bezier(.4, 0, 1, 1)" }).finished.then(() => {
      platter.replaceChildren(print);
      record.animate([{ transform: "translateY(-30px) rotate(14deg) scale(.9)", opacity: 0 }, { transform: "none", opacity: 1 }], { duration: 420, easing: "cubic-bezier(.2, .8, .2, 1)" });
    }, () => {});
  }
  every(() => {
    const at = clamp(scrollY / Math.max(1, length()));
    if (Math.abs(at - filled) > .0004) {
      filled = at;
      needle.style.setProperty("--fill", `${(at * 100).toFixed(2)}%`);
      if (document.activeElement !== needle || Math.abs(Number(needle.value) / 1000 - at) > .002) needle.value = String(Math.round(at * 1000));
    }
    let next = 0;
    tracks.forEach((track, i) => { if (track.getBoundingClientRect().top < innerHeight * .55) next = i; });
    if (at > .995) next = tracks.length - 1;
    if (next !== current) { change(next); needle.setAttribute("aria-valuetext", tracks[next].dataset.track!); }
  });

  // One big download button on screen at a time is enough.
  const others = new Set<Element>();
  const watch = new IntersectionObserver(entries => {
    for (const { target, isIntersecting } of entries) isIntersecting ? others.add(target) : others.delete(target);
    tidy();
  });
  // The timeline mustn't change its length in somebody's hand.
  let held = false;
  const tidy = () => { if (!held) node.classList.toggle("quiet", others.size > 0); };
  needle.addEventListener("pointerdown", () => { held = true; });
  for (const end of ["pointerup", "pointercancel"]) addEventListener(end, () => { held = false; tidy(); });
  for (const button of all(".big[data-download], .huge[data-download]")) watch.observe(button);

  for (const button of all<HTMLButtonElement>("[data-play]")) button.onclick = () => void toggle();
  playing.subscribe(on => {
    for (const button of all<HTMLButtonElement>("[data-play]")) {
      button.classList.toggle("on", on);
      find("use", button).setAttribute("href", on ? "#pause" : "#play");
      const label = button.querySelector("span");
      if (label) label.textContent = on ? "Turn the sound off" : "Turn the sound on";
      else button.ariaLabel = on ? "Pause the song" : "Play the song";
    }
  });
}
