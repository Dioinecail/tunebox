package com.cptcrabhands.soulgem.ui

import androidx.compose.animation.core.Animatable
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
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
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.LongState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.zIndex
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.cptcrabhands.soulgem.data.Kin
import com.cptcrabhands.soulgem.data.Library
import com.cptcrabhands.soulgem.data.Lyrics
import com.cptcrabhands.soulgem.data.LyricsFinder
import com.cptcrabhands.soulgem.data.Settings
import com.cptcrabhands.soulgem.data.Track
import com.cptcrabhands.soulgem.data.clock
import com.cptcrabhands.soulgem.data.offers
import com.cptcrabhands.soulgem.data.shownArtist
import com.cptcrabhands.soulgem.data.songs
import com.cptcrabhands.soulgem.play.Now
import com.cptcrabhands.soulgem.play.Playback
import com.cptcrabhands.soulgem.play.QueueEntry
import java.io.IOException
import kotlin.math.abs
import kotlin.random.Random
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** Where the search for a song's lyrics stands. */
private sealed interface Found {
    data object Looking : Found
    data object Offline : Found
    class Done(val lyrics: Lyrics?) : Found
}

/** The lyrics, from the song file, a saved copy or online. */
@Composable
fun Words(track: Track, playing: LongState) {
    val skin = LocalSkin.current
    val context = LocalContext.current
    val online by Settings.lyricsOnline.flow.collectAsStateWithLifecycle()
    val revision by LyricsFinder.revision.collectAsStateWithLifecycle()
    val scope = rememberCoroutineScope()
    var editing by remember(track.id) { mutableStateOf(false) }
    val found by produceState<Found>(Found.Looking, track.id, online, revision) {
        value = Found.Looking
        value = try { Found.Done(LyricsFinder.find(context, track, online)) } catch (_: IOException) { Found.Offline }
    }
    val lyrics = (found as? Found.Done)?.lyrics
    if (editing) {
        var text by remember { mutableStateOf(lyrics?.text.orEmpty()) }
        AlertDialog({ editing = false }, title = { Text("Lyrics") }, containerColor = skin.surface,
            text = { OutlinedTextField(text, { text = it }, Modifier.fillMaxWidth().height(320.dp), placeholder = { Text("Write or paste the words here. Lines like [01:23.40] follow the song.") }) },
            confirmButton = { TextButton({ editing = false; scope.launch { LyricsFinder.choose(track.id, text) } }) { Text("Save") } }, dismissButton = { TextButton({ editing = false }) { Text("Cancel") } })
    }
    when {
        found is Found.Looking -> Box(Modifier.fillMaxSize(), Alignment.Center) { CircularProgressIndicator(Modifier.size(28.dp), skin.muted, 2.dp) }
        lyrics == null || lyrics.instrumental -> Box(Modifier.fillMaxSize(), Alignment.Center) {
            Empty(Glyph.Lyrics, if (lyrics != null) "Instrumental" else "No lyrics yet", when {
                lyrics != null -> "This song has no words."
                found is Found.Offline -> "Looking online needs an internet connection."
                online -> "Nothing was found inside the song or on LRCLIB."
                else -> "There are none in the song file. Looking online is turned off in Settings."
            }) { TextButton({ editing = true }) { Text("Write or paste them", color = skin.link) } }
        }
        else -> {
            val list = rememberLazyListState()
            val at by remember(lyrics) { derivedStateOf { if (lyrics.synced) lyrics.lines.indexOfLast { it.atMs!! <= playing.longValue + 250 } else -1 } }
            val above = with(LocalDensity.current) { 96.dp.roundToPx() }
            // Leave the page alone while the listener is scrolling through it.
            LaunchedEffect(at, lyrics) { if (at >= 0 && !list.isScrollInProgress) list.animateScrollToItem(at, -above) }
            LazyColumn(Modifier.fillMaxSize(), list, PaddingValues(28.dp, 14.dp, 28.dp, 90.dp)) {
                itemsIndexed(lyrics.lines) { i, line ->
                    val color = if (!lyrics.synced || i == at) skin.text else skin.text.copy(alpha = .46f)
                    if (line.text.isEmpty()) { if (lyrics.synced) Icon(Glyph.Music, color, 22.dp, Modifier.padding(vertical = 14.dp)) else Spacer(Modifier.height(18.dp)) }
                    else Text(line.text, (if (line.atMs != null) Modifier.clickable(remember { MutableInteractionSource() }, null) { Playback.player.seekTo(line.atMs) } else Modifier).fillMaxWidth().padding(vertical = if (lyrics.synced) 13.dp else 3.dp),
                        color, style = if (lyrics.synced) Type.title.copy(fontSize = 26.sp, lineHeight = 31.sp) else Type.text)
                }
                item {
                    Row(Modifier.fillMaxWidth().padding(top = 20.dp), Arrangement.SpaceBetween, Alignment.CenterVertically) {
                        Text(lyrics.origin, color = skin.muted, style = Type.small)
                        TextButton({ editing = true }) { Text("Edit", color = skin.link, style = Type.label) }
                    }
                }
            }
        }
    }
}

