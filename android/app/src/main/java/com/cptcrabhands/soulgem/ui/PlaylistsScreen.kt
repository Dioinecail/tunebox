package com.cptcrabhands.soulgem.ui

import android.content.Context
import android.net.Uri
import android.provider.OpenableColumns
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.compose.ui.zIndex
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.cptcrabhands.soulgem.data.Library
import com.cptcrabhands.soulgem.data.M3u
import com.cptcrabhands.soulgem.data.Playlist
import com.cptcrabhands.soulgem.data.Track
import com.cptcrabhands.soulgem.data.fold
import com.cptcrabhands.soulgem.data.songs
import com.cptcrabhands.soulgem.data.span
import com.cptcrabhands.soulgem.play.Playback
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch

private fun covers(tracks: List<Track>) = tracks.filter { !it.missing }.distinctBy { fold(it.album) }.take(4)

@Composable
fun PlaylistsScreen() {
    val skin = LocalSkin.current
    val context = LocalContext.current
    val catalog by Library.catalog.collectAsStateWithLifecycle()
    val playlists by Library.playlists.collectAsStateWithLifecycle()
    var naming by remember { mutableStateOf(false) }
    val import = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { file -> if (file != null) importPlaylist(context.applicationContext, file) }
    if (naming) NameDialog("New playlist", "", "Create", { naming = false }) { name -> naming = false; Library.scope.launch { Library.createPlaylist(name, emptyList()) } }
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(bottom = 24.dp)) {
        item {
            Row(Modifier.padding(horizontal = GUTTER).padding(top = 4.dp, bottom = 14.dp), Arrangement.spacedBy(10.dp)) {
                Pill("New playlist", Glyph.Add, main = true) { naming = true }
                // File managers disagree on what type a playlist is.
                Pill("Import M3U", Glyph.Import) { import.launch(arrayOf("*/*")) }
            }
        }
        if (playlists.isEmpty()) item { Empty(Glyph.Playlists, "No playlists yet", "Make one here, or add songs from their menu. Playlists from the Windows app can be brought over as M3U files.") }
        items(playlists, { it.id }) { list ->
            val tracks = remember(list, catalog) { list.entries.mapNotNull { catalog.byId[it.track] } }
            Row(Modifier.fillMaxWidth().press { Nav.open(Page.List(list.id)) }.heightIn(min = 78.dp).padding(start = GUTTER, end = 8.dp), Arrangement.spacedBy(14.dp), Alignment.CenterVertically) {
                Collage(covers(tracks), Modifier.size(62.dp), RoundedCornerShape(12.dp))
                Column(Modifier.weight(1f)) {
                    Line(list.name, Type.name)
                    Line(songs(tracks.size), Type.small, skin.muted)
                }
                if (tracks.isNotEmpty()) IconButton(Glyph.Play, "Play ${list.name}", size = 16.dp) { Playback.play(tracks.filter { !it.missing }, 0, shuffle = false, from = list.name) }
            }
        }
    }
}

