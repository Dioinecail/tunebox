package com.cptcrabhands.soulgem.ui

import android.app.Activity
import android.view.WindowManager
import androidx.activity.compose.BackHandler
import androidx.compose.animation.Crossfade
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.zIndex
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.media3.common.Player
import com.cptcrabhands.soulgem.data.Kind
import com.cptcrabhands.soulgem.data.Library
import com.cptcrabhands.soulgem.data.Lyrics
import com.cptcrabhands.soulgem.data.LyricsFinder
import com.cptcrabhands.soulgem.data.Settings
import com.cptcrabhands.soulgem.data.Track
import com.cptcrabhands.soulgem.data.clock
import com.cptcrabhands.soulgem.data.shownArtist
import com.cptcrabhands.soulgem.data.songs
import com.cptcrabhands.soulgem.play.Now
import com.cptcrabhands.soulgem.play.Playback
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import java.io.IOException
import kotlin.math.roundToInt

/** The playing position, for what is on screen. */
@Composable
private fun position(now: Now): androidx.compose.runtime.LongState {
    val position = remember { mutableLongStateOf(Playback.player.currentPosition) }
    LaunchedEffect(now.playing, now.current) { while (true) { position.longValue = Playback.player.currentPosition; delay(if (now.playing) 200 else 500) } }
    return position
}

@Composable
fun PlayerScreen() {
    val skin = LocalSkin.current
    val now by Playback.now.collectAsStateWithLifecycle()
    val track = currentTrack(now) ?: return Box(Modifier.fillMaxSize().background(skin.bg))
    val stage by Settings.stage.flow.collectAsStateWithLifecycle()
    var bare by rememberSaveable { mutableStateOf(false) }
    var pulled by remember { mutableFloatStateOf(0f) }
    val tint = tintOf(track)
    val awake by Settings.awake.flow.collectAsStateWithLifecycle()
    KeepAwake(awake && now.playing && (stage == "visual" || stage == "lyrics"))
    Box(Modifier.fillMaxSize().offset { IntOffset(0, pulled.roundToInt()) }.background(skin.bg)
        .background(Brush.verticalGradient(listOf(lerp(skin.bg, tint, .5f), lerp(skin.bg, tint, .12f), skin.bg)))
        // Nothing below should be touched through the player.
        .clickable(remember { MutableInteractionSource() }, null) { }) {
        val pull = Modifier.pointerInput(Unit) {
            detectVerticalDragGestures(onDragEnd = { if (pulled > size.height / 3f || pulled > 260) Nav.player = false; pulled = 0f }, onDragCancel = { pulled = 0f }) { change, by -> change.consume(); pulled = (pulled + by).coerceAtLeast(0f) }
        }
        BoxWithConstraints(Modifier.fillMaxSize().systemBarsPadding()) {
            if (maxWidth > maxHeight) Row(Modifier.fillMaxSize()) {
                Box(Modifier.weight(1f).fillMaxHeight().padding(14.dp)) { Stage(stage, track, now) { bare = true } }
                Column(Modifier.weight(1f).fillMaxHeight().then(pull), Arrangement.SpaceEvenly) { Head(track, now); Stages(stage); Controls(track, now) }
            } else Column(Modifier.fillMaxSize()) {
                Box(pull) { Head(track, now) }
                Stages(stage)
                Box(Modifier.weight(1f).fillMaxWidth()) { Stage(stage, track, now) { bare = true } }
                Controls(track, now)
            }
        }
        if (bare) Bare(track, now) { bare = false }
    }
}

@Composable
private fun KeepAwake(on: Boolean) {
    val window = (LocalContext.current as? Activity)?.window ?: return
    DisposableEffect(on) {
        if (on) window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        onDispose { window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON) }
    }
}

@Composable
private fun Head(track: Track, now: Now) {
    Row(Modifier.fillMaxWidth().height(54.dp).padding(horizontal = 6.dp), verticalAlignment = Alignment.CenterVertically) {
        IconButton(Glyph.Down, "Close the player") { Nav.player = false }
        Text("${now.cursor + 1} of ${now.entries.size}", Modifier.weight(1f), LocalSkin.current.muted, style = Type.digits, textAlign = TextAlign.Center)
        IconButton(Glyph.More, "More for ${track.title}") { menuFor(track, listOf(Triple(Glyph.Eq, "Equalizer") { Nav.open(Page.Equalizer) })) }
    }
}

