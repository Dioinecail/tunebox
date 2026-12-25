import { saved } from "./theme";

export const positions = [["top", "Top"], ["bottom", "Bottom"]] as const;
/** Where the player runs across the window. */
export const position = saved("player-position", positions.map(([id]) => id));
position.subscribe(value => { document.documentElement.dataset.player = value; });

export const artworks = [["disc", "Spinning record"], ["square", "Square cover"]] as const;
/** How the player shows the cover of the playing song. The full window has a
 *  switch of its own. */
export const artwork = saved("player-cover", artworks.map(([id]) => id));
