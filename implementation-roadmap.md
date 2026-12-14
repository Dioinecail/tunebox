# Music player implementation roadmap

Companion to [music-player-plan.md](music-player-plan.md). Build in the current repository root. Each phase ends with a runnable Windows app. Estimates are focused working days for one developer familiar with Rust, including the checks listed below.

| Phase | Deliverable | Days | Cumulative |
|---|---|---:|---:|
| 0 | Desktop shell and audio proof | 3–5 | 3–5 |
| 1 | Persistent local library | 5–8 | 8–13 |
| 2 | Reliable single-track playback | 5–8 | 13–21 |
| 3 | Queue and playback contexts — **daily-use MVP** | 4–6 | 17–27 |
| 3A | Equalizer and saved profiles | 4–6 | 21–33 |
| 4 | Browsing, sorting and search | 4–6 | 25–39 |
| 5 | Playlists and relinking | 4–6 | 29–45 |
| 6 | Custom tags — **local features complete** | 4–6 | 33–51 |
| 7 | Artwork and live updates | 4–6 | 37–57 |
| 8 | Windows integration and release — **v1** | 7–11 | 44–68 |
| 9 | Optional streaming | Separate estimate | |

The extra time over the architecture plan’s 40–58 days covers early audio validation, recovery from missing files and devices, and installer testing. Re-estimate after Phase 2 using actual format and device results. Move artwork behind playlists and tags so the core workflows get daily use sooner.

## 0. Prove the desktop and audio stack

1. Verify MSVC, Windows SDK, Rust, Node and WebView2. Scaffold Tauri 2, Svelte 5, Vite and TypeScript. Commit lockfiles. Set up `src-tauri/src/{commands,services,db}` and `src/lib/{components,stores}`.
2. Build one vertical slice: save a setting in the UI, invoke a typed Rust command, write to SQLite in app data, then read it back on startup. Add structured errors, tracing, WAL, foreign keys, versioned migrations and SQLite-aware backups before upgrades.
3. Generate and commit `src/lib/bindings.ts`. On Windows CI, regenerate and check for drift, type-check Svelte, run Rust formatting, Clippy and tests, and build the desktop app.
4. Build a small Rust playback probe using the intended decoder and WASAPI output. Try 44.1 kHz input on a 48 kHz device, seek, and reopen the device. Record codec/container support and required crate features for MP3, FLAC, AAC/M4A, Ogg Vorbis, WAV and ALAC.

**Pass when:** the setting survives restart, CI passes, and a real Windows 10 device plays the probe. Resolve unsupported required codecs or output conversions before committing to the production player.

## 1. Build a library that preserves identity

1. Add folders and tracks, stable track IDs, a display path and a Windows comparison key. Keep release year, date added and modified time separate. Define how overlapping roots are deduplicated.
2. Connect the native picker to a bounded scan pipeline: recursive walk, parallel `lofty` reads, batched writer transactions, progress and per-file errors. Skip unchanged size/mtime pairs. Keep reads available during scans.
3. Reconcile missing paths only after a successful scan of the relevant directory. An offline drive or cancelled scan must not erase entries. Store missing status rather than deleting referenced rows. Compute content hashes in the background while originals are accessible; prioritize tracks added to playlists or tagged.
4. Expose paged `get_tracks`, `count_tracks` and detail queries. Use a shared filter and deterministic order with ID as the last tie-breaker. Build a virtualized list with loading, empty, progress and retry states.

**Pass when:** importing 10k tracks leaves the UI responsive, restart shows cached rows without a rescan, and an unchanged rescan reads no tags. Test corrupt metadata, Unicode, long paths, overlapping roots, cancellation and a disconnected drive.

## 2. Turn the audio probe into a player

1. Introduce `TrackRef::Local(id)` and a local resolver. The player thread owns playback state and accepts commands over a channel. Keep device and file handles out of Tauri commands.
2. Implement decode, channel conversion, resampling, gain and a bounded ring buffer. The output callback drains samples or emits silence without locking, allocating or doing I/O. On seek or track change, discard stale audio and reset the position clock. Report position from consumed frames, not decoded frames.
3. Add play, pause, resume, stop, seek and volume. Standardize on `player://state`, `player://track_changed`, `player://position` and `player://error`. Provide a snapshot command for startup and UI reload; subscribe first and ignore older revisions.
4. Add double-click playback and the now-playing bar. Test decoder and seek logic with fixtures and a fake output; use real devices for listening tests.

**Pass when:** each target format plays on Windows 10 and 11, repeated seeks do not replay stale audio, reloading the UI preserves playback, and an unreadable track leaves the player usable. Start daily use here.

## 3. Deliver the daily-use MVP

1. Implement a pure Rust queue with unique entry IDs so duplicate tracks work. Keep canonical order separate from shuffle order. Test repeat off/one/all, manual versus automatic next, previous after three seconds, removing the current item and an entirely missing queue.
2. Resolve single-track, folder, album and filtered contexts in Rust using the same ordering as the list. Snapshot the full selection at play time, independent of loaded UI pages. Add play next, append, move and remove.
3. Connect end-of-track to the queue, add the queue panel and emit `queue://changed`. Persist order, shuffle permutation, cursor, repeat, volume and position on changes and periodic checkpoints. Restore paused on launch.

**Pass when:** an album plays for an hour with shuffle and repeat-all, disabling shuffle restores canonical order, and restarting restores the correct occurrence of a duplicated track and its position.

## 3A. Equalizer and saved profiles

