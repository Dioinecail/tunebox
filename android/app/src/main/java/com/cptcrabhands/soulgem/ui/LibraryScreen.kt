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
import androidx.compose.foundation.lazy.grid.LazyGridScope
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.cptcrabhands.soulgem.data.Catalog
import com.cptcrabhands.soulgem.data.Group
import com.cptcrabhands.soulgem.data.Kind
import com.cptcrabhands.soulgem.data.Library
import com.cptcrabhands.soulgem.data.Recent
import com.cptcrabhands.soulgem.data.Settings
import com.cptcrabhands.soulgem.data.Sort
import com.cptcrabhands.soulgem.data.Track
import com.cptcrabhands.soulgem.data.fold
import com.cptcrabhands.soulgem.data.recentlyAdded
import com.cptcrabhands.soulgem.data.recentlyPlayed
import com.cptcrabhands.soulgem.data.shownAlbum
import com.cptcrabhands.soulgem.data.shownArtist
import com.cptcrabhands.soulgem.data.songs
import com.cptcrabhands.soulgem.data.span
import com.cptcrabhands.soulgem.play.Now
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

/** Rows of songs. A tap plays the list from there, as a queue named [from]. */
fun LazyListScope.songRows(tracks: List<Track>, from: String, now: Now, selection: Selection, numbers: Boolean = false, look: (Int, Track) -> Modifier = { _, _ -> Modifier }, detail: (Track) -> String = { it.shownArtist() }) {
    itemsIndexed(tracks, { _, track -> track.id }) { i, track ->
        SongRow(track, look(i, track), number = if (numbers) track.number ?: (i + 1) else null, current = now.current?.track == track.id, playing = now.playing, checked = track.id in selection.ids,
            detail = detail(track), onLong = { selection.toggle(track.id) }, tail = { IconButton(Glyph.More, "More for ${track.title}", color = LocalSkin.current.muted) { menuFor(track) } }) {
            if (selection.ids.isNotEmpty()) selection.toggle(track.id) else Playback.play(tracks, i, from = from)
        }
    }
}

@Composable
fun PlayButtons(tracks: List<Track>, from: String, modifier: Modifier = Modifier) {
    Row(modifier.fillMaxWidth(), Arrangement.spacedBy(10.dp)) {
        Pill("Play", Glyph.Play, Modifier.weight(1f), main = true) { Playback.play(tracks, 0, shuffle = false, from = from) }
        Pill("Shuffle", Glyph.Shuffle, Modifier.weight(1f)) { Playback.play(tracks, shuffle = true, from = from) }
    }
}

/** The library's menu, with the latest music below it. */
@Composable
fun LibraryScreen() {
    val skin = LocalSkin.current
    val catalog by Library.catalog.collectAsStateWithLifecycle()
    val plays by Library.plays.collectAsStateWithLifecycle()
    val added = remember(catalog) { recentlyAdded(catalog) }
    val played = remember(catalog, plays) { recentlyPlayed(catalog, plays) }
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(top = 10.dp, bottom = 26.dp)) {
        item("title") {
            Row(Modifier.padding(start = GUTTER, end = 8.dp, bottom = 14.dp)) {
                Text("Library", Modifier.weight(1f).padding(top = 8.dp), skin.text, style = Type.hero)
                MoreLists()
            }
        }
        item("doors") {
            Column(Modifier.padding(horizontal = GUTTER), Arrangement.spacedBy(10.dp)) {
                val across = if (LocalConfiguration.current.screenWidthDp < 600) 2 else 4
                for (row in listOf(Section.Songs, Section.Albums, Section.Playlists, Section.Favorites).chunked(across)) Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    for (section in row) Row(Modifier.weight(1f).press { Nav.open(section) }.clip(RoundedCornerShape(18.dp)).background(skin.raised).heightIn(min = 60.dp).padding(horizontal = 16.dp),
                        Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
                        Line(section.label, Type.name, skin.live, Modifier.weight(1f))
                        Icon(section.glyph, skin.live, 22.dp)
                    }
                }
            }
        }
        shelf(Section.Added, added)
        shelf(Section.Played, played)
    }
}

