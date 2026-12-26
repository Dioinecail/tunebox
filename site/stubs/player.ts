import { readable } from "svelte/store";

/** Nothing plays in the app, because there is none. */
export const player = readable<undefined>(undefined);
