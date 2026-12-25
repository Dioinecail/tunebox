package com.cptcrabhands.soulgem.ui

import androidx.activity.compose.BackHandler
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
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.cptcrabhands.soulgem.data.Catalog
import com.cptcrabhands.soulgem.data.Group
import com.cptcrabhands.soulgem.data.Kind
import com.cptcrabhands.soulgem.data.Library
import com.cptcrabhands.soulgem.data.Settings
import com.cptcrabhands.soulgem.data.Sort
import com.cptcrabhands.soulgem.data.Track
import com.cptcrabhands.soulgem.data.fold
import com.cptcrabhands.soulgem.data.shownAlbum
import com.cptcrabhands.soulgem.data.shownArtist
import com.cptcrabhands.soulgem.data.songs
import com.cptcrabhands.soulgem.play.Playback

private fun initial(text: String) = fold(text).firstOrNull()?.uppercase()?.takeIf { it[0].isLetter() } ?: "#"

/** Songs that were picked with a long press. */
class Selection {
    var ids by mutableStateOf(emptySet<Long>())
    fun toggle(id: Long) { ids = if (id in ids) ids - id else ids + id }
}

/** The bar that replaces the header while songs are picked. */
@Composable
fun SelectionBar(selection: Selection, tracks: List<Track>) {
    val skin = LocalSkin.current
    BackHandler { selection.ids = emptySet() }
    fun take() = tracks.filter { it.id in selection.ids }.also { selection.ids = emptySet() }
    Row(Modifier.fillMaxWidth().background(skin.raised).heightIn(min = 56.dp).padding(horizontal = 6.dp), verticalAlignment = Alignment.CenterVertically) {
        IconButton(Glyph.Close, "Clear selection") { selection.ids = emptySet() }
        Text("${selection.ids.size}", Modifier.weight(1f).padding(start = 6.dp), skin.text, style = Type.head)
        IconButton(Glyph.Play, "Play", size = 18.dp) { Playback.play(take(), 0, shuffle = false) }
        IconButton(Glyph.Next, "Play next", size = 18.dp) { Playback.add(take(), next = true) }
        IconButton(Glyph.Queue, "Add to queue") { Playback.add(take(), next = false) }
        IconButton(Glyph.Playlists, "Add to playlist") { Nav.collecting = take() }
        IconButton(Glyph.Check, "Select all") { selection.ids = tracks.map { it.id }.toSet() }
    }
}

/** Rows of songs. A tap plays the list from there. */
fun LazyListScope.songRows(tracks: List<Track>, now: com.cptcrabhands.soulgem.play.Now, selection: Selection, numbers: Boolean = false, detail: (Track) -> String = { it.shownArtist() }) {
    itemsIndexed(tracks, { _, track -> track.id }) { i, track ->
        SongRow(track, number = if (numbers) track.number ?: (i + 1) else null, current = now.current?.track == track.id, playing = now.playing, checked = track.id in selection.ids,
            detail = detail(track), onLong = { selection.toggle(track.id) }, tail = { IconButton(Glyph.More, "More for ${track.title}", color = LocalSkin.current.muted) { menuFor(track) } }) {
            if (selection.ids.isNotEmpty()) selection.toggle(track.id) else Playback.play(tracks, i)
        }
    }
}

@Composable
fun PlayButtons(tracks: List<Track>, modifier: Modifier = Modifier) {
    Row(modifier.fillMaxWidth(), Arrangement.spacedBy(10.dp)) {
        Pill("Play", Glyph.Play, Modifier.weight(1f), main = true) { Playback.play(tracks, 0, shuffle = false) }
        Pill("Shuffle", Glyph.Shuffle, Modifier.weight(1f)) { Playback.play(tracks, shuffle = true) }
    }
}

private enum class Section(val label: String) { Songs("Songs"), Albums("Albums"), Artists("Artists"), Genres("Genres"), Folders("Folders") }