/** The lists that are asked for less often. */
@Composable
private fun MoreLists() {
    var open by remember { mutableStateOf(false) }
    Box {
        IconButton(Glyph.Menu, "More lists") { open = true }
        Menu(open, { open = false }) {
            for (section in listOf(Section.Artists, Section.Genres, Section.Folders))
                DropdownMenuItem({ Text(section.label) }, { open = false; Nav.open(section) }, leadingIcon = { Icon(section.glyph, LocalSkin.current.muted) })
        }
    }
}

/** A heading with a button that shows everything. */
@Composable
fun SeeAll(section: Section, modifier: Modifier = Modifier) {
    val skin = LocalSkin.current
    Row(modifier.fillMaxWidth().padding(start = GUTTER, end = GUTTER - 4.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(section.label, Modifier.weight(1f), skin.text, style = Type.head)
        Box(Modifier.press { Nav.open(section) }.size(46.dp).semantics { contentDescription = "See all: ${section.label}" }, Alignment.Center) {
            Box(Modifier.size(38.dp, 30.dp).clip(CircleShape).background(skin.raised), Alignment.Center) { Icon(Glyph.Eye, skin.live, 18.dp) }
        }
    }
}

private fun LazyListScope.shelf(section: Section, list: List<Recent>) {
    if (list.isNotEmpty()) item(section.name) {
        Column(Modifier.padding(top = 18.dp), Arrangement.spacedBy(6.dp)) {
            SeeAll(section)
            LazyRow(contentPadding = PaddingValues(horizontal = GUTTER), horizontalArrangement = Arrangement.spacedBy(14.dp)) {
                items(list.take(20), { it.key }) { RecentTile(it, Modifier.width(166.dp)) }
            }
        }
    }
}

@Composable
private fun RecentTile(recent: Recent, modifier: Modifier = Modifier) {
    val song = recent.song
    val album = recent.album ?: return Tile(song.title, song.shownArtist(), song, modifier, tint = LocalSkin.current.link, onLong = { menuFor(song) }) { Playback.play(listOf(song), 0) }
    Tile(album.shownName(), album.shownArtists(), album.cover, modifier, tint = LocalSkin.current.link, onLong = { menuFor(album) }) { Nav.open(album) }
}

/** One list of the library on a page of its own. */
@Composable
fun BrowseScreen(section: Section) {
    val catalog by Library.catalog.collectAsStateWithLifecycle()
    Column(Modifier.fillMaxSize()) {
        when (section) {
            Section.Songs -> Songs(catalog)
            Section.Favorites -> Favorites(catalog)
            else -> TopBar(section.label)
        }
        when (section) {
            Section.Songs, Section.Favorites -> Unit
            Section.Playlists -> PlaylistsScreen()
            Section.Albums -> Tiles(140.dp) { items(catalog.albums, { it.name }) { Tile(it.shownName(), it.shownArtists(), it.cover, onLong = { menuFor(it) }) { Nav.open(it) } } }
            Section.Artists -> Tiles(104.dp) { items(catalog.artists, { it.name }) { Tile(it.shownName(), songs(it.tracks.size), it.cover, round = true, onLong = { menuFor(it) }) { Nav.open(it) } } }
            Section.Genres -> Groups(catalog.genres)
            Section.Folders -> Groups(catalog.folders)
            Section.Added -> remember(catalog) { recentlyAdded(catalog) }.let { list -> Tiles(140.dp) { items(list, { it.key }) { RecentTile(it) } } }
            Section.Played -> {
                val plays by Library.plays.collectAsStateWithLifecycle()
                val list = remember(catalog, plays) { recentlyPlayed(catalog, plays) }
                if (list.isEmpty()) Empty(Glyph.Clock, "Nothing played yet", "Albums appear here once you have listened to one of their songs.")
                else Tiles(140.dp) { items(list, { it.key }) { RecentTile(it) } }
            }
        }
    }
}

@Composable
private fun Tiles(least: Dp, content: LazyGridScope.() -> Unit) = LazyVerticalGrid(GridCells.Adaptive(least), contentPadding = PaddingValues(GUTTER, 8.dp, GUTTER, 24.dp),
    horizontalArrangement = Arrangement.spacedBy(14.dp), verticalArrangement = Arrangement.spacedBy(18.dp), content = content)

@Composable
private fun Favorites(catalog: Catalog) {
    val ids by Library.favorites.collectAsStateWithLifecycle()
    val now by Playback.now.collectAsStateWithLifecycle()
    val selection = remember { Selection() }
    val tracks = remember(catalog, ids) { ids.mapNotNull { catalog.byId[it] }.filter { !it.missing } }
    if (selection.ids.isNotEmpty()) SelectionBar(selection, tracks) else TopBar(Section.Favorites.label)
    if (tracks.isEmpty()) return Empty(Glyph.Heart, "No favorites yet", "Songs you like in the player are kept here. “Add to favorites” in a song’s menu does the same.")
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(bottom = 20.dp)) {
        item("head") { ListHead(tracks, "Favorites") }
        songRows(tracks, "Favorites", now, selection)
    }
}

