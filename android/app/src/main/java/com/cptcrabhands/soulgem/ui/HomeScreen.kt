package com.cptcrabhands.soulgem.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.cptcrabhands.soulgem.data.Group
import com.cptcrabhands.soulgem.data.Home
import com.cptcrabhands.soulgem.data.Library
import com.cptcrabhands.soulgem.data.Mix
import com.cptcrabhands.soulgem.data.Suggestion
import com.cptcrabhands.soulgem.data.fold
import com.cptcrabhands.soulgem.data.songs
import com.cptcrabhands.soulgem.data.suggest
import com.cptcrabhands.soulgem.play.Playback
import java.time.LocalDateTime
import java.time.format.TextStyle
import java.util.Locale
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

private fun heading(now: LocalDateTime) = now.dayOfWeek.getDisplayName(TextStyle.FULL, Locale.ENGLISH) + when (now.hour) {
    in 5..11 -> " morning"; in 12..16 -> " afternoon"; in 17..21 -> " evening"; else -> " night"
}

private fun idle(days: Int?) = when {
    days == null -> "Never played"
    days < 60 -> "${(days / 7.0).toInt()} weeks ago"
    days < 365 -> "${days / 30} months ago"
    days < 700 -> "Over a year ago"
    else -> "${days / 365} years ago"
}

/** The album's artist when its songs agree on one, so guests don't crowd it. */
fun Group.shownArtists() = tracks.map { it.albumArtist }.distinctBy { fold(it) }.singleOrNull()?.ifBlank { null } ?: when (artists.size) { 0 -> "Unknown artist"; 1 -> artists[0]; 2 -> artists.joinToString(" & "); else -> "Various artists" }

@Composable
fun HomeScreen() {
    val skin = LocalSkin.current
    val catalog by Library.catalog.collectAsStateWithLifecycle()
    val plays by Library.plays.collectAsStateWithLifecycle()
    val disliked by Library.disliked.collectAsStateWithLifecycle()
    val now by Playback.now.collectAsStateWithLifecycle()
    var spin by rememberSaveable { mutableIntStateOf(0) }
    val time = remember { LocalDateTime.now() }
    val home by produceState<Home?>(null, catalog, plays, disliked, spin) {
        value = withContext(Dispatchers.Default) { suggest(catalog, plays, Library.now(), time.toLocalDate().toEpochDay(), spin, disliked) }
    }
    val shown = home ?: return Box(Modifier.fillMaxSize())
    val gap = 12.dp
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(top = 10.dp, bottom = 26.dp), verticalArrangement = Arrangement.spacedBy(gap)) {
        item {
            Row(Modifier.padding(start = GUTTER, end = 8.dp), verticalAlignment = Alignment.Top) {
                Column(Modifier.weight(1f).padding(top = 8.dp)) {
                    Text(heading(time), color = skin.text, style = Type.hero)
                    Text("${songs(catalog.tracks.size)} to choose from." + if (shown.week > 0) " You’ve played ${shown.week} this week." else "",
                        Modifier.padding(top = 6.dp), skin.muted, style = Type.text)
                }
                IconButton(Glyph.Refresh, "Show different suggestions") { spin++ }
                IconButton(Glyph.Settings, "Settings") { Nav.open(Page.Settings) }
            }
        }
        shown.spotlight?.let { album -> item { Box(Modifier.padding(horizontal = GUTTER)) { Spotlight(album) } } }
        item {
            Column(Modifier.padding(horizontal = GUTTER).fillMaxWidth().widthIn(max = 520.dp).clip(RoundedCornerShape(24.dp)).background(skin.surface)
                .border(1.dp, skin.line, RoundedCornerShape(24.dp)).padding(16.dp), Arrangement.spacedBy(9.dp)) {
                Row(Modifier.fillMaxWidth().padding(bottom = 3.dp), Arrangement.SpaceBetween, Alignment.Bottom) {
                    Text("Speed dial", color = skin.text, style = Type.head)
                    Text(if (shown.personal) "What you play most" else "Learns as you listen", color = skin.muted, style = Type.small)
                }
                shown.speedDial.chunked(3).forEachIndexed { row, keys ->
                    Row(horizontalArrangement = Arrangement.spacedBy(9.dp)) {
                        keys.forEachIndexed { i, track ->
                            val current = now.current?.track == track.id
                            Box(Modifier.weight(1f).aspectRatio(1f).press("Play ${track.title}", onLong = { menuFor(track) }) {
                                if (current) Playback.toggle() else Playback.play(shown.speedDial, row * 3 + i, shuffle = false, from = "Speed dial")
                            }.clip(RoundedCornerShape(13.dp)).then(if (current) Modifier.border(2.5.dp, skin.accent, RoundedCornerShape(13.dp)) else Modifier)) {
                                Cover(track, Modifier.fillMaxSize().then(if (current) Modifier.padding(2.dp) else Modifier), RoundedCornerShape(12.dp))
                                Box(Modifier.align(Alignment.BottomStart).fillMaxWidth().background(Brush.verticalGradient(listOf(Color.Transparent, Color(0xE005070D)))).padding(8.dp, 20.dp, 8.dp, 7.dp)) {
                                    Line(track.title, Type.small, Color.White)
                                }
                            }
                        }
                        repeat(3 - keys.size) { Spacer(Modifier.weight(1f)) }
                    }
                }
            }
        }
        item {
            Row(Modifier.padding(horizontal = GUTTER).fillMaxWidth().press { Playback.play(catalog.tracks, shuffle = true, from = "All songs") }.clip(RoundedCornerShape(24.dp)).background(skin.accent).padding(20.dp, 18.dp),
                Arrangement.SpaceBetween, Alignment.CenterVertically) {
                Text("Shuffle everything", color = skin.onAccent, style = Type.head)
                Icon(Glyph.Shuffle, skin.onAccent, 28.dp)
            }
        }
        if (shown.mixes.isNotEmpty()) shelf("Mixes", "New ones every day") {
            items(shown.mixes, { it.key }) { MixCard(it, Modifier.width(200.dp)) }
        }
        if (shown.forgotten.isNotEmpty()) albums("Been a while", "Albums you haven’t had on lately", shown.forgotten)
        if (shown.recent.isNotEmpty()) albums("Recently played", null, shown.recent.map { Suggestion(it, -1) })
        if (shown.fresh.isNotEmpty()) albums("Just added", null, shown.fresh.map { Suggestion(it, -1) })
    }
}