private val stages = listOf("record" to "Cover", "visual" to "Visualizer", "lyrics" to "Lyrics", "queue" to "Queue")

@Composable
private fun Stages(stage: String) {
    val skin = LocalSkin.current
    val shown = if (stage == "cover") "record" else stage
    Row(Modifier.fillMaxWidth().padding(horizontal = GUTTER).clip(CircleShape).background(skin.text.copy(alpha = .08f)).padding(4.dp)) {
        for ((id, label) in stages) {
            val on = id == shown
            Box(Modifier.weight(1f).press { if (!on) Settings.stage.set(id) }.height(38.dp).clip(CircleShape).background(if (on) skin.text else Color.Transparent), Alignment.Center) {
                Text(label, color = if (on) skin.bg else skin.text, style = Type.label, maxLines = 1)
            }
        }
    }
}

@Composable
private fun Stage(stage: String, track: Track, now: Now, full: () -> Unit) {
    val visual by Settings.visual.flow.collectAsStateWithLifecycle()
    val inks by Settings.inks.flow.collectAsStateWithLifecycle()
    Crossfade(stage, Modifier.fillMaxSize(), label = "stage") { shown ->
        when (shown) {
            "visual" -> Box(Modifier.fillMaxSize().padding(vertical = 14.dp)) {
                Visualizer(visual, inks, track, now.playing, Modifier.fillMaxSize().press("Fill the screen", onClick = full))
                VisualButtons(Modifier.align(Alignment.BottomCenter), full)
            }
            "lyrics" -> LyricsStage(track, now)
            "queue" -> QueueStage(now)
            else -> BoxWithConstraints(Modifier.fillMaxSize().pointerInput(Unit) {
                var far = 0f
                detectHorizontalDragGestures({ far = 0f }, { if (far < -120) Playback.next() else if (far > 120) Playback.previous() }) { change, by -> change.consume(); far += by }
            }.padding(24.dp), Alignment.Center) {
                val side = minOf(maxWidth, maxHeight, 460.dp)
                val turn = Modifier.size(side).press(if (shown == "cover") "Show as a record" else "Show the square cover") { Settings.stage.set(if (shown == "cover") "record" else "cover") }
                if (shown == "cover") Cover(track, turn.shadow(24.dp, RoundedCornerShape(24.dp)), RoundedCornerShape(24.dp), large = true)
                else Record(track, now.playing, turn.shadow(24.dp, CircleShape), large = true)
            }
        }
    }
}

@Composable
private fun VisualButtons(modifier: Modifier, full: (() -> Unit)?) {
    val skin = LocalSkin.current
    val visual by Settings.visual.flow.collectAsStateWithLifecycle()
    val inks by Settings.inks.flow.collectAsStateWithLifecycle()
    val name = visuals.find { it.id == visual }?.name ?: visuals[0].name
    Row(modifier.padding(10.dp).clip(CircleShape).background(skin.bg.copy(alpha = .72f)).padding(horizontal = 6.dp), verticalAlignment = Alignment.CenterVertically) {
        WordButton(name, "Next visualizer") { Settings.visual.set(after(visuals.map { it.id }, visual)) }
        WordButton(inkSources.toMap()[inks] ?: "", "Next colors") { Settings.inks.set(after(inkSources.map { it.first }, inks)) }
        if (full != null) IconButton(Glyph.Expand, "Fill the screen", size = 17.dp, onClick = full)
    }
}
@Composable
private fun WordButton(text: String, label: String, onClick: () -> Unit) {
    Box(Modifier.press(label, onClick = onClick).height(46.dp).padding(horizontal = 12.dp), Alignment.Center) { Text(text, color = LocalSkin.current.text, style = Type.label) }
}

