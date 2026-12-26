// Points the download buttons at the newest release. Without an answer they
// open the page with all of them.
import { all, find } from "./clock";

type Release = { tag_name: string; html_url: string; assets: { name: string; size: number; browser_download_url: string }[] };
const HOME = "https://github.com/Dioinecail/tunebox/";
const KEY = "soulgem-release";

async function newest(): Promise<Release> {
  const kept = sessionStorage.getItem(KEY);
  if (kept) return JSON.parse(kept);
  const answer = await fetch("https://api.github.com/repos/Dioinecail/tunebox/releases/latest", { headers: { Accept: "application/vnd.github+json" } });
  if (!answer.ok) throw new Error(`GitHub answered ${answer.status}`);
  const { tag_name, html_url, assets }: Release = await answer.json();
  const release = { tag_name, html_url, assets: assets.map(({ name, size, browser_download_url }) => ({ name, size, browser_download_url })) };
  sessionStorage.setItem(KEY, JSON.stringify(release));
  return release;
}

export async function release() {
  let found: Release;
  try { found = await newest(); } catch { return; /* The buttons already lead to the releases. */ }
  const version = found.tag_name.replace(/^v/, "");
  const files = { setup: found.assets.find(file => file.name.endsWith("-setup.exe")), portable: found.assets.find(file => file.name.endsWith("-portable.zip")) };
  for (const button of all<HTMLAnchorElement>("[data-download]")) {
    const file = files[button.dataset.download as keyof typeof files];
    if (file?.browser_download_url.startsWith(HOME)) button.href = file.browser_download_url;
  }
  const size = files.setup && ` · ${(files.setup.size / 1024 / 1024).toFixed(0)} MB`;
  for (const line of all("[data-version]")) line.textContent = `Version ${version}${size ?? ""}`;
  if (found.html_url.startsWith(HOME)) find<HTMLAnchorElement>("[data-notes]").href = found.html_url;
}
