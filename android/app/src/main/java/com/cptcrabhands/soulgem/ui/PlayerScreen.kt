package com.cptcrabhands.soulgem.ui

import android.app.Activity
import android.view.WindowManager
import androidx.activity.compose.BackHandler
import androidx.compose.animation.Crossfade
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.draggable
import androidx.compose.foundation.gestures.rememberDraggableState
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.systemBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.LongState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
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
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.isSpecified
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.media3.common.Player
import com.cptcrabhands.soulgem.data.Kind
import com.cptcrabhands.soulgem.data.Library
import com.cptcrabhands.soulgem.data.Lyrics
import com.cptcrabhands.soulgem.data.Settings
import com.cptcrabhands.soulgem.data.Track
import com.cptcrabhands.soulgem.data.clock
import com.cptcrabhands.soulgem.data.shownArtist
import com.cptcrabhands.soulgem.play.Now
import com.cptcrabhands.soulgem.play.Playback
import kotlin.math.roundToInt
import kotlinx.coroutines.delay

/** Everything about the song that plays. [rise] is how far it has come up from the bar. */
@Composable
fun PlayerScreen(rise: Rise) {
    val theme = LocalSkin.current
    val now by Playback.now.collectAsStateWithLifecycle()
    val track = currentTrack(now) ?: return
    // The last color stays until the next cover's is known.
    val tone by produceState(Covers.toneReady(track), track) { value = Covers.tone(track) }
    val skin = remember(theme, tone) { tone?.takeIf { it.isSpecified }?.let { theme.on(it) } ?: theme }
    CompositionLocalProvider(LocalSkin provides skin) { Player(track, now, rise) }
}

/** What the sheet at the foot holds. */
private enum class Holds { Lyrics, Queue }

private val TITLE_ON_COVER = 84.dp
private val HEADER = 68.dp

@Composable
private fun Player(track: Track, now: Now, rise: Rise) {
    val skin = LocalSkin.current
    val view by Settings.view.flow.collectAsStateWithLifecycle()
    var bare by rememberSaveable { mutableStateOf(false) }
    var holds by rememberSaveable { mutableStateOf(Holds.Queue) }
    val scope = rememberCoroutineScope()
    val pull = remember { Pull(scope) }
    val raised by remember { derivedStateOf { pull.at.value > .02f } }
    val high by remember { derivedStateOf { pull.at.value > 1.45f } }
    LaunchedEffect(raised) { if (!raised) holds = Holds.Queue }
    val awake by Settings.awake.flow.collectAsStateWithLifecycle()
    KeepAwake(awake && now.playing && (view == "visual" || raised && holds == Holds.Lyrics))
    val ground by animateColorAsState(skin.bg, tween(420), label = "ground")
    val wide = LocalConfiguration.current.run { screenWidthDp > screenHeightDp }
    fun show(what: Holds) {
        holds = what
        pull.go(if (what == Holds.Lyrics && !wide) 1f else 2f)
    }
    BackHandler { if (raised) pull.go(0f) else Nav.player = false }
    BoxWithConstraints(Modifier.fillMaxSize()
        // Nothing below should be touched through the player.
        .clickable(remember { MutableInteractionSource() }, null) { }
        .draggable(rememberDraggableState { by -> if (pull.at.value == 0f && (by > 0 || rise.at.value < 1f)) rise.drag(by) else pull.drag(by) }, Orientation.Vertical,
            onDragStopped = { speed -> if (rise.at.value < 1f) rise.settle(speed) else pull.settle(speed) })
        .drawBehind { drawRect(Brush.verticalGradient(0f to ground, .66f to ground, 1f to if (skin.light || wide) ground else lerp(ground, Color.Black, .45f))) }) {
        val edges = WindowInsets.systemBars.asPaddingValues()
        val top = edges.calculateTopPadding()
        // A phone on its side has little height, so everything gets closer.
        val tight = wide && maxHeight < 400.dp
        val least = (if (tight) 28.dp else 64.dp) + edges.calculateBottomPadding()
        with(LocalDensity.current) {
            // The stops stay apart in a window that is hardly taller than the bar.
            val most = maxOf(maxHeight - top - HEADER, least + 80.dp)
            pull.stops = listOf(least, minOf(maxHeight * .44f, maxHeight - top - 300.dp).coerceIn(least + 40.dp, most - 40.dp), most).map { it.toPx() }
            pull.middle = !wide && holds == Holds.Lyrics
        }
        Layout(content = {
            Box(Modifier.graphicsLayer { if (wide) alpha = 1 - pull.at.value.coerceAtMost(1f) }) { Art(view, track, now, wide) { bare = true } }
            Info(track, now, pull, Modifier.graphicsLayer { alpha = (1 - (pull.at.value - 1) * 2.4f).coerceIn(0f, 1f) }, holds == Holds.Lyrics && raised, tight, maxHeight > 300.dp || !wide) { show(Holds.Lyrics) }
            Foot(track, now, pull, holds, raised, tight) { show(Holds.Queue) }
        }) { (art, info, foot), limits ->
            val across = limits.maxWidth
            val down = limits.maxHeight
            val sheet = pull.height.roundToInt()
            val side = if (wide) across * 46 / 100 else 0
            val about = info.measure(Constraints(across - side, across - side))
            val bar = (top + 56.dp).roundToPx()
            val from = if (wide) bar + (down - sheet - bar - about.height) / 2 else down - sheet - about.height
            val picture = art.measure(if (wide) Constraints.fixed(side, down) else Constraints.fixed(across, (from + TITLE_ON_COVER.roundToPx()).coerceAtLeast(1)))
            val lines = foot.measure(Constraints.fixed(across, sheet))
            layout(across, down) {
                if (picture.height > 1) picture.place(0, 0)
                if (pull.at.value < 1.42f) about.place(side, from)
                lines.place(0, down - sheet)
            }
        }
        if (high) SmallHead(track, now, pull) else TopRow(track, view, pull)
    }
    if (bare) Bare(track, now) { bare = false }
}