1. In Phase 2, leave a bypassable processing stage after resampling and before master volume. In 3A, implement a global stereo graphic EQ in Rust with independent filter histories per channel. Start with ten peaking biquads at 31, 62, 125, 250, 500 Hz and 1, 2, 4, 8, 16 kHz, ±12 dB per band, and a preamp. Default to bypassed and Flat (all gains zero).
2. Validate finite gains and band count. Recompute filters for the output rate, skipping bands at or above Nyquist. Reset histories on seeks. Coalesce slider updates and briefly crossfade old and new processing paths for profile switches and bypass. Keep processing off the audio callback. Show a clipping indicator and let the user lower the preamp.
3. Add an EQ panel to the player with live sliders, bypass, reset, profile selection, Save, Save As, rename and delete. Loading replaces the live curve without changing master volume or bypass. Mark unsaved edits. Deleting the selected profile keeps the live curve as unsaved.
4. Add a migration for versioned `eq_profiles`. Persist live settings separately in `settings` with debounced writes and a flush on clean exit. Restore the curve and bypass state before playback. Use the typed EQ commands and events in the architecture plan.

**Pass when:** test tones at 44.1 and 48 kHz confirm the expected boost/cut and channel isolation. Settled bypass matches the input exactly. Switch profiles during playback without clicks, dropouts or position resets. Restart with an unsaved edit, verify it survives, then reload both saved profiles and confirm their original gains.

## 4. Browse and search

1. Add artist, album, genre and folder views. Use album artist plus album for grouping, disc and track numbers for playback, and a deterministic fallback for missing metadata.
2. Add ascending/descending sorts and per-view preferences. Maintain FTS5 in the same transactions as track updates. Debounce input, discard stale responses and reuse the query for counts and playback.
3. Benchmark indexed queries on 50k tracks. Record machine, dataset and timings; inspect query plans for slow sorts and deep pages.

**Pass when:** a filtered list plays in displayed order across page boundaries and warm search returns the first page in approximately 100 ms or less, excluding debounce.

## 5. Protect playlists and handle moved files

1. Add playlist CRUD, ordered entries with unique IDs, multi-select add/remove, drag reorder and playlist playback through the existing queue. Save reorders transactionally.
2. Reconcile moved files using size and duration to narrow candidates, then verify the stored content hash. Only auto-link an unambiguous missing-to-new match. Offer manual relinking for missing hashes or ambiguous copies. Preserve track IDs and show unavailable entries.
3. Add M3U/M3U8 import and export after native playlists pass restart and recovery checks. Resolve relative paths against the playlist directory.

**Pass when:** a 200-entry playlist with duplicates retains order after restart. Moving a hashed folder preserves references; ambiguous copies require confirmation. Import and export preserve playable order.

## 6. Add custom tags

1. Add tags and track/playlist joins. Implement transactional bulk edits, autocomplete, rename, merge and delete. Keep all edits in SQLite.
2. Add any/all filters and text search over tags. Define tag sorting as the alphabetically first tag, untagged last, then title and ID. Show all assigned tags in the editor.
3. Exercise backup and restore against a populated database before shipping schema changes.

**Pass when:** bulk-tagging 100 tracks, filtering by two tags, merging tags and moving a folder preserve expected membership and playlist order. Verify the audio file bytes are unchanged.

## 7. Add artwork and live updates

1. Extract embedded art first, then `cover.jpg` or `folder.jpg`. Use bounded workers, hash-deduplicated 64 px and 300 px thumbnails, cache cleanup and an asset scope limited to the cache directory.
2. Lazy-load covers with placeholders. Prioritize visible and playing tracks; keep art work off the scan and playback paths.
3. Debounce `notify` events and feed them into the existing scan reconciliation logic. Keep manual rescan for unreliable drives and recover from watcher overflow.

**Pass when:** scrolling remains smooth during extraction, repeated covers share cache entries, and a burst of renames produces the same library as a full rescan without interrupting playback.

## 8. Release on Windows

1. Add output selection and unplug recovery, gapless predecode with cancellation on queue edits, media keys and SMTC. Test gapless transitions with known continuous audio split into tracks.
2. Add keyboard shortcuts, settings, single-instance file opening, associations and log export. Make tray behavior optional. Test empty libraries, unavailable drives and corrupt files.
3. Profile a 100k-track library while scanning and playing. Record startup time, first-page latency, memory and audio underruns. Fix regressions before packaging.
4. Build per-user NSIS with the WebView2 bootstrapper. Test clean installation, upgrade from a populated prior build, launch via Open With, and uninstall on Windows 10 and 11. Sign the release when a signing identity is available.

**Pass when:** a standard Windows user can install, play, switch devices and upgrade without losing playlists, tags or queue state. Keep a tested backup restoration procedure with the release notes.

## 9. Optional streaming

After v1, introduce a `Source` trait around the local resolver when adding the second source. Start with one HTTP radio stream and explicitly model buffering, reconnects, cancellation and non-seekable playback. Add station discovery and open catalogs separately. Evaluate commercial services against their current terms and supported APIs before estimating them.

## Working agreements

- Keep Tauri types in the shell and commands. Rust owns durable and playback state; Svelte owns presentation, selections and temporary edits.
- Include service tests, UI wiring and an end-to-end check in each phase. Use small licensed or generated fixtures in CI and generated large libraries for local benchmarks.
- Keep a runnable build at each phase boundary. Record observed results and remaining blockers before moving to the next milestone.