/** Only the visualizer. A tap shows its name and controls for a moment. */
@Composable
private fun Bare(track: Track, now: Now, close: () -> Unit) {
    val skin = LocalSkin.current
    val visual by Settings.visual.flow.collectAsStateWithLifecycle()
    val inks by Settings.inks.flow.collectAsStateWithLifecycle()
    var touched by remember { mutableLongStateOf(1L) }
    LaunchedEffect(touched, visual, inks) { if (touched > 0) { delay(3500); touched = 0 } }
    BackHandler(onBack = close)
    HideBars()
    Box(Modifier.fillMaxSize().background(skin.bg).pointerInput(Unit) { detectTapGestures(onDoubleTap = { close() }) { touched = if (touched > 0) 0 else System.nanoTime() } }) {
        Visualizer(visual, inks, track, now.playing, Modifier.fillMaxSize())
        if (touched > 0) Column(Modifier.align(Alignment.BottomCenter).padding(bottom = 26.dp), horizontalAlignment = Alignment.CenterHorizontally) {
            Line(track.title, Type.head)
            Line(track.shownArtist(), Type.small, skin.muted)
            Row(verticalAlignment = Alignment.CenterVertically) {
                VisualButtons(Modifier, null)
                IconButton(Glyph.Close, "Leave full screen", ground = skin.bg.copy(alpha = .72f), size = 17.dp, onClick = close)
            }
        }
    }
}

@Composable
private fun HideBars() {
    val window = (LocalContext.current as? Activity)?.window ?: return
    DisposableEffect(Unit) {
        val bars = androidx.core.view.WindowCompat.getInsetsController(window, window.decorView)
        bars.systemBarsBehavior = androidx.core.view.WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
        bars.hide(androidx.core.view.WindowInsetsCompat.Type.systemBars())
        onDispose { bars.show(androidx.core.view.WindowInsetsCompat.Type.systemBars()) }
    }
}

@Composable
private fun Controls(track: Track, now: Now) {
    val skin = LocalSkin.current
    val position by position(now)
    var seeking by remember { mutableStateOf<Float?>(null) }
    Column(Modifier.fillMaxWidth().padding(horizontal = 22.dp).padding(bottom = 14.dp, top = 6.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                MovingLine(track.title, Type.title)
                Line(track.shownArtist(), Type.text, skin.link, if (track.artist.isEmpty()) Modifier else Modifier.press("Go to artist") { Nav.open(Page.Songs(Kind.Artist, track.artist)) }.padding(vertical = 3.dp))
            }
            IconButton(Glyph.Add, "Add to playlist") { Nav.collecting = listOf(track) }
        }
        val length = track.durationMs.coerceAtLeast(1)
        val shown = seeking?.let { (it * length).toLong() } ?: position
        GlowBar(position / length.toFloat(), "Position", Modifier.padding(top = 4.dp), "${clock(shown)} of ${clock(length)}", done = { seeking = null; Playback.player.seekTo((it * length).toLong()) }) { seeking = it }
        Row(Modifier.fillMaxWidth(), Arrangement.SpaceBetween) {
            Text(clock(shown), color = skin.muted, style = Type.digits)
            Text(clock(length), color = skin.muted, style = Type.digits)
        }
        Row(Modifier.fillMaxWidth().padding(top = 4.dp), Arrangement.SpaceBetween, Alignment.CenterVertically) {
            IconButton(Glyph.Shuffle, "Shuffle", color = if (now.shuffle) skin.live else skin.muted, size = 21.dp, area = 50.dp, state = if (now.shuffle) "On" else "Off") { Playback.shuffle(!now.shuffle) }
            IconButton(Glyph.Prev, "Previous or restart", size = 24.dp, area = 56.dp, onClick = Playback::previous)
            IconButton(if (now.playing) Glyph.Pause else Glyph.Play, if (now.playing) "Pause" else "Play", color = if (now.playing) skin.onAccent else skin.bg, size = 26.dp, area = 72.dp,
                ground = if (now.playing) skin.accent else skin.text, shape = if (now.playing) RoundedCornerShape(24.dp) else CircleShape, onClick = Playback::toggle)
            IconButton(Glyph.Next, "Next", size = 24.dp, area = 56.dp, onClick = Playback::next)
            Box {
                val repeat = when (now.repeat) { Player.REPEAT_MODE_ONE -> "One"; Player.REPEAT_MODE_ALL -> "All"; else -> "Off" }
                IconButton(Glyph.Repeat, "Repeat", color = if (repeat != "Off") skin.live else skin.muted, size = 21.dp, area = 50.dp, state = repeat, onClick = Playback::cycleRepeat)
                if (repeat == "One") Box(Modifier.align(Alignment.TopEnd).padding(7.dp).size(15.dp).clip(CircleShape).background(skin.accent), Alignment.Center) {
                    Text("1", color = skin.onAccent, style = Type.small.copy(fontSize = androidx.compose.ui.unit.TextUnit(10f, androidx.compose.ui.unit.TextUnitType.Sp), lineHeight = androidx.compose.ui.unit.TextUnit(12f, androidx.compose.ui.unit.TextUnitType.Sp)))
                }
            }
        }
    }
}