private fun androidx.compose.foundation.lazy.LazyListScope.shelf(title: String, note: String?, content: androidx.compose.foundation.lazy.LazyListScope.() -> Unit) {
    item(title) {
        Column(Modifier.padding(top = 14.dp), Arrangement.spacedBy(12.dp)) {
            Heading(title, note)
            LazyRow(contentPadding = PaddingValues(horizontal = GUTTER), horizontalArrangement = Arrangement.spacedBy(14.dp), content = content)
        }
    }
}

private fun androidx.compose.foundation.lazy.LazyListScope.albums(title: String, note: String?, list: List<Suggestion>) = shelf(title, note) {
    items(list, { it.album.name }) { (album, days) ->
        Tile(album.shownName(), if (days == -1) album.shownArtists() else idle(days), album.cover, Modifier.width(142.dp), onLong = { menuFor(album) }) { Nav.open(album) }
    }
}
private operator fun Suggestion.component1() = album
private operator fun Suggestion.component2() = idleDays

/** The album of the day, with its record half out of the sleeve. */
@Composable
private fun Spotlight(album: Group) {
    val skin = LocalSkin.current
    val tint = tintOf(album.cover)
    val shape = RoundedCornerShape(24.dp)
    Box(Modifier.fillMaxWidth().height(250.dp).press("Open ${album.name}", onLong = { menuFor(album) }) { Nav.open(album) }.clip(shape)
        .background(Brush.radialGradient(listOf(lerp(skin.bg, tint, .74f), lerp(skin.bg, tint, .26f)), androidx.compose.ui.geometry.Offset.Zero, 1100f))) {
        Box(Modifier.padding(20.dp).size(136.dp)) {
            Record(album.cover, false, Modifier.fillMaxSize().graphicsLayer { translationX = size.width * .4f })
            Cover(album.cover, Modifier.fillMaxSize(), RoundedCornerShape(8.dp))
        }
        Row(Modifier.align(Alignment.BottomStart).padding(20.dp), Arrangement.spacedBy(12.dp), Alignment.Bottom) {
            Column(Modifier.weight(1f)) {
                Text("Pick of the day", color = skin.text.copy(alpha = .82f), style = Type.small)
                Line(album.shownName(), Type.title)
                Line(album.shownArtists(), Type.text, skin.text.copy(alpha = .82f))
            }
            IconButton(Glyph.Play, "Play ${album.name}", color = skin.bg, ground = skin.text, area = 54.dp, shape = CircleShape) { Playback.play(album.tracks, 0, shuffle = false, from = album.shownName()) }
        }
    }
}

@Composable
fun MixCard(mix: Mix, modifier: Modifier = Modifier) {
    val skin = LocalSkin.current
    Column(modifier.press("Play ${mix.name}", onLong = { Nav.menu = Subject(mix.name, songs(mix.tracks.size), mix.tracks) }) { Playback.play(mix.tracks, 0, shuffle = false, from = mix.name) }) {
        Box {
            Collage(mix.covers, Modifier.fillMaxWidth().aspectRatio(1.6f))
            Box(Modifier.align(Alignment.BottomEnd).padding(10.dp).size(40.dp).clip(CircleShape).background(skin.accent), Alignment.Center) { Icon(Glyph.Play, skin.onAccent, 16.dp) }
        }
        Line(mix.name, Type.name, modifier = Modifier.padding(top = 9.dp))
        Line(mix.detail, Type.small, skin.muted)
    }
}