@Composable
private fun ListHead(tracks: List<Track>, from: String) = Column(Modifier.padding(horizontal = GUTTER).padding(top = 4.dp, bottom = 8.dp), Arrangement.spacedBy(12.dp)) {
    PlayButtons(tracks, from)
    Text("${songs(tracks.size)} · ${span(tracks.sumOf { it.durationMs })}", color = LocalSkin.current.muted, style = Type.small)
}

@Composable
private fun Songs(catalog: Catalog) {
    val skin = LocalSkin.current
    val now by Playback.now.collectAsStateWithLifecycle()
    val selection = remember { Selection() }
    val sortName by Settings.sort.flow.collectAsStateWithLifecycle()
    val reverse by Settings.reverse.flow.collectAsStateWithLifecycle()
    val sort = Sort.entries.find { it.name == sortName } ?: Sort.Title
    val tracks = remember(catalog, sort, reverse) { Catalog.sorted(catalog.tracks, sort, reverse) }
    val list = rememberLazyListState()
    if (selection.ids.isNotEmpty()) SelectionBar(selection, tracks)
    else TopBar(Section.Songs.label) {
        var open by remember { mutableStateOf(false) }
        Box {
            Row(Modifier.press("Change the order") { open = true }.heightIn(min = 46.dp).padding(horizontal = 12.dp), Arrangement.spacedBy(6.dp), Alignment.CenterVertically) {
                Text(sort.label, color = skin.text, style = Type.label)
                Icon(if (reverse) Glyph.Up else Glyph.Down, skin.muted, 14.dp)
            }
            Menu(open, { open = false }) {
                for (option in Sort.entries) DropdownMenuItem({ Text(option.label) }, {
                    // Choosing the same order again turns it around.
                    if (option == sort) Settings.reverse.set(!reverse) else { Settings.sort.set(option.name); Settings.reverse.set(false) }
                    open = false
                }, trailingIcon = { if (option == sort) Icon(if (reverse) Glyph.Up else Glyph.Down, skin.live, 16.dp) })
            }
        }
    }
    Box(Modifier.fillMaxSize()) {
        LazyColumn(Modifier.fillMaxSize(), list, PaddingValues(bottom = 20.dp)) {
            item("head") { ListHead(tracks, "Songs") }
            songRows(tracks, "Songs", now, selection) { if (sort == Sort.Album) "${it.shownAlbum()} · ${it.shownArtist()}" else it.shownArtist() }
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
