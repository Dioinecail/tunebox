package com.cptcrabhands.soulgem.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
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
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.cptcrabhands.soulgem.data.Kind
import com.cptcrabhands.soulgem.data.Library
import com.cptcrabhands.soulgem.data.Period
import com.cptcrabhands.soulgem.data.Stats
import com.cptcrabhands.soulgem.data.Track
import com.cptcrabhands.soulgem.data.shownArtist
import com.cptcrabhands.soulgem.data.span
import com.cptcrabhands.soulgem.data.stats
import com.cptcrabhands.soulgem.play.Playback
import java.time.Instant
import java.time.ZoneId
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

private fun times(count: Int) = if (count == 1) "1 play" else "%,d plays".format(count)

/** What the listener plays, counted on this phone. */
@Composable
fun ProfileScreen() {
    val skin = LocalSkin.current
    val catalog by Library.catalog.collectAsStateWithLifecycle()
    val plays by Library.plays.collectAsStateWithLifecycle()
    var period by rememberSaveable { mutableStateOf(Period.Month) }
    val made by produceState<Stats?>(null, catalog, plays, period) { value = withContext(Dispatchers.Default) { stats(catalog, plays, period, Instant.now(), ZoneId.systemDefault()) } }
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(top = 10.dp, bottom = 26.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        item {
            Row(Modifier.padding(start = GUTTER, end = 8.dp)) {
                Text("Your listening", Modifier.weight(1f).padding(top = 8.dp), skin.text, style = Type.hero)
                IconButton(Glyph.Settings, "Settings") { Nav.open(Page.Settings) }
            }
        }
        item { Choices(Period.entries.map { it to it.label }, period) { period = it } }
        val stats = made ?: return@LazyColumn
        if (stats.plays == 0) {
            item { Empty(Glyph.Clock, "Nothing played yet", "A song counts once you have heard half of it or 30 seconds. Everything is counted on this phone and stays here.") }
            return@LazyColumn
        }
        item {
            Column(Modifier.padding(horizontal = GUTTER), Arrangement.spacedBy(12.dp)) {
                Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    Fact("%,d".format(stats.plays), if (stats.plays == 1) "play" else "plays", Glyph.Play, Modifier.weight(1f))
                    Fact(span(stats.listenedMs), "of music", Glyph.Clock, Modifier.weight(1f))
                }
                Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    Fact(if (stats.streak == 1) "1 day" else "${stats.streak} days", "in a row, best ${stats.bestStreak}", Glyph.Flame, Modifier.weight(1f))
                    Fact("${stats.explored * 100 / stats.library.coerceAtLeast(1)}%", "of your songs heard", Glyph.Library, Modifier.weight(1f))
                }
            }
        }
        item { Hours(stats.hours) }
        fun top(title: String, content: @Composable () -> Unit) = item(title) { Column(Modifier.padding(top = 12.dp)) { Heading(title, modifier = Modifier.padding(bottom = 6.dp)); content() } }
        top("Top songs") { stats.songs.take(5).forEachIndexed { i, (track, count) -> Ranked(i, track.title, "${track.shownArtist()} · ${times(count)}", track) { Playback.play(stats.songs.map { it.first }.filter { !it.missing }, stats.songs.map { it.first }.filter { !it.missing }.indexOf(track).coerceAtLeast(0), shuffle = false, from = "Top songs") } } }
        if (stats.artists.isNotEmpty()) top("Top artists") { stats.artists.take(5).forEachIndexed { i, (name, count) -> Ranked(i, name, times(count), catalog.find(Kind.Artist, name)?.cover, true) { Nav.open(Page.Songs(Kind.Artist, name)) } } }
        if (stats.albums.isNotEmpty()) top("Top albums") { stats.albums.take(5).forEachIndexed { i, (album, count) -> Ranked(i, album.shownName(), "${album.shownArtists()} · ${times(count)}", album.cover) { Nav.open(album) } } }
        if (stats.genres.isNotEmpty()) top("Genres") {
            val most = stats.genres.first().second.toFloat()
            for ((name, count) in stats.genres.take(6)) Column(Modifier.padding(horizontal = GUTTER, vertical = 7.dp), Arrangement.spacedBy(6.dp)) {
                Row { Line(name, Type.label, modifier = Modifier.weight(1f)); Text(times(count), color = skin.muted, style = Type.small) }
                Box(Modifier.fillMaxWidth(count / most).height(7.dp).clip(CircleShape).background(skin.primary))
            }
        }
    }
}

@Composable
private fun Fact(value: String, label: String, glyph: Glyph, modifier: Modifier) {
    val skin = LocalSkin.current
    Column(modifier.clip(RoundedCornerShape(22.dp)).background(skin.surface).padding(16.dp).semantics(true) { }, Arrangement.spacedBy(3.dp)) {
        Icon(glyph, skin.live, 18.dp, Modifier.padding(bottom = 6.dp))
        Line(value, Type.title)
        Line(label, Type.small, skin.muted)
    }
}

@Composable
private fun Hours(hours: IntArray) {
    val skin = LocalSkin.current
    val best = hours.indices.maxByOrNull { hours[it] } ?: 0
    fun name(hour: Int) = "%d:00".format(hour)
    Column(Modifier.padding(horizontal = GUTTER).clip(RoundedCornerShape(22.dp)).background(skin.surface).padding(16.dp), Arrangement.spacedBy(12.dp)) {
        Row(Modifier.fillMaxWidth(), Arrangement.SpaceBetween, Alignment.Bottom) {
            Text("Time of day", color = skin.text, style = Type.head)
            Text("Mostly around ${name(best)}", color = skin.muted, style = Type.small)
        }
        Canvas(Modifier.fillMaxWidth().height(92.dp).semantics { contentDescription = "Plays by hour: " + hours.indices.filter { hours[it] > 0 }.joinToString { "${name(it)} ${hours[it]}" } }) {
            val column = size.width / 24
            for (i in 0 until 24) {
                val tall = (size.height * hours[i] / hours[best].coerceAtLeast(1)).coerceAtLeast(3.dp.toPx())
                drawRoundRect(if (hours[i] == 0) skin.line else if (i == best) skin.accent else skin.primary, Offset(i * column + column * .14f, size.height - tall), Size(column * .72f, tall), CornerRadius(4.dp.toPx()))
            }
        }
        Row(Modifier.fillMaxWidth(), Arrangement.SpaceBetween) { for (hour in listOf(0, 6, 12, 18, 23)) Text(name(hour), color = skin.muted, style = Type.small) }
    }
}

@Composable
private fun Ranked(place: Int, name: String, detail: String, cover: Track?, round: Boolean = false, open: () -> Unit) {
    val skin = LocalSkin.current
    Row(Modifier.fillMaxWidth().press(onClick = open).heightIn(min = 62.dp).padding(horizontal = GUTTER), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
        Text("${place + 1}", Modifier.width(20.dp), if (place == 0) skin.live else skin.muted, style = Type.head)
        Cover(cover, Modifier.size(46.dp), if (round) CircleShape else RoundedCornerShape(10.dp))
        Column(Modifier.weight(1f)) { Line(name, Type.name); Line(detail, Type.small, skin.muted) }
    }
}
