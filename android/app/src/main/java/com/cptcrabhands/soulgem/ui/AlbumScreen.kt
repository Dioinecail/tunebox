package com.cptcrabhands.soulgem.ui

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.isSpecified
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.cptcrabhands.soulgem.data.Catalog
import com.cptcrabhands.soulgem.data.Group
import com.cptcrabhands.soulgem.data.Kind
import com.cptcrabhands.soulgem.data.Library
import com.cptcrabhands.soulgem.data.Track
import com.cptcrabhands.soulgem.data.fold
import com.cptcrabhands.soulgem.data.shownArtist
import com.cptcrabhands.soulgem.data.songs
import com.cptcrabhands.soulgem.data.span
import com.cptcrabhands.soulgem.play.Playback
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

private val LOSSLESS = setOf("flac", "wav", "aif", "aiff", "ape", "wv")

/** An album: its cover across the whole screen, running out into the cover's own color. */
@Composable
fun AlbumScreen(page: Page.Songs) {
    val skin = LocalSkin.current
    val catalog by Library.catalog.collectAsStateWithLifecycle()
    val album = remember(catalog, page) { catalog.find(page.kind, page.name) } ?: return Column(Modifier.statusBarsPadding()) {
        TopBar(page.name)
        Empty(Glyph.Album, "Nothing here any more", "These songs are no longer on this phone.")
    }
    val cover = album.cover!!
    val tone by produceState(Covers.toneReady(cover), cover) {
        // A slow cover should not keep the songs waiting.
        launch { delay(400); if (value == null) value = Color.Unspecified }
        value = Covers.tone(cover)
    }
    val ground = tone ?: return Box(Modifier.fillMaxSize())
    CompositionLocalProvider(LocalSkin provides remember(skin, ground) { if (ground.isSpecified) skin.on(ground) else skin }) { Album(album, cover, catalog) }
}

@Composable
private fun Album(album: Group, cover: Track, catalog: Catalog) {
    val skin = LocalSkin.current
    val plays by Library.plays.collectAsStateWithLifecycle()
    val now by Playback.now.collectAsStateWithLifecycle()
    val selection = remember { Selection() }
    val list = rememberLazyListState()
    val screen = LocalConfiguration.current
    val tall = minOf(screen.screenWidthDp * 1.08f, screen.screenHeightDp * .66f).dp
    // Guests are named beside their songs.
    val artist = remember(album) { album.shownArtists() }
    val loved = remember(album, plays) {
        val counts = plays.groupingBy { it.track }.eachCount()
        album.tracks.filter { (counts[it.id] ?: 0) >= 3 }.sortedByDescending { counts[it.id] }.take(3).map { it.id }.toSet()
    }
    Box(Modifier.fillMaxSize().background(skin.bg)) {
        LazyColumn(Modifier.fillMaxSize(), list, PaddingValues(bottom = BAR_CORNER + 22.dp)) {
            item("head") { Head(album, cover, artist, catalog, tall, list) }
            songRows(album.tracks, album.shownName(), now, selection, numbers = true, look = { i, track -> Modifier.marks(i == 0, track.id in loved, skin) }) { if (fold(it.artist) == fold(artist)) "" else it.shownArtist() }
            item("end") { Text("${songs(album.tracks.size)} · ${span(album.tracks.sumOf { it.durationMs })}", Modifier.padding(GUTTER, 16.dp), skin.muted, style = Type.small) }
        }
        if (selection.ids.isNotEmpty()) Box(Modifier.background(skin.raised).statusBarsPadding()) { SelectionBar(selection, album.tracks) }
        else Top(album, list, tall)
    }
}

/** The line above a song, and a dot beside those that are played most. */
private fun Modifier.marks(first: Boolean, loved: Boolean, skin: Skin) = drawBehind {
    drawRect(skin.line, Offset((if (first) GUTTER else GUTTER + 38.dp).toPx(), 0f), Size(size.width - (if (first) GUTTER * 2 else GUTTER * 2 + 38.dp).toPx(), 1.dp.toPx()))
    if (loved) drawCircle(skin.muted, 2.5.dp.toPx(), Offset(10.dp.toPx(), size.height / 2))
}.then(if (loved) Modifier.semantics { stateDescription = "One you play most" } else Modifier)