@Composable
fun LibraryScreen() {
    val catalog by Library.catalog.collectAsStateWithLifecycle()
    val now by Playback.now.collectAsStateWithLifecycle()
    var section by rememberSaveable { mutableStateOf(Section.Songs) }
    var query by rememberSaveable { mutableStateOf("") }
    val selection = remember { Selection() }
    val sortName by Settings.sort.flow.collectAsStateWithLifecycle()
    val reverse by Settings.reverse.flow.collectAsStateWithLifecycle()
    val sort = Sort.entries.find { it.name == sortName } ?: Sort.Title
    val sorted = remember(catalog, sort, reverse) { Catalog.sorted(catalog.tracks, sort, reverse) }
    Column(Modifier.fillMaxSize()) {
        if (selection.ids.isNotEmpty()) SelectionBar(selection, if (query.isBlank()) sorted else catalog.search(query))
        else SearchField(query, Modifier.padding(horizontal = GUTTER).padding(top = 12.dp, bottom = 10.dp)) { query = it }
        if (query.isNotBlank()) {
            BackHandler { query = "" }
            return@Column Results(catalog, query, now, selection)
        }
        Choices(Section.entries.map { it to it.label }, section, Modifier.padding(bottom = 6.dp)) { section = it; selection.ids = emptySet() }
        when (section) {
            Section.Songs -> Songs(sorted, sort, reverse, now, selection)
            Section.Albums -> LazyVerticalGrid(GridCells.Adaptive(140.dp), contentPadding = PaddingValues(GUTTER, 8.dp, GUTTER, 24.dp),
                horizontalArrangement = Arrangement.spacedBy(14.dp), verticalArrangement = Arrangement.spacedBy(18.dp)) {
                items(catalog.albums, { it.name }) { Tile(it.shownName(), it.shownArtists(), it.cover, onLong = { menuFor(it) }) { Nav.open(it) } }
            }
            Section.Artists -> LazyVerticalGrid(GridCells.Adaptive(104.dp), contentPadding = PaddingValues(GUTTER, 8.dp, GUTTER, 24.dp),
                horizontalArrangement = Arrangement.spacedBy(14.dp), verticalArrangement = Arrangement.spacedBy(18.dp)) {
                items(catalog.artists, { it.name }) { Tile(it.shownName(), songs(it.tracks.size), it.cover, round = true, onLong = { menuFor(it) }) { Nav.open(it) } }
            }
            Section.Genres -> Groups(catalog.genres)
            Section.Folders -> Groups(catalog.folders)
        }
    }
}

@Composable
private fun Songs(tracks: List<Track>, sort: Sort, reverse: Boolean, now: com.cptcrabhands.soulgem.play.Now, selection: Selection) {
    val skin = LocalSkin.current
    val list = rememberLazyListState()
    Box(Modifier.fillMaxSize()) {
        LazyColumn(Modifier.fillMaxSize(), list, PaddingValues(bottom = 20.dp)) {
            item("head") {
                var open by remember { mutableStateOf(false) }
                Row(Modifier.fillMaxWidth().padding(start = GUTTER, end = 4.dp), verticalAlignment = Alignment.CenterVertically) {
                    Text(songs(tracks.size), Modifier.weight(1f), skin.muted, style = Type.small)
                    IconButton(Glyph.Shuffle, "Shuffle all", size = 18.dp) { Playback.play(tracks, shuffle = true) }
                    Box {
                        Row(Modifier.press { open = true }.heightIn(min = 46.dp).padding(horizontal = 10.dp), Arrangement.spacedBy(6.dp), Alignment.CenterVertically) {
                            Text(sort.label, color = skin.text, style = Type.label)
                            Icon(if (reverse) Glyph.Up else Glyph.Down, skin.muted, 14.dp)
                        }
                        DropdownMenu(open, { open = false }) {
                            for (option in Sort.entries) DropdownMenuItem({ Text(option.label) }, {
                                // Choosing the same order again turns it around.
                                if (option == sort) Settings.reverse.set(!reverse) else { Settings.sort.set(option.name); Settings.reverse.set(false) }
                                open = false
                            }, trailingIcon = { if (option == sort) Icon(if (reverse) Glyph.Up else Glyph.Down, skin.live, 16.dp) })
                        }
                    }
                }
            }
            songRows(tracks, now, selection) { if (sort == Sort.Album) "${it.shownAlbum()} · ${it.shownArtist()}" else it.shownArtist() }
        }
        FastScroll(list, tracks.size + 1, Modifier.align(Alignment.CenterEnd)) { row ->
            val track = tracks[(row - 1).coerceIn(tracks.indices)]
            when (sort) {
                Sort.Artist -> initial(track.artist)
                Sort.Album -> initial(track.album)
                Sort.Year -> track.year?.let { "’%02d".format(it % 100) } ?: "?"
                Sort.Length -> "${track.durationMs / 60_000}′"
                Sort.Added -> java.time.Instant.ofEpochSecond(track.addedAt).atZone(java.time.ZoneId.systemDefault()).let { "’%02d".format(it.year % 100) }
                Sort.Title -> initial(track.title)
            }
        }
    }
}

