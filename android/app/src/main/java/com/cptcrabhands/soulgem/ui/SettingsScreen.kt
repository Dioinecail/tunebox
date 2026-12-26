package com.cptcrabhands.soulgem.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Checkbox
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.cptcrabhands.soulgem.BuildConfig
import com.cptcrabhands.soulgem.data.Library
import com.cptcrabhands.soulgem.data.ScanState
import com.cptcrabhands.soulgem.data.Setting
import com.cptcrabhands.soulgem.data.Settings
import com.cptcrabhands.soulgem.data.songs

@Composable
fun SettingsScreen() {
    val skin = LocalSkin.current
    val scan by Library.scan.collectAsStateWithLifecycle()
    val catalog by Library.catalog.collectAsStateWithLifecycle()
    val least by Settings.leastSeconds.flow.collectAsStateWithLifecycle()
    val ignored by Settings.ignored.flow.collectAsStateWithLifecycle()
    val visual by Settings.visual.flow.collectAsStateWithLifecycle()
    val inks by Settings.inks.flow.collectAsStateWithLifecycle()
    val disc by Settings.disc.flow.collectAsStateWithLifecycle()
    var folders by remember { mutableStateOf(false) }
    var forgetting by remember { mutableStateOf(false) }
    if (folders) Folders(ignored) { folders = false }
    if (forgetting) ConfirmDialog("Forget your listening history?", "Plays, streaks and suggestions start again from nothing. Playlists and favorites stay. This can’t be undone.", "Forget", { forgetting = false }) { Library.forgetPlays() }
    Column(Modifier.fillMaxSize()) {
        TopBar("Settings")
        Column(Modifier.verticalScroll(rememberScrollState()).padding(bottom = 30.dp)) {
            Title("Theme")
            for (row in skins.chunked(4)) Row(Modifier.padding(horizontal = GUTTER - 4.dp)) { for (option in row) ThemeCard(option, option.id == skin.id, Modifier.weight(1f)) }

            Title("Play header")
            Choices(listOf(true to "Big disc", false to "Square cover"), disc) { Settings.disc.set(it) }

            Title("Music")
            val state = when (val s = scan) {
                is ScanState.Running -> if (s.found > 0) "Scanning… ${songs(s.found)}" else "Scanning…"
                is ScanState.Failed -> "The last scan didn’t finish"
                is ScanState.Done -> songs(catalog.tracks.size) + if (s.short > 0) ", ${s.short} short ${if (s.short == 1) "clip" else "clips"} left out" else ""
                else -> songs(catalog.tracks.size)
            }
            Entry("Scan again", state, Glyph.Refresh) { Library.rescan(thorough = true) }
            Entry("Folders", if (ignored.isEmpty()) "Every folder on this phone" else "${ignored.size} left out", Glyph.Folder) { folders = true }
            Text("Leave out clips shorter than", Modifier.padding(GUTTER, 10.dp, GUTTER, 8.dp), skin.text, style = Type.name)
            Choices(listOf(0 to "Keep all", 10 to "10 s", 30 to "30 s", 60 to "1 min"), least) { Settings.leastSeconds.set(it); Library.rescan() }

            Title("Sound")
            Entry("Equalizer", "Ten bands, preamp and cutoffs", Glyph.Eq) { Nav.open(Page.Equalizer) }

            Title("Visualizer")
            Choices(visuals.map { it.id to it.name }, visual) { Settings.visual.set(it) }
            Spacer(Modifier.height(10.dp))
            Choices(inkSources, inks) { Settings.inks.set(it) }
            Toggle("Keep the screen on", "While lyrics or the visualizer are showing", Settings.awake)

            Title("Lyrics")
            Toggle("Look online", "Opening the lyrics of a song that has none sends its title and artist to LRCLIB. Nothing else goes online.", Settings.lyricsOnline)

            Title("History")
            Entry("Forget listening history", "Counted and kept only on this phone", Glyph.Trash) { forgetting = true }
            Text("Soulgem ${BuildConfig.VERSION_NAME}", Modifier.padding(GUTTER, 26.dp), skin.muted, style = Type.small)
        }
    }
}

