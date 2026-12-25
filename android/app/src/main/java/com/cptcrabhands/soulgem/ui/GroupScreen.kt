package com.cptcrabhands.soulgem.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.cptcrabhands.soulgem.data.Kind
import com.cptcrabhands.soulgem.data.Library
import com.cptcrabhands.soulgem.data.fold
import com.cptcrabhands.soulgem.data.shownAlbum
import com.cptcrabhands.soulgem.data.shownArtist
import com.cptcrabhands.soulgem.data.songs
import com.cptcrabhands.soulgem.data.span
import com.cptcrabhands.soulgem.play.Playback

/** An album, artist, genre or folder. */
@Composable
fun GroupScreen(page: Page.Songs) {
    val skin = LocalSkin.current
    val catalog by Library.catalog.collectAsStateWithLifecycle()
    val plays by Library.plays.collectAsStateWithLifecycle()
    val now by Playback.now.collectAsStateWithLifecycle()
    val selection = remember { Selection() }
    val group = remember(catalog, page) { catalog.find(page.kind, page.name) } ?: return Column {
        TopBar(page.name.substringAfterLast('/'))
        Empty(Glyph.Folder, "Nothing here any more", "These songs are no longer on this phone.")
    }
    val album = page.kind == Kind.Album
    val artist = page.kind == Kind.Artist
    // An artist's page begins with what the listener plays most.
    val favourites = remember(group, plays) {
        if (!artist) emptyList() else plays.groupingBy { it.track }.eachCount().let { counts -> group.tracks.filter { (counts[it.id] ?: 0) > 0 }.sortedByDescending { counts[it.id] }.take(5) }
    }
    val records = remember(group, catalog) { if (artist) catalog.albums.filter { a -> a.name.isNotEmpty() && a.tracks.any { fold(it.artist) == fold(group.name) } } else emptyList() }
    val ground = lerp(skin.bg, tintOf(group.cover), .42f)
    Column(Modifier.fillMaxSize()) {
        if (selection.ids.isNotEmpty()) SelectionBar(selection, group.tracks)
        else TopBar("") { IconButton(Glyph.More, "More for ${group.shownName()}") { menuFor(group) } }
        LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(bottom = 24.dp)) {
            item("head") {
                Column(Modifier.background(Brush.verticalGradient(listOf(Color.Transparent, ground, skin.bg))).padding(GUTTER, 4.dp, GUTTER, 14.dp), Arrangement.spacedBy(16.dp)) {
                    Row(horizontalArrangement = Arrangement.spacedBy(16.dp), verticalAlignment = Alignment.CenterVertically) {
                        if (album || artist) Cover(group.cover, Modifier.size(132.dp), if (artist) CircleShape else RoundedCornerShape(14.dp), large = true)
                        else Collage(group.covers, Modifier.size(112.dp))
                        Column(Modifier.weight(1f), Arrangement.spacedBy(5.dp)) {
                            Text(group.shownName(), color = skin.text, style = Type.title, maxLines = 4, overflow = TextOverflow.Ellipsis)
                            if (album) Text(group.artists.take(4).joinToString(", ").ifEmpty { "Unknown artist" }, (if (group.artists.isEmpty()) Modifier else Modifier.press("Go to artist") { Nav.open(Page.Songs(Kind.Artist, group.artists[0])) }).padding(vertical = 3.dp), skin.link, style = Type.name, maxLines = 2, overflow = TextOverflow.Ellipsis)
                            Text(listOfNotNull(if (album) group.tracks.firstNotNullOfOrNull { it.year }?.toString() else null, songs(group.tracks.size), span(group.tracks.sumOf { it.durationMs })).joinToString(" · "),
                                color = skin.muted, style = Type.small)
                            if (page.kind == Kind.Folder) Text(shortPath(group.name), color = skin.muted, style = Type.small, maxLines = 2, overflow = TextOverflow.Ellipsis)
                        }
                    }
                    PlayButtons(group.tracks)
                }
            }
            if (favourites.isNotEmpty()) {
                item("most") { Heading("You play these most", modifier = Modifier.padding(vertical = 6.dp)) }
                items(favourites, { "top${it.id}" }) { track ->
                    SongRow(track, current = now.current?.track == track.id, playing = now.playing, detail = track.shownAlbum(),
                        tail = { IconButton(Glyph.More, "More for ${track.title}", color = skin.muted) { menuFor(track) } }) { Playback.play(favourites, favourites.indexOf(track)) }
                }
            }
            if (records.isNotEmpty()) item("albums") {
                Column(Modifier.padding(vertical = 14.dp), Arrangement.spacedBy(12.dp)) {
                    Heading("Albums")
                    LazyRow(contentPadding = PaddingValues(horizontal = GUTTER), horizontalArrangement = Arrangement.spacedBy(14.dp)) {
                        items(records, { it.name }) { record -> Tile(record.shownName(), record.tracks.firstNotNullOfOrNull { it.year }?.toString() ?: songs(record.tracks.size), record.cover, Modifier.width(132.dp), onLong = { menuFor(record) }) { Nav.open(record) } }
                    }
                }
            }
            if (artist) item("all") { Box(Modifier.padding(vertical = 6.dp)) { Heading("All songs") } }
            songRows(group.tracks, now, selection, numbers = album) { if (artist) it.shownAlbum() else it.shownArtist() }
        }
    }
}
