# Tunebox

Windows 10/11 desktop music player built with Tauri 2, Rust and Svelte 5.
Phase 2 adds single-song playback from the local library using Rust and WASAPI.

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

## Using the library

- **Add folder** indexes audio files in the selected folder and its subfolders.
  Overlapping folders share entries. Songs appear in batches before background
  hashing finishes. Hashing reads the full files once to support future relinking.
- Filter by title, artist or album. Use the **ⓘ** button to inspect a song's tags,
  path, duration, dates and metadata errors. Select a folder to narrow the list.
- **Rescan** updates changed files. An unchanged library loads from SQLite on
  startup. **Cancel scan** keeps committed batches; rescan to finish later.
  Offline folders retain their cached tracks. Missing files are marked after
  a successful scan, and files with unreadable tags fall back to their names.
- Select a folder and choose **Remove folder** to hide its tracks without
  touching files. Tracks covered by another selected folder stay visible.

The library and preferences live in
`%APPDATA%\com.cptcrabhands.tunebox\tunebox.sqlite3`. Migrations run
in order; existing databases are backed up alongside the original before upgrades.

## Playback

Double-click a song or use its play button. Use the bottom bar to pause,
resume, stop, seek, mute or change playback volume. **Settings** sets the
volume for the next launch. Playback stops at the end of the song. Press
play again to restart it. Queue and automatic advance are planned for Phase 3.

The player thread decodes with Symphonia, converts to stereo and resamples
to the default device rate with Rubato. A lock-free ring holds up to 200 ms
of audio. Seeks invalidate old frames and reset the converter. The WASAPI
callback applies the current gain as frames leave the ring so volume changes
do not wait behind buffered audio. Playback continues across WebView reloads.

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
```

Run the resulting `src-tauri\target\debug\tunebox.exe` without a dev server.
Windows CI checks the generated bindings, tests, formatting, Clippy, Svelte types
and a release build. Keep both lockfiles and the generated bindings in Git.

## Audio checks

Generate short two-tone fixtures with FFmpeg. The first test checks repeated
seeks offline. The second uses the default audio device at low volume to test
the actual player, including error recovery, pause, resume, seeking and stop.

```powershell
.\scripts\audio-fixtures.ps1
cargo test --manifest-path src-tauri/Cargo.toml --locked --lib seek_fixtures -- --ignored --nocapture
cargo test --manifest-path src-tauri/Cargo.toml --locked --lib windows_playback -- --ignored --nocapture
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