@Composable
private fun Title(text: String) = Text(text, Modifier.padding(start = GUTTER, end = GUTTER, top = 24.dp, bottom = 10.dp), LocalSkin.current.text, style = Type.head)

@Composable
private fun Entry(name: String, detail: String, glyph: Glyph, run: () -> Unit) {
    val skin = LocalSkin.current
    Row(Modifier.fillMaxWidth().press(onClick = run).heightIn(min = 60.dp).padding(horizontal = GUTTER), Arrangement.spacedBy(16.dp), Alignment.CenterVertically) {
        Icon(glyph, skin.muted)
        Column(Modifier.weight(1f)) { Line(name, Type.name); Line(detail, Type.small, skin.muted) }
    }
}

@Composable
private fun Toggle(name: String, detail: String, setting: Setting<Boolean>) {
    val skin = LocalSkin.current
    val on by setting.flow.collectAsStateWithLifecycle()
    Row(Modifier.fillMaxWidth().toggleable(on, role = Role.Switch, onValueChange = setting::set).padding(GUTTER, 12.dp), Arrangement.spacedBy(16.dp), Alignment.CenterVertically) {
        Column(Modifier.weight(1f)) { Text(name, color = skin.text, style = Type.name); Text(detail, color = skin.muted, style = Type.small) }
        Switch(on, null)
    }
}

@Composable
private fun ThemeCard(option: Skin, on: Boolean, modifier: Modifier) {
    val skin = LocalSkin.current
    Column(modifier.press { Settings.theme.set(option.id) }.padding(4.dp).semantics(true) { selected = on }, Arrangement.spacedBy(5.dp), Alignment.CenterHorizontally) {
        Column(Modifier.fillMaxWidth().height(58.dp).clip(RoundedCornerShape(14.dp)).background(option.bg).border(if (on) 2.5.dp else 1.dp, if (on) skin.accent else skin.line, RoundedCornerShape(14.dp)).padding(10.dp), Arrangement.SpaceBetween) {
            Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) { for (color in listOf(option.primary, option.secondary, option.accent)) Box(Modifier.size(13.dp).clip(CircleShape).background(color)) }
            Box(Modifier.fillMaxWidth().height(5.dp).clip(CircleShape).background(option.sweep))
        }
        Line(option.name, Type.small, if (on) skin.text else skin.muted)
    }
}

/** Chooses which folders belong to the library. */
@Composable
private fun Folders(ignored: Set<String>, close: () -> Unit) {
    val skin = LocalSkin.current
    val catalog by Library.catalog.collectAsStateWithLifecycle()
    var out by remember { mutableStateOf(ignored) }
    // Folders that are left out have no songs in the catalog, but have to stay in the list.
    val all = remember { (catalog.folders.map { it.name } + ignored).distinct().sortedBy { it.lowercase() } }
    AlertDialog(close, title = { Text("Folders with music") }, containerColor = skin.surface,
        text = {
            Column(Modifier.verticalScroll(rememberScrollState())) {
                for (folder in all) {
                    val parent = out.any { folder.startsWith("$it/") }
                    val used = folder !in out && !parent
                    Row(Modifier.fillMaxWidth().toggleable(used, !parent, Role.Checkbox) { out = if (it) out - folder else out + folder }.heightIn(min = 48.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
                        Checkbox(used, null, enabled = !parent)
                        Text(shortPath(folder), color = if (parent) skin.faint else skin.text, style = Type.text)
                    }
                }
            }
        },
        confirmButton = { TextButton({ if (out != ignored) { Settings.ignored.set(out); Library.rescan() }; close() }) { Text("Done") } }, dismissButton = { TextButton(close) { Text("Cancel") } })
}