/** The way out, what is shown above the buttons, and the menu. */
@Composable
private fun TopRow(track: Track, view: String, pull: Pull) {
    val skin = LocalSkin.current
    val glass = skin.bg.copy(alpha = .5f)
    Box(Modifier.fillMaxWidth().graphicsLayer { alpha = (1 - (pull.at.value - 1) * 2.4f).coerceIn(0f, 1f) }.statusBarsPadding().height(56.dp).padding(horizontal = 12.dp)) {
        IconButton(Glyph.Down, "Close the player", Modifier.align(Alignment.CenterStart), area = 44.dp, ground = glass) { Nav.player = false }
        Row(Modifier.align(Alignment.Center).clip(CircleShape).background(glass).padding(3.dp)) {
            for ((id, label, glyph) in listOf(Triple("cover", "Cover", Glyph.Album), Triple("visual", "Visualizer", Glyph.Wave))) {
                val on = (id == "visual") == (view == "visual")
                Box(Modifier.press(label) { if (!on) Settings.view.set(id) }.size(52.dp, 38.dp).clip(CircleShape).background(if (on) skin.text.copy(alpha = .2f) else Color.Transparent).semantics { contentDescription = label; selected = on }, Alignment.Center) {
                    Icon(glyph, if (on) skin.text else skin.muted, 19.dp)
                }
            }
        }
        IconButton(Glyph.More, "More for ${track.title}", Modifier.align(Alignment.CenterEnd), area = 44.dp, ground = glass) { menuFor(track, listOf(Triple(Glyph.Eq, "Equalizer") { Nav.open(Page.Equalizer) })) }
    }
}

/** What is left of the player above a sheet that fills the screen. */
@Composable
private fun SmallHead(track: Track, now: Now, pull: Pull) {
    val skin = LocalSkin.current
    Row(Modifier.fillMaxWidth().graphicsLayer { alpha = ((pull.at.value - 1.45f) * 2.4f).coerceIn(0f, 1f) }.clickable(remember { MutableInteractionSource() }, null, onClickLabel = "Back to the player") { pull.go(0f) }
        .statusBarsPadding().height(HEADER).padding(start = GUTTER, end = 10.dp), Arrangement.spacedBy(14.dp), Alignment.CenterVertically) {
        Cover(track, Modifier.size(50.dp), RoundedCornerShape(8.dp))
        Column(Modifier.weight(1f)) {
            Line(track.title, Type.name)
            Line(track.shownArtist(), Type.label, skin.muted)
        }
        IconButton(if (now.playing) Glyph.Pause else Glyph.Play, if (now.playing) "Pause" else "Play", size = 23.dp, area = 50.dp, onClick = Playback::toggle)
    }
}