@Composable
private fun Head(album: Group, cover: Track, artist: String, catalog: Catalog, tall: Dp, list: LazyListState) {
    val skin = LocalSkin.current
    Box(Modifier.fillMaxWidth().clipToBounds()) {
        // The cover leaves more slowly than the songs.
        Cover(cover, Modifier.fillMaxWidth().height(tall).graphicsLayer { translationY = if (list.firstVisibleItemIndex == 0) list.firstVisibleItemScrollOffset * .4f else 0f }, RectangleShape, large = true)
        Box(Modifier.matchParentSize().drawWithCache {
            val fade = melting(skin.bg, tall.toPx())
            onDrawBehind { drawRect(fade) }
        })
        Column(Modifier.fillMaxWidth().padding(top = tall * .8f, bottom = 20.dp), horizontalAlignment = Alignment.CenterHorizontally) {
            Text(album.shownName(), Modifier.padding(horizontal = 28.dp).semantics { heading() }, skin.text, style = Type.title, textAlign = TextAlign.Center, maxLines = 3, overflow = TextOverflow.Ellipsis)
            val known = remember(catalog, artist) { catalog.find(Kind.Artist, artist) ?: album.artists.firstOrNull()?.let { catalog.find(Kind.Artist, it) } }
            Text(artist, (if (known == null) Modifier else Modifier.press("Go to artist") { Nav.open(known) }).padding(horizontal = 28.dp, vertical = 4.dp), skin.text, style = Type.text.copy(fontSize = 18.sp), textAlign = TextAlign.Center, maxLines = 2, overflow = TextOverflow.Ellipsis)
            val facts = remember(album) {
                listOfNotNull(album.tracks.map { it.genre }.filter { it.isNotBlank() }.groupingBy { it }.eachCount().maxByOrNull { it.value }?.key, album.tracks.firstNotNullOfOrNull { it.year }?.toString(),
                    if (album.tracks.all { it.path.substringAfterLast('.').lowercase() in LOSSLESS }) "Lossless" else null).joinToString(" · ")
            }
            if (facts.isNotEmpty()) Line(facts, Type.small, skin.muted, Modifier.padding(horizontal = 28.dp))
            Row(Modifier.padding(top = 16.dp), Arrangement.spacedBy(14.dp), Alignment.CenterVertically) {
                IconButton(Glyph.Shuffle, "Shuffle", ground = skin.raised, area = 50.dp) { Playback.play(album.tracks, shuffle = true, from = album.shownName()) }
                Row(Modifier.press { Playback.play(album.tracks, 0, shuffle = false, from = album.shownName()) }.widthIn(min = 172.dp).heightIn(min = 50.dp).clip(CircleShape).background(skin.text).padding(horizontal = 22.dp),
                    Arrangement.spacedBy(9.dp, Alignment.CenterHorizontally), Alignment.CenterVertically) {
                    Icon(Glyph.Play, skin.bg, 16.dp)
                    Text("Play", color = skin.bg, style = Type.name.copy(fontSize = 17.sp))
                }
                IconButton(Glyph.Add, "Add to playlist", ground = skin.raised, area = 50.dp) { Nav.collecting = album.tracks }
            }
        }
    }
}

/** The way back and the menu. They float on the cover and get a bar once it has left. */
@Composable
private fun Top(album: Group, list: LazyListState, tall: Dp) {
    val skin = LocalSkin.current
    val edge = with(LocalDensity.current) { (tall * .66f).toPx() }
    val left by remember(edge) { derivedStateOf { list.firstVisibleItemIndex > 0 || list.firstVisibleItemScrollOffset > edge } }
    val solid by animateFloatAsState(if (left) 1f else 0f, tween(180), label = "bar")
    val glass = skin.bg.copy(alpha = .55f)
    val rim = Modifier.border(1.dp, skin.text.copy(alpha = .16f), CircleShape)
    Row(Modifier.fillMaxWidth().drawBehind { drawRect(skin.bg, alpha = solid) }.statusBarsPadding().height(58.dp).padding(horizontal = 12.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
        IconButton(Glyph.Back, "Back", rim, area = 44.dp, ground = glass, onClick = Nav::back)
        Line(album.shownName(), Type.head, modifier = Modifier.weight(1f).graphicsLayer { alpha = solid }.then(if (left) Modifier else Modifier.clearAndSetSemantics { }))
        IconButton(Glyph.More, "More for ${album.shownName()}", rim, area = 44.dp, ground = glass) { menuFor(album) }
    }
}
