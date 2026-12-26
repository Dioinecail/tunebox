<h1 align="center"><a href="https://github.com/Dioinecail/tunebox/releases/latest"><img src="site/readme/hero.svg" alt="Soulgem. Your own music files, with a light show" width="100%"></a></h1>

<p align="center"><a href="https://github.com/Dioinecail/tunebox/releases/latest"><img src="site/readme/download.png" alt="Download for Windows" width="286"></a></p>

<p align="center">Free for Windows 10 and 11, 64-bit. There is an installer, and a portable ZIP that runs from any folder.<br>The files aren’t signed, so Windows may show a warning when you open them.</p>

Soulgem plays the MP3, FLAC, WAV, M4A, AAC, ALAC and OGG files on your PC and turns
whatever is on into one of 26 live visualizers.

![The Soulgem library: a wall of album covers, with playlists and folders on the left and the playing record on top](site/assets/library.webp)

- **Your music, your folders.** Drop them onto the window. Soulgem reads the tags, finds
  the covers and notices when something changes.
- **A record that spins.** The cover fills the disc, and the visualizer takes its colors
  from the theme, from the cover or at random.
- **Sixteen themes**, or one of your own from four colors.
- **A profile page** with your stats, badges you earn by listening, recaps, moving banners
  and your name in 12 fonts and 20 effects.
- **The rest:** gapless playback, a ten-band equalizer, lyrics that follow the song, mixes
  built from how your songs sound, a miniplayer, and playlists from MusicBee or M3U.
- **Private.** What you listen to is counted on your computer and never leaves it.

![A Soulgem profile with top artists, top songs and earned badges](site/assets/stats.webp)

