package com.cptcrabhands.soulgem.ui

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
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
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.cptcrabhands.soulgem.data.Catalog
import com.cptcrabhands.soulgem.data.Group
import com.cptcrabhands.soulgem.data.Kind
import com.cptcrabhands.soulgem.data.Library
import com.cptcrabhands.soulgem.data.songs
import com.cptcrabhands.soulgem.play.Now
import com.cptcrabhands.soulgem.play.Playback

/** Finds music by words. Without any it offers artists and genres to look through. */
@Composable
fun SearchScreen() {
    val catalog by Library.catalog.collectAsStateWithLifecycle()
    val now by Playback.now.collectAsStateWithLifecycle()
    var query by rememberSaveable { mutableStateOf("") }
    val selection = remember { Selection() }
    Column(Modifier.fillMaxSize()) {
        if (selection.ids.isNotEmpty()) SelectionBar(selection, catalog.search(query))
        else {
            // The results need the room.
            AnimatedVisibility(query.isBlank(), enter = expandVertically(tween(180)) + fadeIn(tween(180)), exit = shrinkVertically(tween(180)) + fadeOut(tween(90))) {
                Text("Search", Modifier.padding(start = GUTTER, top = 18.dp, bottom = 4.dp), LocalSkin.current.text, style = Type.hero)
            }
            SearchField(query, Modifier.padding(horizontal = GUTTER).padding(top = 10.dp, bottom = 10.dp)) { query = it }
        }
        BackHandler(query.isNotEmpty() && selection.ids.isEmpty()) { query = "" }
        if (query.isBlank()) Explore(catalog) else Results(catalog, query, now, selection)
    }
}

@Composable
private fun Explore(catalog: Catalog) {
    val plays by Library.plays.collectAsStateWithLifecycle()
    // The most played first, then those with the most songs.
    val (artists, genres) = remember(catalog, plays) {
        val counts = plays.groupingBy { it.track }.eachCount()
        fun best(groups: List<Group>) = groups.filter { it.name.isNotEmpty() }.sortedWith(compareByDescending<Group> { group -> group.tracks.sumOf { counts[it.id] ?: 0 } }.thenByDescending { it.tracks.size })
        best(catalog.artists).take(20) to best(catalog.genres).take(12)
    }
    if (artists.isEmpty() && genres.isEmpty()) return Empty(Glyph.Search, "Look for a song", "Type part of its name.")
    val across = if (LocalConfiguration.current.screenWidthDp < 600) 2 else 4
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(bottom = 26.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        if (artists.isNotEmpty()) item("artists") {
            Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                SeeAll(Section.Artists)
                LazyRow(contentPadding = PaddingValues(horizontal = GUTTER), horizontalArrangement = Arrangement.spacedBy(14.dp)) {
                    items(artists, { it.name }) { Tile(it.shownName(), songs(it.tracks.size), it.cover, Modifier.width(104.dp), round = true, onLong = { menuFor(it) }) { Nav.open(it) } }
                }
            }
        }
        if (genres.isNotEmpty()) item("genres") { SeeAll(Section.Genres, Modifier.padding(top = 8.dp)) }
        items(genres.chunked(across), { it[0].name }) { row ->
            Row(Modifier.padding(horizontal = GUTTER), Arrangement.spacedBy(10.dp)) {
                for (genre in row) GenreCard(genre, Modifier.weight(1f))
                repeat(across - row.size) { Spacer(Modifier.weight(1f)) }
            }
        }
    }
}

/** A genre in the color of one of its covers, which peeks in at the corner. */
@Composable
private fun GenreCard(genre: Group, modifier: Modifier = Modifier) {
    val skin = LocalSkin.current
    Box(modifier.press(onLong = { menuFor(genre) }) { Nav.open(genre) }.clip(RoundedCornerShape(18.dp)).background(lerp(skin.bg, tintOf(genre.cover), .42f)).height(96.dp)) {
        Cover(genre.cover, Modifier.align(Alignment.BottomEnd).offset(11.dp, 11.dp).rotate(18f).size(60.dp), RoundedCornerShape(8.dp))
        Text(genre.name, Modifier.padding(14.dp, 12.dp), skin.text, style = Type.name, maxLines = 2, overflow = TextOverflow.Ellipsis)
    }
}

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
private fun Results(catalog: Catalog, query: String, now: Now, selection: Selection) {
    val found by remember(catalog, query) { derivedStateOf { catalog.search(query) } }
    val albums = remember(catalog, query) { catalog.searchGroups(Kind.Album, query) }
    val artists = remember(catalog, query) { catalog.searchGroups(Kind.Artist, query) }
    if (found.isEmpty()) return Empty(Glyph.Search, "Nothing matches", "Try fewer or other words. Parts of words count too.")
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(bottom = 20.dp)) {
        for ((title, groups) in listOf("Artists" to artists, "Albums" to albums)) if (groups.isNotEmpty()) item(title) {
            Column(Modifier.padding(top = 8.dp, bottom = 14.dp), Arrangement.spacedBy(10.dp)) {
                Heading(title)
                LazyRow(contentPadding = PaddingValues(horizontal = GUTTER), horizontalArrangement = Arrangement.spacedBy(14.dp)) {
                    items(groups, { it.name }) { Tile(it.shownName(), if (it.kind == Kind.Album) it.shownArtists() else songs(it.tracks.size), it.cover, Modifier.width(112.dp), it.kind == Kind.Artist, onLong = { menuFor(it) }) { Nav.open(it) } }
                }
            }
        }
        item("songs") { Heading("Songs", "${found.size}", Modifier.padding(vertical = 6.dp)) }
        songRows(found, "Search results", now, selection)
    }
}