/** The cover from edge to edge, running out into its own color, or what replaces it. */
@Composable
private fun Art(view: String, track: Track, now: Now, wide: Boolean, full: () -> Unit) {
    val skin = LocalSkin.current
    val visual by Settings.visual.flow.collectAsStateWithLifecycle()
    val inks by Settings.inks.flow.collectAsStateWithLifecycle()
    val ground by animateColorAsState(skin.bg, tween(420), label = "fade")
    Crossfade(view, Modifier.fillMaxSize().pointerInput(Unit) {
        var far = 0f
        detectHorizontalDragGestures({ far = 0f }, { if (far < -120) Playback.next() else if (far > 120) Playback.previous() }) { change, by -> change.consume(); far += by }
    }, label = "view") { shown ->
        val melt = Modifier.fillMaxSize().drawWithContent {
            drawContent()
            if (wide) drawRect(Brush.horizontalGradient(.55f to ground.copy(alpha = 0f), .8f to ground.copy(alpha = .6f), 1f to ground)) else drawRect(melting(ground, size.height))
        }
        when (shown) {
            "visual" -> BoxWithConstraints(Modifier.fillMaxSize()) {
                val night = remember(skin) { skin.night() }
                CompositionLocalProvider(LocalSkin provides night) { Visualizer(visual, inks, track, now.playing, melt.background(night.bg).press("Fill the screen", onClick = full)) }
                // Below a tall sheet there is no room for them.
                if (maxHeight > 270.dp) VisualButtons(Glyph.Expand, "Fill the screen", Modifier.align(Alignment.BottomCenter).padding(bottom = if (wide) 40.dp else TITLE_ON_COVER + 14.dp), full)
            }
            "record" -> BoxWithConstraints(Modifier.fillMaxSize().statusBarsPadding().padding(top = 62.dp, bottom = TITLE_ON_COVER + 8.dp), Alignment.Center) {
                val side = minOf(maxWidth - 40.dp, maxHeight, 460.dp)
                if (side > 60.dp) Record(track, now.playing, Modifier.size(side).press("Show the cover") { Settings.view.set("cover") }.shadow(24.dp, CircleShape), large = true)
            }
            else -> Crossfade(track, melt.clickable(remember { MutableInteractionSource() }, null, onClickLabel = "Show as a record") { Settings.view.set("record") }, tween(420), label = "cover") { Cover(it, Modifier.fillMaxSize(), RectangleShape, large = true) }
        }
    }
}

/** The song's name, what can be done with it, and the buttons that play it. */
@Composable
private fun Info(track: Track, now: Now, pull: Pull, modifier: Modifier, words: Boolean, tight: Boolean, pills: Boolean, showWords: () -> Unit) {
    val skin = LocalSkin.current
    val edge = Modifier.padding(horizontal = 22.dp)
    val position by position(now)
    var seeking by remember { mutableStateOf<Float?>(null) }
    Column(modifier) {
        Row((if (track.album.isEmpty()) Modifier else Modifier.press("Go to album") { Nav.open(Page.Songs(Kind.Album, track.album)) }).then(edge), Arrangement.spacedBy(6.dp), Alignment.CenterVertically) {
            MovingLine(track.title, if (tight) Type.title else Type.title.copy(fontSize = 27.sp, lineHeight = 33.sp), modifier = Modifier.weight(1f, fill = false))
            if (track.album.isNotEmpty()) Icon(Glyph.Right, skin.muted, 22.dp)
        }
        Line(track.shownArtist(), Type.text.copy(fontSize = 18.sp, lineHeight = 24.sp), skin.muted, (if (track.artist.isEmpty()) Modifier else Modifier.press("Go to artist") { Nav.open(Page.Songs(Kind.Artist, track.artist)) }).then(edge).padding(vertical = 2.dp))
        // They make room for the sheet.
        if (pills) Box(Modifier.layout { row, limits ->
            val left = 1 - pull.at.value.coerceAtMost(1f)
            row.measure(limits).let { layout(it.width, (it.height * left).roundToInt()) { if (left > .4f) it.placeWithLayer(0, 0) { alpha = (left - .4f) / .6f } } }
        }) { Pills(track, words, tight, showWords) }
        val length = track.durationMs.coerceAtLeast(1)
        val shown = seeking?.let { (it * length).toLong() } ?: position
        GlowBar(position / length.toFloat(), "Position", edge.padding(top = 4.dp), "${clock(shown)} of ${clock(length)}", done = { seeking = null; Playback.player.seekTo((it * length).toLong()) }) { seeking = it }
        Row(Modifier.fillMaxWidth().then(edge), Arrangement.SpaceBetween) {
            Text(clock(shown), color = skin.muted, style = Type.digits)
            Text(clock(length), color = skin.muted, style = Type.digits)
        }
        Row(Modifier.fillMaxWidth().padding(start = 10.dp, end = 10.dp, top = if (tight) 0.dp else 2.dp, bottom = if (tight) 2.dp else 8.dp), Arrangement.SpaceBetween, Alignment.CenterVertically) {
            IconButton(Glyph.Shuffle, "Shuffle", color = if (now.shuffle) skin.live else skin.text, size = 22.dp, area = 50.dp, state = if (now.shuffle) "On" else "Off") { Playback.shuffle(!now.shuffle) }
            IconButton(Glyph.Prev, "Previous or restart", size = 27.dp, area = 58.dp, onClick = Playback::previous)
            IconButton(if (now.playing) Glyph.Pause else Glyph.Play, if (now.playing) "Pause" else "Play", color = skin.bg, size = if (tight) 24.dp else 28.dp, area = if (tight) 58.dp else 72.dp, ground = skin.text, onClick = Playback::toggle)
            IconButton(Glyph.Next, "Next", size = 27.dp, area = 58.dp, onClick = Playback::next)
            Box {
                val repeat = when (now.repeat) { Player.REPEAT_MODE_ONE -> "One"; Player.REPEAT_MODE_ALL -> "All"; else -> "Off" }
                IconButton(Glyph.Repeat, "Repeat", color = if (repeat != "Off") skin.live else skin.text, size = 22.dp, area = 50.dp, state = repeat, onClick = Playback::cycleRepeat)
                if (repeat == "One") Box(Modifier.align(Alignment.TopEnd).padding(7.dp).size(15.dp).clip(CircleShape).background(skin.live), Alignment.Center) {
                    Text("1", color = skin.bg, style = Type.small.copy(fontSize = 10.sp, lineHeight = 12.sp))
                }
            }
        }
    }
}