All music and names in the pictures are made up. Some covers and banners follow
pictures by [other artists](#artwork).

## About this repository

Soulgem is built with Tauri 2, Rust and Svelte 5. See the
[Windows release notes](WINDOWS-RELEASE.md) for installation, testing and backup recovery.

Soulgem was called Tunebox. The repository, the app identifier and the data
folder keep the old name so existing libraries open unchanged.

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
without an installer and writes `Soulgem_<version>_x64-portable.zip` under
`src-tauri\target\x86_64-pc-windows-msvc\release\bundle\portable\`.

Extract the whole `Soulgem` folder to a writable location and launch
`soulgem.exe`. Windows needs the WebView2 Runtime. The portable build uses
its own `Data` folder beside the executable and can run alongside an installed
copy. The ZIP contains no personal data or music. Music paths are absolute,
so moving between computers may require relinking files.

The portable app [updates itself](#updates) too. To do it by hand, quit it, back up
`Data`, then replace the executable with the new portable version. Keep `Data` in place.

## Home

- **Pick of the day** suggests one album. **Speed dial** holds nine songs you
  play often; press **1**–**9** on Home to start one.
- Mixes rotate by themselves and pause under the pointer. They come from your
  own library: heavy rotation, songs you have not played for a while or at all,
  remixes, and single artists, genres and decades. New ones appear every day.
  **Spin again** reshuffles them now.
- Suggestions use the local `plays` table. A song counts as played after 30
  seconds or half its length, whichever comes first. Skips and seeks do not
  count. Your listening history never leaves the computer.

## Using the library

- **Library → Albums** shows every cover. Click one to slide it open and see
  its songs; click it again or press **Esc** to close. The letters jump through
  the wall, and the menu sorts by name, artist, newest or year.

- Use the **List view** and **Grid view** buttons in the toolbar to switch
  between rows and artwork cards. Soulgem remembers the layout separately for
  each section, including playlist contents and album tracks. Switching keeps
  your search, sort, filters and song selections. In Grid view, hovering a
  song, artist or album cover shows a play button at the bottom right of the
  artwork to play that song, all of the artist’s songs or the whole album.
  Hover over a shortened title, album name or artist name to scroll through
  the full text. Moving the pointer away resets the line.
- Drag one or more folders from Windows Explorer anywhere onto the window, or
  use **+** beside **Folders**. A record fills up while the songs are added;
  choose **Keep browsing** to carry on in the background. Soulgem indexes audio
  in each folder and its subfolders.
  It skips duplicates and folders already covered by a listed parent. Adding
  a parent later keeps existing entries and shares their songs. Songs appear in batches before background
  hashing finishes. Hashing reads the full files once to support future relinking.
- Browse **Artists** or **Genres**, or switch **Albums** to the list view. Searching these views finds
  groups with matching songs. Opening a group shows all its songs. Albums are
  grouped by name and list their artists under the name. Tracks carrying
  different artist or album artist tags stay on one album. Expand a folder to browse its indexed subfolders; each selection includes descendants.
- Click an artist or album name in a song row to open its full library view
  without changing playback. Artist names also work in playlists, the queue
  and the player. Double-click the song title to play it.
- Search by title, artist, album, album artist, genre or custom tag. Words can match
  different fields, including parts of words. Use **••• → Song details** for
  tags, file paths, dates and metadata errors.
- Choose title, artist, album, genre, year, date added, date modified or tags and
  use the arrow to reverse the sort. Album order keeps discs and tracks in
  sequence. Missing track numbers sort last, with title and ID breaking ties.
  The WebView saves the last location and separate sort choices for All songs,
  Artists, Albums, Genres and Folders.
- Soulgem loads the saved library immediately, then scans your folders once at
  launch and again when songs, covers or folders in them change. Nothing is
  scanned on a schedule. It waits until changes have settled for two seconds,
  or half a minute if they go on, and ignores other files. Use **Rescan** for an
  immediate check, especially on network drives, which may not report changes.
  **Cancel scan** keeps committed batches.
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
- Covers load as songs scroll into view. Soulgem prefers embedded front art, then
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
- Click the large cover at the top of an album to fill the Soulgem window.
  Scroll to zoom around the pointer, drag with the left mouse button to pan,
  click **Fit** to recenter, or press **Esc** to return to the album.
  Full-resolution covers are cached on demand.

The library and playback settings live in
`%APPDATA%\com.cptcrabhands.tunebox\tunebox.sqlite3`. Migrations run
in order; existing databases are backed up alongside the original before upgrades.

## Right-click menus

Right-click a song, album, artist, genre, playlist or a row in the queue, or use
its **•••**. With several songs checked, the menu applies to all of them.

- **Play now** starts the song where you clicked it and goes on with the rest of
  that album, playlist or list.
- **Start mix** plays about 40 songs from your library that go with the song,
  album, artist, genre or playlist. See [Mixes](#mixes).
- **Add to playlist** lists your playlists and makes new ones. Playlists can be
  renamed, exported and deleted from their own menu.
- **Edit file tags…** changes the title, artist, album, album artist, genre, year,
  disc, track number and cover. These are written into the audio files, so other
  players see them too. The audio itself is not touched. Fields that differ
  between songs stay as they are unless you type something or choose **Clear**.
- **Find a cover…** searches online. A cover can also come from a file.
- **Auto tag…** looks up the album or song and shows what would change before
  anything is saved.
- **Custom tags…** are Soulgem’s own and never touch the files.

## Your profile

**Profile** at the bottom of the side panel shows what you listen to: plays, listening time,
streaks, top artists, songs and albums, a calendar of your year, the time of day,
weekdays, genres, decades and how much of your library you have heard. Choose
between 7 days, 30 days, 12 months and all time.

- Click your name to type a new one, and the line below it to change that. **Enter**
  keeps what you typed and **Esc** brings the earlier words back.
- Point at your picture, your name or the banner and click the pencil to change how
  it looks. Your changes are saved as you make them.
- **Your picture:** drag it into place and zoom, with a circle that shows exactly what
  will be seen. Photos of any shape stay undistorted. Below are the pictures you used
  before and 15 frames with colors of their own.
- **Your name:** choose from 12 fonts, 20 effects such as neon, toon, chrome or frost,
  and ready-made colors or three of your own. The preview shows it on dark and light
  themes.
- **The banner:** use a picture and drag it into place, go back to an earlier one, or
  pick a background, such as your album covers, records with your favorite albums, a
  night sky or a sunset. There are also 15 abstract ones, from silk and glass to city
  lights, that drift slowly. Below the preview you see whose picture each one follows,
  if the artist is known.
- **Arrange page**, next to the time buttons, lets you drag the cards, make them wider
  or narrower, hide the ones you don’t want and add them again later.
- Everything is counted on this computer from Soulgem’s own play history and stays
  in your library. A song counts once you have heard enough of it.
- Point at a column, an hour or a day to see its numbers, or use the arrow keys.

### Badges

Badges are earned by listening, and most have several levels. Past plays count too.
Point at a badge to see what it is for, how and when you got it, and what the next
level takes. Click one to see them all with your progress, and pin up to six of those
you have earned beside your name. The others stay grey until then.

### Recaps

Every quarter and every year gets a recap, and so do October, the holidays, New Year
and Valentine’s. You unlock them one by one. They are on your profile, and on Home
when one is new.

- Each opens towards the end of its time, if you played enough: a quarter in its last
  week with 25 plays, the year on December 1 with 50, and with 10 plays Valentine’s on
  February 14, October on the 25th, the holidays on December 24 and New Year on
  December 31. Until its time is over, a recap keeps counting and says **So far**.
- The list beside the poster holds the recaps of one year. Old ones stay: pick
  another year above it.

- Watch it as **Stories**, a **Countdown** or a **Journey**. Click or use the arrow
  keys to move on, and hold or press Space to pause.
- Each of the four holiday recaps comes in three looks. One is picked at random every
  time, and never the same one twice in a row.
- The last page plays your top songs or saves them as a playlist.

## Artist pages

**Go to artist**, or a click on an artist anywhere, opens their page: top songs,
the ones you play most, albums, records they appear on and similar artists in your
library. The card shows your history with them and leans under the pointer; click
it to see the photo on its back.

Pictures, the order of the top songs and similar artists come from Deezer. Without
them, the page uses your covers and your own plays. **••• → Choose a picture…** sets
one yourself. The back arrow, or the back button of a mouse, returns to where you
were.

## Mixes

Soulgem listens to a part of every song once, quietly in the background, and notes
how it sounds: tempo, loudness, brightness, harmony and rhythm. A mix weighs this
together with genre, year, artist, similar artists and the playlists that already
hold the song. Songs it hasn’t heard yet are chosen by the rest. Each mix is a
little different; **Save as playlist** keeps one. The notes stay on this computer.

## Search

**Search** in the side panel searches Soulseek and YouTube and downloads from
them. Downloads go on while you do something else; the number in the side panel shows
how many are left. Songs go to `Music\Soulgem`, videos to `Videos\Soulgem`, and the
music folder joins your library with the first song. The settings button on each page
changes the folders. Only download what you’re allowed to.

**Soulseek.** Sign in with the name and password you use in SoulseekQt; a name nobody
has becomes a new account. Results come in albums: first what you can have right
away, then the best quality. Open one to see its files, or get the whole folder. If
somebody goes offline, the download waits for them, also after a restart. An empty search in your library offers
**Look on Soulseek**. The same account can only be signed in at one place, so Soulgem
and SoulseekQt sign each other out.

You share nothing unless you add a folder under **Soulseek settings → Share with
others**. Some people only send songs to those who share. Soulgem listens on port 2234,
so Windows may ask once whether it may use the network.

**YouTube.** Search, or paste the link of a video, playlist, album or channel, and
download the sound (M4A or MP3), the video, or both. Songs get their title, artist and
cover. Soulgem uses [yt-dlp](https://github.com/yt-dlp/yt-dlp), FFmpeg and Deno or
Node.js for this. If something is missing, it offers to download it (276 MB for all
three) from the projects’ own GitHub pages, checks it against the published checksums
and keeps it in its own folder. **YouTube settings** gets a newer yt-dlp, which helps
when YouTube has changed something.

## Lyrics

**L** or the speech bubble in the player opens the lyrics of the current song.
Soulgem uses lyrics you chose, then an `.lrc` file next to the song, then those
inside the song file, and only then looks online. Lyrics with times follow the
song; click a line to jump there.

**Find lyrics…** searches by title, artist, album or any words you remember, and
can be limited to lyrics that follow the song or have the same length. You can
also write or paste them, or open a web search in your browser. **Also save in the
song file** makes them visible to other players.

## What goes online

Only these actions use the internet, and each sends just the words needed for
the search:

| Action | Sent | To |
| --- | --- | --- |
| Lyrics panel open, song without lyrics | Title, artist, album, length | LRCLIB |
| **Find lyrics…** | What is in the search fields | LRCLIB |
| **Find a cover…**, **Auto tag…** | Album, artist, title | MusicBrainz, Cover Art Archive, iTunes, Deezer |
| Opening an artist, starting a mix | Artist’s name | Deezer; MusicBrainz for names Deezer doesn’t know |
| **Search the web** | Title and artist | Google, in your browser |
| Being signed in to Soulseek | Name and password, your searches, the files you ask for, the names of files you share | Soulseek’s server and the people on it |
| Searching, opening a link or downloading from YouTube | Your words or the link, as from a visitor who isn’t signed in | YouTube |
| **Download and install** and **Update yt-dlp** on the YouTube page | Nothing but the request for the files | GitHub |
| Looking for a new version, at launch and once a day | Nothing but the request | GitHub |

**Settings → Library** turns off the first one under **Lyrics** and the look at Deezer
under **Artists**. **Settings → General → Updates → Off** turns off the look for new
versions. Other than your Soulseek name, requests carry a generic program name and
nothing about you or your library. Soulseek itself isn’t encrypted, so give it a password of its own.
Windows keeps that password if you tick **Stay signed in**.

## Updates

Soulgem looks for a new version when it starts and once a day. **Settings → General →
Updates** decides what happens then:

- **Ask me first** shows a card with what’s new. **Update** downloads it while you go on
  listening, then Soulgem asks whether to restart now.
- **Automatic** does the first part quietly and only asks about the restart.
- **Off** looks only when you press **Look now**.

After **Later**, the update is installed when you close Soulgem. Before it starts
anything, Soulgem compares the download with the checksum GitHub has for it. Versions up
to 1.1.2 can’t do this yet, so get the next one from the
[releases page](https://github.com/Dioinecail/tunebox/releases/latest).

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
  choose **Add to playlist**. The **•••** menu adds a single song. The side
  panel lists your playlists; hover over one for its play button. Checked
  songs are added in display order, including selections across pages.
- Drag a row by its grip or use the arrows. Each occurrence has its own ID,
  so moving or removing one copy leaves the others in place. Check several
  rows to remove them together or copy them to another playlist.
- **Play playlist** sends the saved order to the queue. Clicking a song
  starts at that occurrence. Queue edits and playlist edits are independent.
- After moving files, add the new root if needed and **Rescan**. Soulgem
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

- **Settings → Library → Import from MusicBee…** finds MusicBee’s playlist
  folder, or lets you choose one, and brings in the playlists you tick. Nothing in
  MusicBee changes. Automatic playlists are rules, not lists, and can’t be imported.

## Playback

The record in the header carries the current cover. It winds up when the music
starts and coasts to a stop when it pauses. Click it, or the wave button, for the
full-window visualizer. It follows the sound before the volume control, so it also
moves while muted. **Settings → Appearance → Player Display** turns the record
into a **Square cover** that stays still.

- Choose between **Ink**, **Bokeh**, **Frost**, **Riff**, **Orbit**, **Spiral**, **Bars**,
  **Scope**, **Starfield**, **Tunnel** and **Plasma** in **Settings → Appearance**
  or at the top of the full window, or press **V**.
- Fifteen more are drawn after the visualizations of Windows Media Player:
  Alchemy, Battery, Ambience, Particle, Plenoptic, Spikes, Thanks, Blazing Colors,
  Eclectic Colors, Musical Colors, G-Force, Celestial, Winter Wave, PixelTrip and
  Animator. They are new drawings and contain no code or images of the originals.
- **Bokeh** blurs the album cover into soft lights and shadows that drift past at
  different depths, follow the pointer and swell with the music.
- **Frost** is a cold, fogged window. The sound glows behind it, kicks knock drops
  loose that run down the glass, and ice grows in from the edges when it gets loud.
- **Riff** is a bundle of glowing strands that scrolls down the window and sways from
  side to side. Every hit of the guitar enters at the top, runs down through them and
  throws them into wide, jagged loops on its way. One swings out further than the rest.
- **Orbit** draws trails of small lights around an empty middle: the bass throws a
  ribbon across, the melody widens the rings. **Spiral** throws comets out of a
  turning flower, each colored by the part of the sound that sent it.
- **C** switches where the colors come from: the theme, the **Original** colors,
  the cover of the current song, or **Random**, which draws three new ones with
  every song.
- Each one has a preview in your current colors that moves while you point at it.
- **D** switches between the record and the square cover, for the full window only.
  **L** opens the lyrics beside it and **T** the tracklist: the songs of the playlist
  you are listening to, or of the album, or what comes next.
- Right-click the record to go to the album or artist, start a mix and more.
- **F** or **Visualizer only** hides everything else until you move the mouse.
- Turn off the header’s version in **Settings → Appearance** to save power. Soulgem also
  respects the Windows setting for reduced animation.

The button at the right end of the player opens two small players. **M** switches
between them and **Esc** brings the library back, just as you left it.

- **Compact player**: the cover, the controls and the tracklist in a narrow window.
- **Miniplayer**: only the cover and the controls. Drag it anywhere. It stays in
  front of other windows until you click its pin. Both players remember that choice.

Double-click a song to start there in the current list. **Play all**, **Play folder**
and **Play results** capture the entire selection, including songs beyond the
visible page. Changing the filter afterwards does not change the queue.

- Right-click a song or use **•••** for **Play now**, **Play album**, **Start mix**,
  **Play next** or **Add to queue**. Albums are grouped by name and played in
  disc and track order.
- Open **Queue** at the top right of the player to jump to a song, move an
  entry up or down, or remove it. Click the position counter to find the
  current entry. Each occurrence of a song is independent.
- **Previous** restarts the current song after three seconds. **Shuffle**
  keeps the current song and randomizes the rest. Turning shuffle off restores
  the original order. Reordering while shuffled edits only the shuffled order.
- **Repeat** cycles through Off, All and One. Automatic advance respects
  repeat-one; manual Next skips to the following song. Missing files are skipped.
- The session saves on changes, every five seconds during playback and on
  normal window close. Soulgem reopens paused with the same queue, position,
  shuffle order, repeat mode and volume. Saving a startup volume in **Settings → Sound**
  overrides the restored volume on the next launch.

The player thread decodes with Symphonia, converts to stereo and resamples
to the selected device rate with Rubato. A lock-free ring holds up to 500 ms
of audio to cover short decoder stalls. Seeks invalidate old frames and reset
the converter. Soulgem requests a 60 ms WASAPI buffer and registers the output
thread with Windows Multimedia Class Scheduler Service (MMCSS) when available.
Keep the process at Normal priority. Volume changes take effect at the output
callback; live EQ edits can take up to about half a second to reach the device.
Playback continues across WebView reloads. If Windows ends the WebView, which
happens when the computer runs out of memory, Soulgem opens its window again
while the music goes on.

The player thread never waits for the database: a thread of its own writes the
session, the EQ and the play history. When playback still runs dry, the log says
so along with the slowest step (`Playback ran dry`). Damaged spots in a file are
skipped.

A separate worker prepares the next queue occurrence, including shuffle and
repeat, decoding about 500 ms ahead. The player joins the audio in the same
ring and changes the displayed song when the callback crosses the boundary.
Changing the next entry cancels its preparation. Encoder padding, slow storage
or an unreadable next file can still cause an audible break.

## Windows controls

- **Ctrl+,** or the gear next to **Profile** opens Settings, on the tab you used last:
  **General**, **Appearance**, **Sound**, **Library** or **Shortcuts**, which lists
  the keys. **Appearance → Player position** moves the player to the bottom of the
  window. **Space** toggles playback, **Ctrl+Left/Right** navigates the queue, **V**
  and **C** change the visualizer and its colors, **F** hides everything but the
  visualizer, **L** opens the lyrics and **M** the small players. In the visualizer,
  **T** opens the tracklist. Shortcuts leave text fields and dialogs alone. Windows
  media controls show the title and artist and accept transport commands.
- Hover over Soulgem on the Windows taskbar to use **Previous**, **Play/Pause**,
  **Next** and **Stop** in the thumbnail preview, even while minimized. The
  controls are disabled when the queue is empty; **Stop** is disabled while
  playback is already stopped. The taskbar button is gone while Soulgem is
  hidden in the tray.
- **Settings → Sound → Audio output** follows the Windows default or remembers a
  device by name. If unavailable, Soulgem tries the default. Check the active
  output shown under the menu. **Refresh** updates the list after plugging in
  hardware. Identically named endpoints share one choice.
- **Settings → Appearance → Theme** has sixteen presets, dark and light, some modeled on other
  players. **Make your own** starts from the current colors; pick a background,
  primary, secondary and accent color and Soulgem works out the rest, shifting
  shades that would be hard to read. Themes are saved on this device.
- **Settings → General → Export log…** saves the diagnostic log. It can contain file
  paths and panic details.
- **Settings → General → When you close Soulgem** is set to **Quit** at first. With **Hide
  in the tray**, closing hides the window and the music plays on. Click the Soulgem icon next
  to the clock to bring it back, or right-click it → **Quit**. Windows may keep the icon
  behind the small arrow there. Nothing is drawn while the window is hidden.
- **Open with → Soulgem** replaces the queue with the supplied audio files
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
exclude preamp. The solid line still shows the combined response. Soulgem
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

Run the resulting `src-tauri\target\debug\soulgem.exe` without a dev server.
Windows CI checks the generated bindings, tests, formatting, Clippy, Svelte types
and a release build. Keep both lockfiles and the generated bindings in Git.

The website is in `site/`. It draws with the app’s own visualizers, themes and name
effects, so changes to those show up there as well. `npm run site` opens it on
port 4173 and `npm run site:build` writes it to `site/dist`. A push to `main` publishes it
once **Settings → Pages → Source** is set to **GitHub Actions**.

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

## Fonts

Soulgem uses Archivo. Names can also be written in Fredoka, Cherry Bomb One, Bangers,
MuseoModerno, Pixelify Sans, Playfair Display, Grenze Gotisch and Orbitron. All of
these are under the [SIL Open Font License 1.1](https://openfontlicense.org).
Permanent Marker is under the
[Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0). Each font’s own
notice comes with its package in `node_modules/@fontsource` and
`node_modules/@fontsource-variable`.

## Artwork

Soulgem draws its 15 abstract banners with its own code, but each one closely follows
a wallpaper made by someone else. These are the artists we found:

| Banner | Based on |
|---|---|
| Copper | [Dark swirling shapes with bronze accents](https://unsplash.com/photos/gftMuFt8vNk) by [Philip Oroni](https://unsplash.com/@philipsfuture) |
| Dunes | [Abstract dark grey curves with light](https://unsplash.com/photos/xA4v5VqLATs) by [Martin Martz](https://unsplash.com/@martz90) |
| Facets | [Abstract Triangles In Harmony](https://hdqwalls.com/abstract-triangles-in-harmony-wallpaper) by [Hk3ToN](https://twitter.com/hk3ton), as credited there |
| Glass | [Black and white pattern of cubes](https://unsplash.com/photos/kH056F-BaVk) by [Thorium](https://unsplash.com/@232_038t) |
| Prisms | [Black and blue squares and rectangles](https://unsplash.com/photos/O_lLr6e8NtQ) by [Pawel Czerwinski](https://unsplash.com/@pawel_czerwinski) |
| Ribbons | [Smooth dark teal abstract waves](https://unsplash.com/photos/qqyUN78RmgI) by [Martin Martz](https://unsplash.com/@martz90) |
| Silk | [Abstract Enigma](https://hdqwalls.com/abstract-enigma-wallpaper) by [xebelion](https://www.artstation.com/xebelion), as credited there |

We couldn’t find who made the others. This is where the wallpapers were shared:

| Banner | Based on |
|---|---|
| Afterglow | [Soft Fusion Blur Abstract](https://hdqwalls.com/soft-fusion-blur-abstract-5k-wallpaper) |
| City lights | [Apophysis Red](https://hdqwalls.com/apophysis-red-5k-wallpaper) |
| Fold | [Dark abstract](https://4kwallpapers.com/black-dark/dark-abstract-18134.html) |
| Nebula | [Shadows Of Colorful Abstract](https://hdqwalls.com/shadows-of-colorful-abstract-5k-wallpaper) |
| Onyx | [Dark Abstract](https://hdqwalls.com/dark-abstract-5k-wallpaper) |
| Shards | [Nvidia RTX Dark Abstract](https://hdqwalls.com/nvidia-rtx-dark-abstract-4k-wallpaper) |
| Spectrum | [Colorful Wrinkles](https://hdqwalls.com/colorful-wrinkles-wallpaper) |
| Steps | [Graphite Abstract](https://hdqwalls.com/graphite-abstract-5k-wallpaper) |

Did you make one of these, or do you know who did? Please
[open an issue](https://github.com/Dioinecail/tunebox/issues) so it can be credited
or removed.

See the [implementation roadmap](implementation-roadmap.md) and
[architecture plan](music-player-plan.md).
