# Tunebox

Windows 10/11 desktop music player built with Tauri 2, Rust and Svelte 5.
Phase 8 adds Windows integration, gapless predecode and per-user packaging.
See [Windows release notes](WINDOWS-RELEASE.md) for installation, testing and backup recovery.

## Run

Use PowerShell from the project root. Install Visual Studio C++ build tools with
the Windows SDK, stable Rust (MSVC), WebView2 and Node 24 LTS.

```powershell
npm ci
npm start
```

If your global Node version is unsupported, use this local setup instead of
`npm ci` above. The frontend scripts pick up the local runtime automatically.

```powershell
npm install --prefix .tools node@24
.\.tools\node_modules\node\bin\node.exe "$(Split-Path (Get-Command npm.cmd).Source)\node_modules\npm\bin\npm-cli.js" ci
npm start
```

## Portable Windows build

After installing the build prerequisites and dependencies above, run
`npm run portable` (or `.\scripts\portable.ps1`). This builds the x64 release
without an installer and writes `Tunebox_<version>_x64-portable.zip` under
`src-tauri\target\x86_64-pc-windows-msvc\release\bundle\portable\`.

Extract the whole `Tunebox` folder to a writable location and launch
`tunebox.exe`. Windows needs the WebView2 Runtime. The portable build uses
its own `Data` folder beside the executable and can run alongside an installed
copy. The ZIP contains no personal data or music. Music paths are absolute,
so moving between computers may require relinking files.

To upgrade, quit the portable app, back up `Data`, then replace the executable
with the new portable version. Keep `Data` in place.

## Using the library

- Use the **List view** and **Grid view** buttons in the toolbar to switch
  between rows and artwork cards. Tunebox remembers the layout separately for
  each section, including playlist contents and album tracks. Switching keeps
  your search, sort, filters and song selections. In Grid view, hovering a
  song, artist or album cover shows a play button at the bottom right of the
  artwork to play that song, all of the artist’s songs or the whole album.
  Hover over a shortened title, album name or artist name to scroll through
  the full text. Moving the pointer away resets the line.
- Drag one or more folders from Windows Explorer onto **Folders** in the left
  sidebar, or use **+**. Tunebox indexes audio in each folder and its subfolders.
  It skips duplicates and folders already covered by a listed parent. Adding
  a parent later keeps existing entries and shares their songs. Songs appear in batches before background
  hashing finishes. Hashing reads the full files once to support future relinking.
- Browse **Artists**, **Albums** or **Genres**. Searching these views finds
  groups with matching songs. Opening a group shows all its songs. Albums are
  grouped by name and list their artists under the name. Tracks carrying
  different artist or album artist tags stay on one album. Expand a folder to browse its indexed subfolders; each selection includes descendants.
- Click an artist or album name in a song row to open its full library view
  without changing playback. Artist names also work in playlists, the queue
  and Now Playing. Double-click the song title to play it.
- Search by title, artist, album, album artist, genre or custom tag. Words can match
  different fields, including parts of words. Use **••• → Song details** for
  tags, file paths, dates and metadata errors.
- Choose title, artist, album, genre, year, date added, date modified or tags and
  use the arrow to reverse the sort. Album order keeps discs and tracks in
  sequence. Missing track numbers sort last, with title and ID breaking ties.
  The WebView saves the last location and separate sort choices for All songs,
  Artists, Albums, Genres and Folders.
- Tunebox loads the saved library immediately, then checks watched folders
  at startup and after file changes. It batches events for 600 ms, with a
  five-second limit for continuous changes. Every 15 minutes it renews the
  watches and checks for missed events. Use **Rescan** for an immediate
  check, especially on network drives. **Cancel scan** keeps committed batches.
  Offline folders retain their cached tracks. Missing files are marked after
  a successful scan, and files with unreadable tags fall back to their names.
- Right-click any folder in the sidebar and choose **Play folder** to play
  its songs and subfolders in album, disc, and track order. **Stop scanning
  folder** removes the folder from the library without deleting files.
  Add an excluded subfolder again to resume scanning it.
- After a manual **Rescan**, choose **Keep missing** for manual relinking or
  **Remove from library** to hide confirmed missing songs. Playlist entries
  and tags are retained. A later scan restores songs that return. Offline
  folders and incomplete scans don't contribute to the cleanup prompt.
- Covers load as songs scroll into view. Select the artwork beside the
  playback controls to enlarge it. Tunebox prefers embedded front art, then
  other embedded pictures. If neither works, it looks beside the song and
  in artwork subfolders such as `Artwork`, `Covers`, and `Scans`. Tracks
  in `CD1` or `Disc 02` folders can also use the parent album's artwork.
  It recognizes matching song filenames, disc numbers (`CD2 Front.png`,
  `cover02.jpg`), common names like `cover`, `front`, and `folder`, and
  album names. For ambiguous names it favors larger, nearly square images
  and skips obvious back covers and booklet scans. For a reliable override
  when there's no embedded art, put `01 Song.jpg` beside `01 Song.flac`.
  Supported formats are JPEG, PNG, WebP, GIF, and BMP up to 16 MiB.
  Identical images share 64 px and 300 px JPEG thumbnails under the app’s
  local cache directory (`artwork`). Unreferenced thumbnails are cleaned
  at startup and after scans. Missing or unsupported art shows a music note.
- Click the large cover at the top of an album to fill the Tunebox window.
  Scroll to zoom around the pointer, drag with the left mouse button to pan,
  click **Fit** to recenter, or press **Esc** to return to the album.
  Full-resolution covers are cached on demand.

The library and playback settings live in
`%APPDATA%\com.cptcrabhands.tunebox\tunebox.sqlite3`. Migrations run
in order; existing databases are backed up alongside the original before upgrades.

## Custom tags

- Use **••• → Edit tags** on a song, or check songs and choose **Edit tags**.
  After checking one song, **Select all** selects the entire filtered list.
  Type to find existing tags or choose **Create tag**, then **Save tags**.
- When only part of a selection has a tag, the editor shows the assigned
  count. Choose **Add to all**, remove it from the selection, or leave it
  untouched. All changes in one save are applied together.
- In a playlist, **Edit tags** applies to the playlist itself. Check entries
  and use **Edit song tags** to change the underlying songs instead.
- Use the tag filter to **Match any** or **Match all** alongside text search.
  Sorting by tags uses each song’s alphabetically first tag. Untagged songs
  come last in either direction, with ties ordered by title and track ID.
- Open **Tags** in the sidebar to browse songs by tag, edit a name or color,
  merge assignments into another tag, or delete a tag across the library.
  Tags live in SQLite only. They follow relinked songs and leave audio files
  unchanged. M3U exports contain paths only.

## Playlists and moved files

- Open **Playlists → New playlist**, or check songs in any song list and
  choose **Add to playlist**. The **•••** menu adds a single song. Checked
  songs are added in display order, including selections across pages.
- Drag a row by its grip or use the arrows. Each occurrence has its own ID,
  so moving or removing one copy leaves the others in place. Check several
  rows to remove them together or copy them to another playlist.
- **Play playlist** sends the saved order to the queue. Clicking a song
  starts at that occurrence. Queue edits and playlist edits are independent.
- After moving files, add the new root if needed and **Rescan**. Tunebox
  matches missing and newly indexed paths by size, duration and BLAKE3
  content hash. A unique match retains the old track ID. With ambiguous
  copies or missing hashes, use **Relink…** on the unavailable entry or
  **••• → Relink file…** on a missing song. Choosing a file updates all
  playlists referencing the song. Unavailable rows stay in place and are
  skipped during playback.
- **Import…** reads local audio paths from M3U or M3U8 (up to 16 MiB).
  Relative paths start at the playlist directory. Files outside watched
  folders can play without adding their parent folders. Stream URLs,
  explicit UNC paths and unsupported formats are skipped. M3U accepts
  Windows-1252 when UTF-8 decoding fails. **Export…** writes UTF-8, using
  relative paths for songs under the destination directory.

## Playback

Double-click a song to start there in the current list. **Play all**, **Play folder**
and **Play results** capture the entire selection, including songs beyond the
visible page. Changing the filter afterwards does not change the queue.

- Right-click a song or use **•••** for **Play only this song**, **Play album**,
  **Play next** or **Add to queue**. Albums are grouped by name and played in
  disc and track order.
- Open **Queue** at the right of the player bar to jump to a song, move an
  entry up or down, or remove it. Click the position counter to find the
  current entry. Each occurrence of a song is independent.
- **Previous** restarts the current song after three seconds. **Shuffle**
  keeps the current song and randomizes the rest. Turning shuffle off restores
  the original order. Reordering while shuffled edits only the shuffled order.
- **Repeat** cycles through Off, All and One. Automatic advance respects
  repeat-one; manual Next skips to the following song. Missing files are skipped.
- The session saves on changes, every five seconds during playback and on
  normal window close. Tunebox reopens paused with the same queue, position,
  shuffle order, repeat mode and volume. Saving a startup volume in **Settings**
  overrides the restored volume on the next launch.

The player thread decodes with Symphonia, converts to stereo and resamples
to the selected device rate with Rubato. A lock-free ring holds up to 500 ms
of audio to cover short decoder stalls. Seeks invalidate old frames and reset
the converter. Tunebox requests a 60 ms WASAPI buffer and registers the output
thread with Windows Multimedia Class Scheduler Service (MMCSS) when available.
Keep the process at Normal priority. Volume changes take effect at the output
callback; live EQ edits can take up to about half a second to reach the device.
Playback continues across WebView reloads.

A separate worker prepares the next queue occurrence, including shuffle and
repeat, decoding about 500 ms ahead. The player joins the audio in the same
ring and changes the displayed song when the callback crosses the boundary.
Changing the next entry cancels its preparation. Encoder padding, slow storage
or an unreadable next file can still cause an audible break.

## Windows controls

- **Ctrl+,** opens Settings. **Space** toggles playback and **Ctrl+Left/Right**
  navigates the queue. Shortcuts leave text fields and dialogs alone. Windows
  media controls show the title and artist and accept transport commands.
- Hover over Tunebox on the Windows taskbar to use **Previous**, **Play/Pause**,
  **Next** and **Stop** in the thumbnail preview, even while minimized. The
  controls are disabled when the queue is empty; **Stop** is disabled while
  playback is already stopped. Closing to the notification area hides
  the taskbar button until the window is restored.
- **Settings → Audio output** follows the Windows default or remembers a
  device by name. If unavailable, Tunebox tries the default. Check the active
  output shown under the menu. **Refresh** updates the list after plugging in
  hardware. Identically named endpoints share one choice.
- In **Settings → Theme**, choose a dark preset or a light one (Sky, Linen
  or Sage). Change **Main color** for the background or **Accent color** for
  controls and highlights. Changes apply immediately. Select **Custom** to
  return to your saved pair after trying a preset.
- Settings also includes startup volume, music folders and
  diagnostic log export. Logs can contain file paths and panic details.
- **Close to the notification area** is off initially. When enabled, close
  hides the window. Click the icon to restore it or right-click → **Quit**.
- **Open with → Tunebox** replaces the queue with the supplied audio files
  in the running instance. Their parent folders stay outside the library
  unless added separately.

## Equalizer

Open **Equalizer** in the header. It starts flat and bypassed. Turn it on
to hear the ten bands (±12 dB) and preamp (−24 to +12 dB). Double-click
a slider to zero it. Edit a frequency below a slider in whole Hz (20–20,000)
and press Enter or click away to apply. Below each frequency, set **Q**
from 0.1 to 10. Lower Q spreads a boost or cut across more frequencies;
higher Q makes it sharper. At 0 dB, changing Q has no effect on sound.
**Reset to flat** zeros all eleven gains and restores the original center
frequencies and default Q (0.50). Existing profiles keep their saved sound.

**High-pass** cuts frequencies below its cutoff, and **Low-pass** cuts
frequencies above it. Both start off and have a 12 dB/octave slope.
Set the cutoff in Hz or drag the diamond horizontally. Scroll over the
diamond or edit Q to adjust resonance. Like Chrome Web Audio, these two
filters use Q in dB at the cutoff (0.1–10). Large values can cause clipping.
Profiles remember both switches, cutoffs and Q values. **Reset to flat**
turns both filters off and restores 20 Hz and 20,000 Hz respectively.

The curve previews the combined response of the bands and preamp, even
while bypassed. Enable **Show individual bands** to overlay a dashed curve
for each nonzero band, color-matched to its dot and gain label. These curves
exclude preamp. The solid line still shows the combined response. Tunebox
remembers this display preference independently of your EQ profiles.

Drag a dot left or right to change its frequency, or up or
down to adjust gain. Scroll over a dot to raise or lower Q by 0.1, or hold
Shift for 0.01 steps. With a dot focused, use the arrow keys for frequency
and gain and Page Up/Down for Q. The graph uses the last output
sample rate (48 kHz before playback) and skips bands at or above half that
rate. Profiles save frequencies, gains and Q.
If the peak indicator lights up, lower the preamp. It measures the signal
before master volume.

Use **Save as…** for a new profile, **Save** to overwrite the selected one,
or **Revert** to restore its saved curve. Switching profiles replaces the
live curve without changing bypass or master volume. Deleting the current
profile keeps the live sound. Unsaved edits and bypass survive restart.

The player applies EQ after resampling, before the audio ring. Changes
crossfade over 20 ms. Seeks reset filter histories.

## Development

```powershell
npm run bindings   # regenerate src/lib/bindings.ts after changing commands
npm run check
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --locked
# Optional: generate, import, reopen and rescan 10,000 temporary WAV files
cargo test --manifest-path src-tauri/Cargo.toml --locked large_library -- --ignored --nocapture
npm run tauri -- build --debug --no-bundle
npm run tauri -- build  # Release EXE and current-user NSIS installer
```

Run the resulting `src-tauri\target\debug\tunebox.exe` without a dev server.
Windows CI checks the generated bindings, tests, formatting, Clippy, Svelte types
and a release build. Keep both lockfiles and the generated bindings in Git.

## Browse benchmark

```powershell
cargo test --manifest-path src-tauri/Cargo.toml --locked --lib benchmark_browse -- --ignored --nocapture
```

Windows 10, Intel Core i7-9700K, debug build, bundled SQLite. The test
creates 50,000 synthetic tracks under one root, with 500 artists, 5,000
albums with tagged album artists, 20 genres and shuffled title order. Times are means
of five warm runs after one warm-up, in milliseconds. Pages contain 175
rows. Measurements include Rust row conversion and exclude the 180 ms
input debounce, IPC and rendering.

| Query | First page | First page + count | Last page |
| --- | ---: | ---: | ---: |
| All songs, range across 8 sorts × 2 directions (no custom tags assigned) | 1.87–2.17 | 2.96–3.35 | 5.66–6.26 |
| `song 012` (200 matches) | 4.66 | 6.92 | 4.18 |
| `song` (50,000 matches) | 29.00 | 84.21 | 59.24 |
| `so` (short substring, 50,000 matches) | 2.36 | 21.66 | 19.91 |

`EXPLAIN QUERY PLAN` shows ordered index scans for unfiltered pages in
both directions. Caching folder membership removes a correlated lookup
per skipped row. Descending albums use a separate index to preserve track
order. Single-term FTS5 queries check matches in sort order; multi-term
queries look up matching row IDs and sort those rows. Terms shorter than
three characters use substring checks because they have no trigrams.

## Audio checks

Generate short two-tone fixtures with FFmpeg. The first test checks repeated
seeks offline. The second uses the default audio device at low volume to test
the actual player, including error recovery, pause, resume, seeking and stop.
The third checks automatic advance, unavailable files, repeat modes, queue
edits and resuming a duplicated song from a saved position.

```powershell
.\scripts\audio-fixtures.ps1
cargo test --manifest-path src-tauri/Cargo.toml --locked --lib seek_fixtures -- --ignored --nocapture
cargo test --manifest-path src-tauri/Cargo.toml --locked --lib windows_playback -- --ignored --nocapture
cargo test --manifest-path src-tauri/Cargo.toml --locked --lib queue_playback -- --ignored --nocapture
```

### Standalone audio probe

FFmpeg is only needed to generate the test tones. The probe predecodes two
half-second excerpts, one at the start and one after seeking to one second.
Use the fixtures below, which have a pitch change at the seek point.

```powershell
.\scripts\audio-fixtures.ps1
$files = (Get-ChildItem src-tauri/target/fixtures).FullName
npm run probe -- --offline @files
npm run probe -- src-tauri/target/fixtures/tone.wav
```

Offline mode checks for finite, non-silent stereo output at 48 kHz using
Rubato. The last command plays a low 440 Hz tone, reopens the default WASAPI
device, then plays a higher 660 Hz tone. Listen for both pitches.

| Fixture | Symphonia 0.5 features | 44.1 → 48 kHz decode and seek, Windows 10 |
|---|---|---|
| MP3 | `mp3` | Passed |
| FLAC | `flac` | Passed |
| AAC in M4A | `aac`, `isomp4` | Passed |
| Ogg Vorbis | `ogg`, `vorbis` | Passed |
| PCM WAV | `wav`, `pcm` | Passed |
| ALAC in M4A | `alac`, `isomp4` | Passed |

The Phase 2 player also passed the Windows 10 device test for all six fixtures.
Physical listening and Windows 11 coverage are separate checks.

See the [implementation roadmap](implementation-roadmap.md) and
[architecture plan](music-player-plan.md).