@Composable
private fun Pills(track: Track, words: Boolean, tight: Boolean, showWords: () -> Unit) {
    val skin = LocalSkin.current
    val liked = track.id in Library.favorites.collectAsStateWithLifecycle().value
    val disliked = track.id in Library.disliked.collectAsStateWithLifecycle().value
    val ground = skin.text.copy(alpha = .11f)
    Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(horizontal = 22.dp, vertical = if (tight) 6.dp else 14.dp), Arrangement.spacedBy(10.dp)) {
        Row(Modifier.clip(CircleShape).background(ground), verticalAlignment = Alignment.CenterVertically) {
            Half(if (liked) Glyph.Liked else Glyph.Like, "Like", liked) {
                Library.rate(track.id, if (liked) null else true)
                Playback.notice(if (liked) "Removed from favorites" else "Added to favorites")
            }
            Box(Modifier.size(1.dp, 22.dp).background(skin.text.copy(alpha = .25f)))
            Half(if (disliked) Glyph.Disliked else Glyph.Dislike, "Dislike", disliked) {
                Library.rate(track.id, if (disliked) null else false)
                Playback.notice(if (disliked) "Mixes may play this song again" else "Left out of mixes and suggestions")
            }
        }
        Box(Modifier.press("Lyrics", onClick = showWords).size(64.dp, 44.dp).clip(CircleShape).background(if (words) skin.text else ground).semantics { contentDescription = "Lyrics" }, Alignment.Center) {
            Icon(Glyph.Quote, if (words) skin.bg else skin.text, 21.dp)
        }
        Labelled(Glyph.Save, "Save", "Add to a playlist") { Nav.collecting = listOf(track) }
        Labelled(Glyph.Mix, "Mix", "Start a mix from this song") { startMix(listOf(track)) }
    }
}

@Composable
private fun Half(glyph: Glyph, label: String, on: Boolean, run: () -> Unit) {
    Box(Modifier.press(onClick = run).size(62.dp, 44.dp).semantics { contentDescription = label; stateDescription = if (on) "On" else "Off" }, Alignment.Center) { Icon(glyph, LocalSkin.current.text, 21.dp) }
}

@Composable
private fun Labelled(glyph: Glyph, text: String, does: String, run: () -> Unit) {
    val skin = LocalSkin.current
    Row(Modifier.press(does, onClick = run).heightIn(min = 44.dp).clip(CircleShape).background(skin.text.copy(alpha = .11f)).padding(horizontal = 18.dp), Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
        Icon(glyph, skin.text, 20.dp)
        Text(text, color = skin.text, style = Type.name, maxLines = 1)
    }
}

