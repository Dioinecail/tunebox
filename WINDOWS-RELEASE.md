# Soulgem 1.2.0 — Windows release notes

Run `src-tauri\target\release\bundle\nsis\Soulgem_1.2.0_x64-setup.exe`
as the current user. The installer downloads the WebView2 bootstrapper if
the runtime is missing. Allow network access for that step. The local build
is unsigned and Windows may display a warning. The installer registers
Open With choices for MP3, FLAC, WAV, M4A, AAC, ALAC, OGG and OGA.

To update, run the newer installer under the same Windows account. It finds the
installed Soulgem, shows both versions and replaces the program where it is after
one click on **Update**. It closes Soulgem if it is running and keeps the library,
playlists, settings and shortcuts. If the same version is installed, the button
says **Reinstall**. An installer older than the installed version warns and asks
what to do.

Later versions than 1.1.2 [update themselves](README.md#updates) this way, with the
installer or, for the portable copy, with the ZIP. They read the newest release on
GitHub that isn't a draft or prerelease. It needs a tag like `v1.2.0` and the files
`Soulgem_1.2.0_x64-setup.exe` and `Soulgem_1.2.0_x64-portable.zip`, named by the build.
What's under **What's new**, **New**, **Fixed**, **Changed** or **Improved** in the
release text shows up in the app.

Every release needs a higher `version` in `src-tauri/tauri.conf.json`, or the
installer calls it a reinstallation. `src-tauri/installer.nsh` holds these additions
to Tauri's installer. For scripts, `/S` updates silently and `/P` shows only the
progress. Both also remove an installed Tunebox.

To uninstall, use Windows Settings → Apps. Keep app data if you want to reinstall
with the same library.

## Moving from Tunebox

Soulgem is the same app under a new name. It uses the same data folder, so the
library, playlists and settings carry over. The database is upgraded on first
launch and backed up first; older Tunebox builds cannot open it afterwards.

- **Installed:** run the Soulgem installer. It finds Tunebox, installs Soulgem next
  to where it was and removes Tunebox with its own uninstaller, which keeps the
  application data. A desktop shortcut carries over. Windows forgets Tunebox as the
  default program for audio files, so choose Soulgem there if you had set it. The
  first Soulgem 0.1.0 installer couldn't do this yet: uninstall Tunebox by hand for
  that one and leave the option to delete application data unticked.
- **Portable:** put `soulgem.exe` beside the existing `Data` folder and delete
  `tunebox.exe`.

## Back up and restore

1. Quit Soulgem, including **Quit** from the tray if enabled. In Task Manager
   check that `soulgem.exe` has exited.
2. Copy `%APPDATA%\com.cptcrabhands.tunebox` to a dated backup folder.
   Keep `tunebox.sqlite3` and any matching `-wal` and `-shm` sidecars together.
   Back up the music files separately. The database stores custom tags,
   playlists, queue state, folder paths, device settings and EQ profiles.
3. To restore, quit again. Move the current database and both sidecars to a
   separate safety folder. Copy the backed-up database and its own sidecars
   into the original directory. For a migration backup, copy a single
   `before-vN.sqlite3` as `tunebox.sqlite3`, with no sidecars. This snapshot
   contains the state immediately **before** schema version N.
4. Reopen Soulgem with the same or a newer compatible build. Verify playlist
   order, custom tags, the paused queue and music drive paths before rescanning.
   An older backup omits changes since it was taken.

## Verification

Windows 10 Pro 19045, x64, isolated application ID and installer product name:

- Installed a build of `880f45e` packaged as 0.0.9 and upgraded it to 0.1.0
  with a populated database. Verified duplicate playlist entries, song and
  playlist tags, queue cursor and a paused 500 ms position. Restored a SQLite
  backup and verified the same data on launch. Uninstall removed the test
  executable and Open With registration and retained the database.
- Launched a FLAC via the registered open command and forwarded two files
  through a second launch. Windows reported the expected SMTC title and
  successfully paused playback. Checked Settings, tray toggling and shortcuts.
- Tested paused switching across 17 output names. Fifteen opened directly;
  two and a deliberately missing name used the default. The paused position
  was preserved. Tested corrupt audio, an empty library and an inaccessible root.
- Split a generated continuous PCM waveform into two WAVs. Compared the
  callback output across the join against the original samples and checked
  cancellation after the next song had entered the ring.

### Performance

On Windows 10, the debug Rust test reopened 100,000 synthetic tracks, played
a muted WAV on repeat and scanned 1,500 new MP3 files. Database, library and
player startup took 7.97 ms. Across 308 first-page reads of 175 songs, median
latency was 2.01 ms and p95 was 4.38 ms. Peak test-process working set was
46.0 MiB. The output callback counted zero underruns. These measurements
exclude WebView2 and window creation. Reproduce from the project root:

```powershell
.\scripts\audio-fixtures.ps1
cargo test --locked --manifest-path src-tauri/Cargo.toml --lib profile_100k -- --ignored --nocapture
```

### Remaining release checks

Repeat clean install, populated upgrade, Open With and uninstall on Windows 11
and a standard-user account. Check the bootstrapper on a machine without
WebView2. Verify physical unplug/replug, hardware media keys and sustained
listening. Sign and verify the executable and installer when a signing
identity is available.