private fun importPlaylist(context: Context, file: Uri) {
    Library.scope.launch(Dispatchers.IO) {
        try {
            val name = context.contentResolver.query(file, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { if (it.moveToFirst()) it.getString(0) else null }
            val bytes = context.contentResolver.openInputStream(file)!!.use { input ->
                val buffer = java.io.ByteArrayOutputStream()
                val part = ByteArray(64 * 1024)
                while (true) { val read = input.read(part); if (read < 0) break; buffer.write(part, 0, read); require(buffer.size() <= M3u.MAX_BYTES) { "The file is too large" } }
                buffer.toByteArray()
            }
            val found = M3u.match(M3u.paths(M3u.decode(bytes)), Library.catalog.value.tracks)
            val tracks = found.filterNotNull()
            if (tracks.isEmpty()) return@launch Playback.notice("None of its songs are on this phone.")
            Library.createPlaylist(name?.substringBeforeLast('.')?.ifBlank { null } ?: "Imported playlist", tracks.map { it.id })
            Playback.notice(if (tracks.size == found.size) "${songs(tracks.size)} imported" else "${tracks.size} of ${songs(found.size)} are on this phone")
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            android.util.Log.w("Soulgem", "Import failed", e)
            Playback.notice("This file can’t be read as a playlist.")
        }
    }
}

@Composable
fun PlaylistScreen(id: Long) {
    val skin = LocalSkin.current
    val context = LocalContext.current.applicationContext
    val catalog by Library.catalog.collectAsStateWithLifecycle()
    val playlists by Library.playlists.collectAsStateWithLifecycle()
    val now by Playback.now.collectAsStateWithLifecycle()
    val playlist = playlists.find { it.id == id } ?: return Column { TopBar("Playlist") }
    var renaming by remember { mutableStateOf(false) }
    var deleting by remember { mutableStateOf(false) }
    // One state for as long as the page is open, since dragging writes to it.
    var rows by remember { mutableStateOf(playlist.entries) }
    LaunchedEffect(playlist.entries) { rows = playlist.entries }
    val pairs by remember(catalog) { derivedStateOf { rows.mapNotNull { entry -> catalog.byId[entry.track]?.let { entry to it } } } }
    val tracks = pairs.map { it.second }
    val list = rememberLazyListState()
    val saved by rememberUpdatedState(playlist.entries)
    val moving = rememberCoroutineScope()
    val reorder = remember(list) {
        Reorder(list, moving, { from, to -> rows = rows.toMutableList().apply { val at = indexOfFirst { it.id == to }; add(at, removeAt(indexOfFirst { it.id == from })) } }) {
            if (rows != saved) rows.map(Playlist.Entry::id).let { ids -> Library.edit { arrange(ids) } }
        }
    }
    val export = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("audio/x-mpegurl")) { file ->
        if (file != null) Library.scope.launch(Dispatchers.IO) {
            try {
                context.contentResolver.openOutputStream(file, "wt")!!.use { it.write(M3u.write(tracks).toByteArray()) }
                Playback.notice("Playlist exported")
            } catch (e: java.io.IOException) { Playback.notice("The playlist could not be saved there.") }
        }
    }
    if (renaming) NameDialog("Rename playlist", playlist.name, "Rename", { renaming = false }) { name -> renaming = false; Library.edit { renamePlaylist(id, name) } }
    if (deleting) ConfirmDialog("Delete “${playlist.name}”?", "The songs stay on this phone.", "Delete", { deleting = false }) { Nav.back(); Library.edit { deletePlaylist(id) } }
    Column(Modifier.fillMaxSize()) {
        TopBar("") {
            IconButton(Glyph.More, "More for ${playlist.name}") {
                Nav.menu = Subject(playlist.name, songs(tracks.size), tracks, extra = listOf(
                    Triple(Glyph.Edit, "Rename") { renaming = true },
                    Triple(Glyph.Export, "Export as M3U") { export.launch("${playlist.name.replace(Regex("[\\\\/:*?\"<>|]"), "_")}.m3u8") },
                    Triple(Glyph.Trash, "Delete playlist") { deleting = true }))
            }
        }
        LazyColumn(Modifier.fillMaxSize(), list, PaddingValues(bottom = 24.dp)) {
            item("head") {
                Column(Modifier.padding(GUTTER, 4.dp, GUTTER, 14.dp), Arrangement.spacedBy(16.dp)) {
                    Row(horizontalArrangement = Arrangement.spacedBy(16.dp), verticalAlignment = Alignment.CenterVertically) {
                        Collage(covers(tracks), Modifier.size(120.dp))
                        Column(Modifier.weight(1f), Arrangement.spacedBy(5.dp)) {
                            Text(playlist.name, color = skin.text, style = Type.title, maxLines = 4)
                            Text("${songs(tracks.size)} · ${span(tracks.sumOf { it.durationMs })}", color = skin.muted, style = Type.small)
                        }
                    }
                    if (tracks.any { !it.missing }) PlayButtons(tracks.filter { !it.missing }, playlist.name)
                }
            }
            if (tracks.isEmpty()) item("none") { Empty(Glyph.Music, "Nothing in here yet", "Long-press songs in the library to pick several, or use the menu beside a song.") }
            itemsIndexed(pairs, { _, pair -> pair.first.id }, { _, _ -> "row" }) { i, (entry, track) ->
                val lifted = reorder.key == entry.id
                SongRow(track, Modifier.zIndex(if (lifted) 1f else 0f).graphicsLayer { translationY = reorder.shift(entry.id) }.background(if (lifted) skin.raised else Color.Transparent),
                    current = now.current?.track == track.id, playing = now.playing, tail = {
                        IconButton(Glyph.More, "More for ${track.title}", color = skin.muted, area = 42.dp) {
                            menuFor(track, listOf(Triple(Glyph.Trash, "Remove from playlist") { Library.edit { removeEntry(entry.id) } }))
                        }
                        Box(reorder.handle(entry.id).size(44.dp), Alignment.Center) { Icon(Glyph.Grip, skin.muted) }
                    }) { Playback.play(tracks, i, from = playlist.name) }
            }
        }
    }
}
