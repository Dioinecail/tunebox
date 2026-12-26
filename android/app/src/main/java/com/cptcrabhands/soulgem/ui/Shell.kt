package com.cptcrabhands.soulgem.ui

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.draggable
import androidx.compose.foundation.gestures.rememberDraggableState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.wrapContentSize
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathMeasure
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.cptcrabhands.soulgem.data.Kind
import com.cptcrabhands.soulgem.data.Library
import com.cptcrabhands.soulgem.data.Settings
import com.cptcrabhands.soulgem.data.Track
import com.cptcrabhands.soulgem.data.shownArtist
import com.cptcrabhands.soulgem.play.Now
import com.cptcrabhands.soulgem.play.Playback
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.collectLatest

@Composable
fun currentTrack(now: Now): Track? {
    val catalog by Library.catalog.collectAsStateWithLifecycle()
    return now.current?.let { catalog.byId[it.track] }
}

@Composable
fun Shell() {
    val skin = LocalSkin.current
    val allowed by Library.allowed.collectAsStateWithLifecycle()
    val catalog by Library.catalog.collectAsStateWithLifecycle()
    val now by Playback.now.collectAsStateWithLifecycle()
    val snacks = remember { SnackbarHostState() }
    LaunchedEffect(Unit) { Playback.notices.collectLatest { snacks.showSnackbar(it, duration = SnackbarDuration.Short) } }
    val scope = rememberCoroutineScope()
    val rise = remember { Rise(scope) }
    var full by remember { mutableIntStateOf(0) }
    var bar by remember { mutableIntStateOf(0) }
    SideEffect { rise.way = (full - bar).coerceAtLeast(1).toFloat() }
    LaunchedEffect(Nav.player, now.current == null) { rise.go(Nav.player && now.current != null) }
    val risen by remember { derivedStateOf { rise.at.value > 0f } }
    Box(Modifier.fillMaxSize().background(skin.bg).onSizeChanged { full = it.height }) {
        if (!allowed || catalog.tracks.isEmpty()) Welcome(allowed)
        else {
            BackHandler(Nav.page != null || Nav.tab != Tab.Home) { if (Nav.page != null) Nav.back() else Nav.go(Tab.Home) }
            val keep = rememberSaveableStateHolder()
            SideEffect { Nav.left = { tab, page -> keep.removeState("$tab/$page") } }
            // The bar's round corners stand on the page.
            val over = if (currentTrack(now) != null) BAR_CORNER else 0.dp
            Column(Modifier.fillMaxSize().imePadding()) {
                AnimatedContent(Nav.tab to Nav.page, Modifier.weight(1f),
                    transitionSpec = { (fadeIn(tween(220)) + slideInVertically(tween(260)) { it / 30 }) togetherWith fadeOut(tween(90)) }, label = "page") { (tab, page) ->
                    val album = page is Page.Songs && page.kind == Kind.Album
                    keep.SaveableStateProvider("$tab/$page") {
                        // Covers of albums go on behind the status bar.
                        Box(if (album) Modifier else Modifier.statusBarsPadding().padding(bottom = over)) { when (page) {
                            is Page.Browse -> BrowseScreen(page.section)
                            is Page.Songs -> if (album) AlbumScreen(page) else GroupScreen(page)
                            is Page.List -> PlaylistScreen(page.id)
                            Page.Equalizer -> EqualizerScreen()
                            Page.Settings -> SettingsScreen()
                            null -> when (tab) {
                                Tab.Home -> HomeScreen()
                                Tab.Search -> SearchScreen()
                                Tab.Library -> LibraryScreen()
                                Tab.Profile -> ProfileScreen()
                            }
                        } }
                    }
                }
                Box(Modifier.layout { bar, limits -> bar.measure(limits).let { val up = over.roundToPx(); layout(it.width, it.height - up) { it.place(0, -up) } } }
                    // The player comes up with the finger.
                    .onSizeChanged { bar = it.height }.draggable(rememberDraggableState { rise.drag(it) }, Orientation.Vertical, now.current != null, onDragStopped = { rise.settle(it) })) { BottomBar(now) }
            }
        }
        if (risen && now.current != null) Box(Modifier.fillMaxSize().graphicsLayer {
            val open = rise.at.value
            translationY = (1 - open) * rise.way
            alpha = (open / .08f).coerceAtMost(1f)
            val round = BAR_CORNER * (1 - open)
            shape = RoundedCornerShape(topStart = round, topEnd = round)
            clip = open < 1f
        }) { PlayerScreen(rise) }
        Sheets()
        SnackbarHost(snacks, Modifier.align(Alignment.BottomCenter).navigationBarsPadding().padding(horizontal = 14.dp).padding(bottom = if (Nav.player) 14.dp else if (now.current != null) 146.dp else 74.dp)) {
            Text(it.visuals.message, Modifier.clip(RoundedCornerShape(16.dp)).background(skin.text).padding(16.dp, 12.dp), skin.bg, style = Type.label)
        }
    }
}

/** The song that plays and the tabs in one bar. The record turns behind both,
 *  half of it past the edge of the screen, unless a square cover is wanted. */