@Composable
private fun Groups(groups: List<Group>) {
    val skin = LocalSkin.current
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(bottom = 20.dp)) {
        items(groups, { it.name }) { group ->
            Row(Modifier.fillMaxWidth().press(onLong = { menuFor(group) }) { Nav.open(group) }.heightIn(min = 66.dp).padding(start = GUTTER, end = 4.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
                Collage(group.covers, Modifier.size(48.dp), RoundedCornerShape(10.dp))
                Column(Modifier.weight(1f)) {
                    Line(group.shownName(), Type.name)
                    Line(if (group.kind == Kind.Folder) "${songs(group.tracks.size)} · ${shortPath(group.name)}" else songs(group.tracks.size), Type.small, skin.muted)
                }
                IconButton(Glyph.More, "More for ${group.shownName()}", color = skin.muted) { menuFor(group) }
            }
        }
    }
}
fun shortPath(path: String) = path.removePrefix("/storage/emulated/0").removePrefix("/storage/").removePrefix("/").ifEmpty { "Internal storage" }

@Composable
fun SearchField(query: String, modifier: Modifier = Modifier, hint: String = "Songs, artists, albums, genres", change: (String) -> Unit) {
    val skin = LocalSkin.current
    val focus = LocalFocusManager.current
    Row(modifier.fillMaxWidth().clip(RoundedCornerShape(16.dp)).background(skin.field).heightIn(min = 50.dp).padding(start = 16.dp, end = 4.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
        Icon(Glyph.Search, skin.muted, 18.dp)
        Box(Modifier.weight(1f), Alignment.CenterStart) {
            if (query.isEmpty()) Line(hint, Type.text, skin.muted)
            BasicTextField(query, change, Modifier.fillMaxWidth().semantics { contentDescription = "Search" }, textStyle = Type.text.copy(color = skin.text), cursorBrush = SolidColor(skin.primary), singleLine = true,
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search), keyboardActions = KeyboardActions { focus.clearFocus() })
        }
        if (query.isNotEmpty()) IconButton(Glyph.Close, "Clear search", size = 16.dp, area = 44.dp) { change("") }
    }
}

@Composable
private fun Results(catalog: Catalog, query: String, now: com.cptcrabhands.soulgem.play.Now, selection: Selection) {
    val found by remember(catalog, query) { derivedStateOf { catalog.search(query) } }
    val albums = remember(catalog, query) { catalog.searchGroups(Kind.Album, query) }
    val artists = remember(catalog, query) { catalog.searchGroups(Kind.Artist, query) }
    if (found.isEmpty()) return Empty(Glyph.Search, "Nothing matches", "Try fewer or other words. Parts of words count too.")
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(bottom = 20.dp)) {
        for ((title, groups) in listOf("Artists" to artists, "Albums" to albums)) if (groups.isNotEmpty()) item(title) {
            Column(Modifier.padding(top = 8.dp, bottom = 14.dp), Arrangement.spacedBy(10.dp)) {
                Heading(title)
                LazyRow(contentPadding = PaddingValues(horizontal = GUTTER), horizontalArrangement = Arrangement.spacedBy(14.dp)) {
                    items(groups, { it.name }) { Tile(it.shownName(), if (it.kind == Kind.Album) it.shownArtists() else songs(it.tracks.size), it.cover, Modifier.width(112.dp), it.kind == Kind.Artist, { menuFor(it) }) { Nav.open(it) } }
                }
            }
        }
        item("songs") { Heading("Songs", "${found.size}", Modifier.padding(vertical = 6.dp)) }
        songRows(found, now, selection)
    }
}
