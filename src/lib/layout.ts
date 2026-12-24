import { saved } from "./theme";

export const positions = [["top", "Top"], ["bottom", "Bottom"]] as const;
/** Where the player runs across the window. */
export const position = saved("player-position", positions.map(([id]) => id));
position.subscribe(value => { document.documentElement.dataset.player = value; });
