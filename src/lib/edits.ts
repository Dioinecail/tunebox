import { commands, type CoverEdit, type EditFailure, type EditProblem, type SongEdit_Deserialize as SongEdit, type TrackDetail_Serialize as Detail } from "./bindings";
import { say, warn } from "./desk";
import { songs } from "./play";

export const fields = {
  title: "Title", artist: "Artist", album: "Album", album_artist: "Album artist",
  genre: "Genre", year: "Year", track_no: "Track", disc_no: "Disc"
} as const;
export type Field = keyof typeof fields;
export const numeric = (field: Field) => field === "year" || field === "track_no" || field === "disc_no";
export type Values = Record<Field, string>;

/** What a song's tags say now, as text to edit. */
export function values({ track, ...detail }: Detail): Values {
  return {
    title: track.title,
    // Names Soulgem shows for songs without one.
    artist: track.artist === "Unknown Artist" ? "" : track.artist,
    album: track.album === "Unknown Album" ? "" : track.album ?? "",
    album_artist: detail.album_artist ?? "", genre: detail.genre ?? "",
    year: detail.year ? String(detail.year) : "", track_no: detail.track_no ? String(detail.track_no) : "", disc_no: detail.disc_no ? String(detail.disc_no) : ""
  };
}

/** Only the fields that change, or nothing when they all stay the same. */
export function edit(id: number, now: Values, next: Partial<Values>): SongEdit | undefined {
  const entries = (Object.keys(next) as Field[]).filter(f => next[f] !== undefined && next[f]!.trim() !== now[f])
    .map(f => [f, numeric(f) ? Number(next[f]!.trim() || 0) : next[f]!.trim()]);
  return entries.length ? { id, ...Object.fromEntries(entries) } : undefined;
}

export const problems: Record<EditProblem, string> = {
  Missing: "The file is missing.",
  ReadOnly: "The file is write-protected, or Windows doesn’t let Soulgem change it.",
  InUse: "Another program is using the file.",
  DiskFull: "The disk is full.",
  Unsupported: "This kind of file can’t hold these tags.",
  Failed: "The file couldn’t be changed. It is as it was."
};

/** Write into the files. Returns the songs that stayed as they were. */
export async function write(edits: SongEdit[], cover: CoverEdit): Promise<EditFailure[]> {
  const { saved, failed } = await commands.editSongs(edits, cover);
  if (!failed.length) say(`${songs(saved)} saved`);
  else if (saved) warn(`${songs(saved)} saved. ${failed.length === 1 ? "One song" : songs(failed.length)} couldn’t be changed.`);
  return failed;
}
export const blocked = (error: unknown) => error === "ScanBusy" ? "Wait for the library update to finish, then try again."
  : error === "InvalidFile" ? "This picture can’t be used. Choose another one." : "Couldn’t save the changes. Try again.";