@Composable
private fun BottomBar(now: Now) {
    val skin = LocalSkin.current
    val track = currentTrack(now) ?: return Tabs(Modifier.background(skin.bg))
    val round by Settings.disc.flow.collectAsStateWithLifecycle()
    val disc = (LocalConfiguration.current.screenWidthDp * .46f).coerceIn(146f, 200f).dp
    Box(Modifier.fillMaxWidth().clip(RoundedCornerShape(topStart = BAR_CORNER, topEnd = BAR_CORNER)).background(skin.raised)) {
        if (round) Box(Modifier.matchParentSize().clearAndSetSemantics { }) {
            Record(track, now.playing, Modifier.wrapContentSize(Alignment.TopStart, unbounded = true).offset(-disc / 2, DISC_MIDDLE - disc / 2).size(disc), large = true)
        }
        // Covers can be any color, so the tabs stand on a shade of their own.
        val shade = if (skin.light) skin.bg else Color.Black
        Canvas(Modifier.matchParentSize()) {
            val tabs = SONG_ROW.toPx() / size.height
            drawRect(Brush.verticalGradient(tabs * .45f to Color.Transparent, tabs * .82f to shade.copy(alpha = .28f), tabs * 1.1f to shade.copy(alpha = .76f), 1f to shade.copy(alpha = .93f)))
        }
        Column {
            Song(now, track, if (round) disc / 2 + 12.dp else null)
            Tabs()
        }
        Progress(now, track, Modifier.matchParentSize())
    }
}

/** How far the song is, along the top edge of the bar and around its corners. */
@Composable
private fun Progress(now: Now, track: Track, modifier: Modifier) {
    val skin = LocalSkin.current
    val position = remember { mutableLongStateOf(0L) }
    LaunchedEffect(now.playing, now.current) { while (true) { position.longValue = Playback.player.currentPosition; if (!now.playing) break; delay(500) } }
    Spacer(modifier.drawWithCache {
        val round = BAR_CORNER.toPx()
        val edge = Path().apply {
            moveTo(0f, round)
            arcTo(Rect(0f, 0f, round * 2, round * 2), 180f, 90f, false)
            lineTo(size.width - round, 0f)
            arcTo(Rect(size.width - round * 2, 0f, size.width, round * 2), 270f, 90f, false)
        }
        val measure = PathMeasure().apply { setPath(edge, false) }
        val part = Path()
        // The bar cuts off the outer half.
        val line = Stroke(6.dp.toPx())
        onDrawBehind {
            drawPath(edge, skin.text.copy(alpha = .16f), style = line)
            part.reset()
            measure.getSegment(0f, measure.length * (position.longValue / track.durationMs.coerceAtLeast(1).toFloat()).coerceIn(0f, 1f), part, true)
            drawPath(part, skin.sweep, style = line)
        }
    })
}

val BAR_CORNER = 24.dp
private val SONG_ROW = 74.dp
private val DISC_MIDDLE = 72.dp

@Composable
private fun Tabs(modifier: Modifier = Modifier) {
    val skin = LocalSkin.current
    Row(modifier.fillMaxWidth().navigationBarsPadding().height(60.dp)) {
        for (tab in Tab.entries) {
            val on = tab == Nav.tab
            Column(Modifier.weight(1f).press { Nav.go(tab) }.padding(top = 8.dp).semantics(true) { selected = on; role = Role.Tab },
                Arrangement.spacedBy(3.dp), Alignment.CenterHorizontally) {
                Icon(tab.glyph, if (on) skin.live else skin.muted, 21.dp)
                Text(tab.label, color = if (on) skin.text else skin.muted, style = Type.small)
            }
        }
    }
}

/** Swipe it to change the song. [start] is where the record ends, or null for a square cover. */
@Composable
private fun Song(now: Now, track: Track, start: Dp?) {
    val skin = LocalSkin.current
    Row(Modifier.fillMaxWidth().press("Open the player") { Nav.player = true }.pointerInput(Unit) {
        var far = 0f
        detectHorizontalDragGestures({ far = 0f }, { if (far < -90) Playback.next() else if (far > 90) Playback.previous() }) { change, by -> change.consume(); far += by }
    }.heightIn(min = SONG_ROW).padding(start = start ?: 14.dp, end = 14.dp, top = 4.dp), Arrangement.spacedBy(4.dp), Alignment.CenterVertically) {
        if (start == null) Cover(track, Modifier.padding(end = 8.dp).size(52.dp), RoundedCornerShape(10.dp))
        Column(Modifier.weight(1f)) {
            Line(track.title, Type.name)
            Line(track.shownArtist(), Type.small, skin.muted)
        }
        IconButton(Glyph.Next, "Next", size = 18.dp, onClick = Playback::next)
        IconButton(if (now.playing) Glyph.Pause else Glyph.Play, if (now.playing) "Pause" else "Play", ground = if (now.playing) skin.accent else skin.text,
            color = if (now.playing) skin.onAccent else skin.bg, size = 18.dp, area = 50.dp, shape = if (now.playing) RoundedCornerShape(16.dp) else CircleShape, onClick = Playback::toggle)
    }
}