/** The sheet at the foot. It is pulled up for the queue, and holds the lyrics when they are asked for. */
@Composable
private fun Foot(track: Track, now: Now, pull: Pull, holds: Holds, raised: Boolean, tight: Boolean, open: () -> Unit) {
    val skin = LocalSkin.current
    Box(Modifier.fillMaxSize().clip(RoundedCornerShape(topStart = 22.dp, topEnd = 22.dp)).drawBehind { drawRect(skin.text.copy(alpha = .07f * (pull.at.value - 1).coerceIn(0f, 1f))) }) {
        if (raised) Box(Modifier.fillMaxSize().padding(top = 24.dp).nestedScroll(pull).graphicsLayer { alpha = ((pull.at.value - .25f) / .5f).coerceIn(0f, 1f); compositingStrategy = CompositingStrategy.Offscreen }
            // Lines fade out below the handle.
            .drawWithContent { drawContent(); drawRect(Brush.verticalGradient(listOf(Color.Transparent, Color.Black), endY = 26.dp.toPx()), blendMode = BlendMode.DstIn) }) {
            if (holds == Holds.Queue) Queue(now) else Words(track, position(now))
        }
        Column(Modifier.fillMaxWidth(), horizontalAlignment = Alignment.CenterHorizontally) {
            Box((if (raised || !tight) Modifier else Modifier.press("Show the queue", onClick = open)).padding(top = 10.dp, bottom = 8.dp, start = 30.dp, end = 30.dp).size(42.dp, 4.dp).clip(CircleShape).background(skin.text.copy(alpha = .4f)))
            if (!raised && !tight) {
                val next = (now.entries.getOrNull(now.cursor + 1) ?: now.entries.first().takeIf { now.repeat == Player.REPEAT_MODE_ALL })?.let { Library.catalog.collectAsStateWithLifecycle().value.byId[it.track] }
                Box(Modifier.press("Show the queue", onClick = open).fillMaxWidth().height(40.dp).padding(horizontal = 30.dp), Alignment.Center) { Line(if (next == null) "Up next" else "Up next: ${next.title}", Type.name, skin.muted) }
            }
        }
    }
}

/** The playing position, for what is on screen. */
@Composable
fun position(now: Now): LongState {
    val position = remember { mutableLongStateOf(Playback.player.currentPosition) }
    LaunchedEffect(now.playing, now.current) { while (true) { position.longValue = Playback.player.currentPosition; delay(if (now.playing) 200 else 500) } }
    return position
}

@Composable
private fun KeepAwake(on: Boolean) {
    val window = (LocalContext.current as? Activity)?.window ?: return
    DisposableEffect(on) {
        if (on) window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        onDispose { window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON) }
    }
}

/** The visualizer's style and colors, and [last], in bubbles that share the width. */
@Composable
private fun VisualButtons(last: Glyph, label: String, modifier: Modifier = Modifier, run: () -> Unit) {
    val visual by Settings.visual.flow.collectAsStateWithLifecycle()
    val inks by Settings.inks.flow.collectAsStateWithLifecycle()
    val name = visuals.find { it.id == visual }?.name ?: visuals[0].name
    Row(modifier.widthIn(max = 560.dp).fillMaxWidth().padding(horizontal = 22.dp), Arrangement.spacedBy(10.dp)) {
        Bubble("Next visualizer", { Settings.visual.set(after(visuals.map { it.id }, visual)) }) { Fitted(name) }
        Bubble("Next colors", { Settings.inks.set(after(inkSources.map { it.first }, inks)) }) { Fitted(inkSources.toMap()[inks] ?: "") }
        Bubble(label, run) { Icon(last, LocalSkin.current.text, 19.dp) }
    }
}

@Composable
private fun RowScope.Bubble(label: String, run: () -> Unit, content: @Composable () -> Unit) {
    val skin = LocalSkin.current
    // Solid enough to be read on a visualizer that moves beneath it.
    Box(Modifier.weight(1f).press(label, onClick = run).height(46.dp).clip(CircleShape).background(skin.text.copy(alpha = .14f).compositeOver(skin.bg).copy(alpha = .88f)).padding(horizontal = 10.dp).semantics { contentDescription = label }, Alignment.Center) { content() }
}

/** One line that gets smaller until it fits. */
@Composable
private fun Fitted(text: String) {
    var size by remember(text) { mutableStateOf(Type.name.fontSize) }
    Text(text, color = LocalSkin.current.text, style = Type.name.copy(fontSize = size), maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis,
        onTextLayout = { if (it.hasVisualOverflow && size.value > 8) size *= .93f })
}

/** Only the visualizer. A tap shows its name and controls for a moment. */
@Composable
private fun Bare(track: Track, now: Now, close: () -> Unit) = CompositionLocalProvider(LocalSkin provides LocalSkin.current.night()) {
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
            VisualButtons(Glyph.Close, "Leave full screen", Modifier.padding(top = 14.dp), close)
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
