@file:OptIn(ExperimentalMaterial3Api::class)

package com.cptcrabhands.soulgem.ui

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.cptcrabhands.soulgem.data.Kind
import com.cptcrabhands.soulgem.data.Library
import com.cptcrabhands.soulgem.data.Track
import com.cptcrabhands.soulgem.data.clock
import com.cptcrabhands.soulgem.data.songs
import com.cptcrabhands.soulgem.play.Playback
import java.text.DateFormat
import java.util.Date
import kotlinx.coroutines.launch

@Composable
private fun Sheet(close: () -> Unit, content: @Composable () -> Unit) {
    val skin = LocalSkin.current
    ModalBottomSheet(close, sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true), containerColor = skin.surface, contentColor = skin.text) {
        Column(Modifier.verticalScroll(rememberScrollState()).padding(bottom = 18.dp)) { content() }
    }
}

@Composable
fun Action(glyph: Glyph, text: String, detail: String? = null, run: () -> Unit) {
    val skin = LocalSkin.current
    Row(Modifier.fillMaxWidth().clickable(onClick = run).heightIn(min = 52.dp).padding(horizontal = 24.dp, vertical = 8.dp), Arrangement.spacedBy(18.dp), Alignment.CenterVertically) {
        Icon(glyph, skin.muted)
        Line(text, Type.name, modifier = Modifier.weight(1f))
        if (detail != null) Line(detail, Type.small, skin.muted)
    }
}

/** Menus and dialogs that can open from anywhere. */
@Composable
fun Sheets() {
    val skin = LocalSkin.current
    Nav.menu?.let { subject ->
        fun close() { Nav.menu = null }
        Sheet(::close) {
            Row(Modifier.padding(horizontal = 24.dp).padding(bottom = 12.dp), Arrangement.spacedBy(14.dp), Alignment.CenterVertically) {
                Cover(subject.tracks.firstOrNull(), Modifier.size(56.dp))
                Column(Modifier.weight(1f)) {
                    Line(subject.title, Type.head)
                    if (subject.detail.isNotEmpty()) Line(subject.detail, Type.small, skin.muted)
                }
            }
            val present = subject.tracks.filter { !it.missing }
            if (present.isNotEmpty()) {
                if (subject.song == null) {
                    Action(Glyph.Play, "Play") { close(); Playback.play(present, 0, shuffle = false, from = subject.title) }
                    Action(Glyph.Shuffle, "Shuffle") { close(); Playback.play(present, shuffle = true, from = subject.title) }
                }
                Action(Glyph.Next, "Play next") { close(); Playback.add(present, next = true) }
                Action(Glyph.Queue, "Add to queue") { close(); Playback.add(present, next = false) }
                Action(Glyph.Mix, "Start mix") { close(); startMix(present) }
                Action(Glyph.Playlists, "Add to playlist") { close(); Nav.collecting = present }
            }
            subject.song?.let { song ->
                val favorite = song.id in Library.favorites.collectAsStateWithLifecycle().value
                Action(if (favorite) Glyph.Hearted else Glyph.Heart, if (favorite) "Remove from favorites" else "Add to favorites") {
                    close()
                    Library.rate(song.id, if (favorite) null else true)
                    Playback.notice(if (favorite) "Removed from favorites" else "Added to favorites")
                }
            }
            subject.extra.forEach { (glyph, text, run) -> Action(glyph, text) { close(); run() } }
            subject.song?.let { song ->
                if (!song.missing) {
                    if (song.album.isNotEmpty()) Action(Glyph.Album, "Go to album") { Nav.open(Page.Songs(Kind.Album, song.album)) }
                    if (song.artist.isNotEmpty()) Action(Glyph.Artist, "Go to artist") { Nav.open(Page.Songs(Kind.Artist, song.artist)) }
                }
                Action(Glyph.Info, "Details") { close(); Nav.details = song }
            }
        }
    }
    Nav.collecting?.let { tracks -> Collect(tracks) { Nav.collecting = null } }
    Nav.details?.let { track ->
        Sheet({ Nav.details = null }) {
            Text(track.title, Modifier.padding(horizontal = 24.dp).padding(bottom = 10.dp), skin.text, style = Type.title)
            val plays by Library.plays.collectAsStateWithLifecycle()
            for ((name, value) in listOf(
                "Artist" to track.artist, "Album" to track.album, "Album artist" to track.albumArtist, "Genre" to track.genre, "Year" to track.year?.toString().orEmpty(),
                "Track" to listOfNotNull(track.disc?.let { "disc $it" }, track.number?.let { "no. $it" }).joinToString(", "),
                "Length" to clock(track.durationMs), "Size" to "%.1f MB".format(track.size / 1048576.0),
                "Added" to DateFormat.getDateInstance().format(Date(track.addedAt * 1000)), "Played" to plays.count { it.track == track.id }.let { if (it == 1) "once" else "$it times" }, "File" to track.path,
            )) if (value.isNotEmpty()) Row(Modifier.padding(horizontal = 24.dp, vertical = 6.dp), Arrangement.spacedBy(14.dp)) {
                Text(name, Modifier.weight(.3f), skin.muted, style = Type.label)
                Text(value, Modifier.weight(.7f), skin.text, style = Type.text)
            }
        }
    }
}

@Composable
private fun Collect(tracks: List<Track>, close: () -> Unit) {
    val playlists by Library.playlists.collectAsStateWithLifecycle()
    var naming by remember { mutableStateOf(false) }
    val ids = tracks.map { it.id }
    if (naming) return NameDialog("New playlist", "", "Create", close) { name ->
        Library.scope.launch { Library.createPlaylist(name, ids); Playback.notice("“$name” has ${songs(ids.size)}") }
        close()
    }
    Sheet(close) {
        Text("Add ${songs(tracks.size)} to", Modifier.padding(horizontal = 24.dp).padding(bottom = 8.dp), style = Type.head)
        Action(Glyph.Add, "New playlist") { naming = true }
        for (list in playlists) Action(Glyph.Playlists, list.name, songs(list.entries.size)) {
            Library.edit { addToPlaylist(list.id, ids) }
            Playback.notice("Added to “${list.name}”")
            close()
        }
    }
}

@Composable
fun NameDialog(title: String, first: String, action: String, close: () -> Unit, done: (String) -> Unit) {
    var name by remember { mutableStateOf(first) }
    val focus = remember { FocusRequester() }
    fun finish() { if (name.isNotBlank()) done(name.trim()) }
    LaunchedEffect(Unit) { focus.requestFocus() }
    AlertDialog(close, title = { Text(title) }, containerColor = LocalSkin.current.surface,
        text = { OutlinedTextField(name, { name = it.take(100) }, Modifier.focusRequester(focus), label = { Text("Name") }, singleLine = true,
            keyboardOptions = KeyboardOptions(KeyboardCapitalization.Sentences, imeAction = ImeAction.Done), keyboardActions = KeyboardActions { finish() }) },
        confirmButton = { TextButton(::finish, enabled = name.isNotBlank()) { Text(action) } }, dismissButton = { TextButton(close) { Text("Cancel") } })
}

@Composable
fun ConfirmDialog(title: String, text: String, action: String, close: () -> Unit, done: () -> Unit) = AlertDialog(close, containerColor = LocalSkin.current.surface,
    title = { Text(title) }, text = { Text(text) }, confirmButton = { TextButton({ close(); done() }) { Text(action) } }, dismissButton = { TextButton(close) { Text("Cancel") } })