@Composable
private fun QueueStage(now: Now) {
    val skin = LocalSkin.current
    val catalog by Library.catalog.collectAsStateWithLifecycle()
    // Shows a row being dragged before the player knows about it.
    var rows by remember(now.entries) { mutableStateOf(now.entries) }
    val list = rememberLazyListState((now.cursor - 1).coerceAtLeast(0))
    val latest = androidx.compose.runtime.rememberUpdatedState(now.entries)
    var held by remember { mutableStateOf<Any?>(null) }
    val reorder = remember(list) {
        Reorder(list, { from, to -> held = from; rows = rows.toMutableList().apply { val at = indexOfFirst { it.key == to }; add(at, removeAt(indexOfFirst { it.key == from })) } }) {
            val from = latest.value.indexOfFirst { it.key == held }
            val to = rows.indexOfFirst { it.key == held }
            if (from >= 0 && to >= 0 && from != to) Playback.move(from, to)
            held = null
        }
    }
    Column(Modifier.fillMaxSize().padding(top = 8.dp)) {
        Row(Modifier.fillMaxWidth().padding(start = GUTTER, end = 8.dp), verticalAlignment = Alignment.CenterVertically) {
            Text(songs(now.entries.size), Modifier.weight(1f), skin.muted, style = Type.small)
            TextButton({ Nav.collecting = now.entries.mapNotNull { catalog.byId[it.track] } }) { Text("Save as playlist", color = skin.link, style = Type.label) }
            TextButton({ Playback.clear(); Nav.player = false }) { Text("Clear", color = skin.link, style = Type.label) }
        }
        LazyColumn(Modifier.fillMaxSize(), list) {
            itemsIndexed(rows, { _, entry -> entry.key }, { _, _ -> "row" }) { _, entry ->
                val track = catalog.byId[entry.track] ?: return@itemsIndexed
                val current = entry == now.current
                val lifted = reorder.key == entry.key
                SongRow(track, Modifier.zIndex(if (lifted) 1f else 0f).graphicsLayer { translationY = reorder.shift(entry.key) }.background(if (lifted) skin.raised else Color.Transparent), current = current, playing = now.playing, tail = {
                    IconButton(Glyph.Close, "Remove ${track.title}", size = 14.dp, area = 42.dp, color = skin.muted) { Playback.remove(entry.key) }
                    Box(reorder.handle(entry.key).size(44.dp), Alignment.Center) { Icon(Glyph.Grip, skin.muted) }
                }) { if (current) Playback.toggle() else Playback.jump(entry.key) }
            }
        }
    }
}

private sealed interface Found {
    data object Looking : Found
    data object Offline : Found
    class Done(val lyrics: Lyrics?) : Found
}

@Composable
private fun LyricsStage(track: Track, now: Now) {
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
            val position by position(now)
            val at = if (lyrics.synced) lyrics.lines.indexOfLast { it.atMs!! <= position + 250 } else -1
            val above = with(LocalDensity.current) { 130.dp.roundToPx() }
            // Leave the page alone while the listener is scrolling through it.
            LaunchedEffect(at, lyrics) { if (at >= 0 && !list.isScrollInProgress) list.animateScrollToItem(at, -above) }
            LazyColumn(Modifier.fillMaxSize().padding(vertical = 10.dp), list, PaddingValues(26.dp, 16.dp, 26.dp, 60.dp)) {
                itemsIndexed(lyrics.lines) { i, line ->
                    val color = if (!lyrics.synced || i == at) skin.text else if (i < at) skin.text.copy(alpha = .38f) else skin.text.copy(alpha = .6f)
                    if (line.text.isEmpty()) Spacer(Modifier.height(18.dp))
                    else Text(line.text, (if (line.atMs != null) Modifier.clickable(remember { MutableInteractionSource() }, null) { Playback.player.seekTo(line.atMs) } else Modifier).fillMaxWidth().padding(vertical = if (lyrics.synced) 8.dp else 3.dp),
                        color, style = if (lyrics.synced) Type.title else Type.text)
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
