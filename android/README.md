# Soulgem for Android

A native Android music player, separate from the Windows app in this repository.
It shares no code with it: Kotlin, Jetpack Compose and Media3 (ExoPlayer).
Needs Android 7 or newer.

## Build and install

Open this `android` folder in Android Studio, or use PowerShell from it. The build
needs JDK 17; the one inside Android Studio works.

```powershell
$env:JAVA_HOME = "C:\Program Files\Android\Android Studio\jbr"
.\gradlew :app:installDebug
```

`installDebug` needs a phone with USB debugging on, or a running emulator. Without
Android Studio having made it, `local.properties` must name the SDK:
`sdk.dir=C\:\\Users\\you\\AppData\\Local\\Android\\Sdk`.

| Task | Result |
| --- | --- |
| `:app:assembleDebug` | `app/build/outputs/apk/debug/app-debug.apk`, installs beside a release |
| `:app:testDebugUnitTest` | Unit tests |
| `:app:assembleRelease` | Small, shrunk APK, signed once you have made a key |
| `:app:installRelease` | The same, installed on the phone |

Judge smoothness on a release build. Debug builds of Compose are much slower.

### Signing key

Make a key once. The script asks for a password and writes the key and its settings to
`.soulgem` in your user folder, outside the repository. Release builds find it there.

```powershell
powershell -ExecutionPolicy Bypass -File .\make-key.ps1
```

Back that folder up somewhere private: it holds the password in plain text, and a phone
only accepts updates signed with the same key. `-Psoulgem.signing=<path>` uses another
`signing.properties`. Without a key the APK is unsigned and cannot be installed.

## Finding music

There are no folders to pick. The first screen asks to scan, Android asks for access
to music and audio, and Soulgem then reads Android's own index of every folder on the
phone and memory card, Documents and Download included.

- The library updates by itself when files are added, moved or removed. A moved file
  keeps its plays and its places in playlists.
- Settings can leave out folders and short clips (under 30 seconds at first).
- "Scan again" first asks Android to index files it has not noticed yet.
- Folders holding a `.nomedia` file are not listed by Android, so they are not found.

## What goes online

Opening the lyrics of a song that has none sends its title and artist to
LRCLIB. Settings can turn this off. Nothing else goes online.

## Where things are

`app/src/main/java/com/cptcrabhands/soulgem/`

| Folder | Holds |
| --- | --- |
| `data` | Scan, library database, playlists, favorites, history, mixes, lyrics, settings |
| `play` | Player, background service, queue order, equalizer, spectrum |
| `ui` | Screens, themes, record, visualizers |

## In the Windows app but not here

Tag editing and custom tags, badges, recaps, profile decoration, artist pictures and
similar artists from the internet, sound analysis for mixes, custom themes, the other
visualizers (Ink, Bokeh, Frost and the Media Player set), choosing among online
lyrics, `.lrc` files beside songs, and MusicBee import. M3U playlists do import.