/** The queue under the name of what it was started from, and songs that would go with it. */
@Composable
fun Queue(now: Now) {
    val skin = LocalSkin.current
    val catalog by Library.catalog.collectAsStateWithLifecycle()
    // Shows a row being dragged before the player knows about it.
    var rows by remember { mutableStateOf(now.entries) }
    LaunchedEffect(now.entries) { rows = now.entries }
    val list = rememberLazyListState((now.cursor - 1).coerceAtLeast(0))
    val latest = rememberUpdatedState(now.entries)
    var held by remember { mutableStateOf<Any?>(null) }
    val moving = rememberCoroutineScope()
    val reorder = remember(list) {
        Reorder(list, moving, { from, to -> held = from; rows = rows.toMutableList().apply { val at = indexOfFirst { it.key == to }; add(at, removeAt(indexOfFirst { it.key == from })) } }) {
            val from = latest.value.indexOfFirst { it.key == held }
            val to = rows.indexOfFirst { it.key == held }
            if (from >= 0 && to >= 0 && from != to) Playback.move(from, to)
            held = null
        }
    }
    fun remove(entry: QueueEntry) {
        if (now.entries.size == 1) Nav.player = false
        Playback.remove(entry.key)
    }
    // They are chosen once, so they don't move while some are taken into the queue.
    val seeds = remember { now.entries.mapNotNull { catalog.byId[it.track] } }
    val disliked by Library.disliked.collectAsStateWithLifecycle()
    val all by produceState(emptyMap<Kin, List<Track>>(), catalog, disliked) {
        val plays = Library.plays.value
        val lists = Library.playlists.value
        value = withContext(Dispatchers.Default) {
            val liked = catalog.tracks.filter { it.id !in disliked }
            Kin.entries.associateWith { offers(it, seeds, liked, plays, lists, Random(seeds.size)) }.filterValues { it.isNotEmpty() }
        }
    }
    var kin by rememberSaveable { mutableStateOf(Kin.Similar) }
    val queued = remember(now.entries) { now.entries.map { it.track }.toSet() }
    val more = all[if (kin in all) kin else all.keys.firstOrNull()].orEmpty().filter { it.id !in queued }.take(12)
    Column(Modifier.fillMaxSize()) {
        Row(Modifier.fillMaxWidth().padding(start = GUTTER, end = 8.dp, top = 4.dp, bottom = 6.dp), verticalAlignment = Alignment.CenterVertically) {
            Line(now.name.ifEmpty { "Up next" }, Type.title, modifier = Modifier.weight(1f))
            TextButton({ Playback.clear(); Nav.player = false }) { Text("Clear", color = skin.muted, style = Type.label) }
            IconButton(Glyph.Save, "Save the queue as a playlist", size = 23.dp) { Nav.collecting = now.entries.mapNotNull { catalog.byId[it.track] } }
        }
        LazyColumn(Modifier.fillMaxSize(), list, PaddingValues(bottom = 40.dp)) {
            itemsIndexed(rows, { _, entry -> entry.key }, { _, _ -> "row" }) { _, entry ->
                val track = catalog.byId[entry.track] ?: return@itemsIndexed
                val current = entry == now.current
                val lifted = reorder.key == entry.key
                val ground = if (lifted) skin.raised else if (current) skin.text.copy(alpha = .1f) else Color.Transparent
                SongRow(track, Modifier.zIndex(if (lifted) 1f else 0f).graphicsLayer { translationY = reorder.shift(entry.key) }.swipedAway(entry.key) { remove(entry) }.background(ground),
                    current = current, playing = now.playing, detail = "${track.shownArtist()} · ${clock(track.durationMs)}", time = false, longLabel = "More",
                    onLong = { menuFor(track, listOf(Triple(Glyph.Close, "Remove from the queue") { remove(entry) })) },
                    tail = { Box(reorder.handle(entry.key).size(54.dp).semantics { contentDescription = "Drag to move ${track.title}" }, Alignment.Center) { Icon(Glyph.Grip, skin.muted) } },
                ) { if (current) Playback.toggle() else Playback.jump(entry.key) }
            }
            if (all.isNotEmpty()) item("kinds") {
                Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(horizontal = GUTTER, vertical = 14.dp), Arrangement.spacedBy(9.dp)) {
                    for (each in all.keys) {
                        val on = each == kin || kin !in all && each == all.keys.first()
                        Box(Modifier.press { kin = each }.heightIn(min = 40.dp).clip(RoundedCornerShape(10.dp)).background(if (on) skin.text else skin.text.copy(alpha = .12f)).padding(horizontal = 14.dp).semantics { selected = on }, Alignment.Center) {
                            Text(each.label, color = if (on) skin.bg else skin.text, style = Type.name)
                        }
                    }
                }
            }
            items(more, { "more${it.id}" }, { "more" }) { track ->
                SongRow(track, detail = "${track.shownArtist()} · ${clock(track.durationMs)}", time = false, longLabel = "More", onLong = { menuFor(track) },
                    tail = { IconButton(Glyph.Add, "Add ${track.title} to the queue", color = skin.muted, area = 54.dp) { Playback.add(listOf(track), next = false) } }) { Playback.playNow(track) }
            }
        }
    }
}

/** Runs [gone] once a row was swiped far enough to either side. */
@Composable
private fun Modifier.swipedAway(key: Any, gone: () -> Unit): Modifier {
    val aside = remember(key) { Animatable(0f) }
    val scope = rememberCoroutineScope()
    val away by rememberUpdatedState(gone)
    return graphicsLayer { translationX = aside.value; alpha = 1 - (abs(aside.value) / size.width).coerceIn(0f, 1f) }.pointerInput(key) {
        detectHorizontalDragGestures({ }, {
            scope.launch {
                if (abs(aside.value) < size.width * .35f) { aside.animateTo(0f); return@launch }
                aside.animateTo(if (aside.value > 0) size.width.toFloat() else -size.width.toFloat())
                away()
            }
        }, { scope.launch { aside.animateTo(0f) } }) { change, by -> change.consume(); scope.launch { aside.snapTo(aside.value + by) } }
    }
}
