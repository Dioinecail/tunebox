@file:OptIn(ExperimentalFoundationApi::class)

package com.cptcrabhands.soulgem.ui

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.basicMarquee
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.horizontalDrag
import androidx.compose.foundation.gestures.scrollBy
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyListItemInfo
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.scale
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.cptcrabhands.soulgem.data.Track
import com.cptcrabhands.soulgem.data.clock
import com.cptcrabhands.soulgem.data.shownArtist
import kotlin.math.roundToInt
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch

val GUTTER = 18.dp

/** One line of text that ends in dots. */
@Composable
fun Line(text: String, style: TextStyle, color: Color = LocalSkin.current.text, modifier: Modifier = Modifier) =
    Text(text, modifier, color, style = style, maxLines = 1, overflow = TextOverflow.Ellipsis)

/** One line that scrolls through when it is too long. */
@Composable
fun MovingLine(text: String, style: TextStyle, color: Color = LocalSkin.current.text, modifier: Modifier = Modifier) =
    Text(text, modifier.basicMarquee(iterations = 2, delayMillis = 2500), color, style = style, maxLines = 1)

/** Shrinks a little while it is pressed. */
@Composable
fun Modifier.press(label: String? = null, enabled: Boolean = true, onLong: (() -> Unit)? = null, onClick: () -> Unit): Modifier {
    val touch = remember { MutableInteractionSource() }
    val pressed by touch.collectIsPressedAsState()
    val size by animateFloatAsState(if (pressed) .96f else 1f, spring(Spring.DampingRatioMediumBouncy, Spring.StiffnessMedium), label = "press")
    return scale(size).combinedClickable(touch, null, enabled, label, Role.Button, onLongClick = onLong, onClick = onClick)
}

@Composable
fun IconButton(glyph: Glyph, label: String, modifier: Modifier = Modifier, color: Color = LocalSkin.current.text, size: Dp = 20.dp, area: Dp = 46.dp,
    ground: Color = Color.Transparent, enabled: Boolean = true, state: String? = null, shape: Shape = CircleShape, onClick: () -> Unit) {
    Box(modifier.press(enabled = enabled, onClick = onClick).size(area).clip(shape).background(ground)
        .semantics { contentDescription = label; if (state != null) stateDescription = state }, Alignment.Center) {
        Icon(glyph, if (enabled) color else color.copy(alpha = .35f), size)
    }
}

/** A round button with an icon and a word. */
@Composable
fun Pill(text: String, glyph: Glyph? = null, modifier: Modifier = Modifier, main: Boolean = false, onClick: () -> Unit) {
    val skin = LocalSkin.current
    val color = if (main) skin.onPrimary else skin.text
    Row(modifier.press(onClick = onClick).heightIn(min = 46.dp).clip(CircleShape).background(if (main) skin.primary else skin.raised).padding(horizontal = 18.dp),
        Arrangement.spacedBy(8.dp, Alignment.CenterHorizontally), Alignment.CenterVertically) {
        if (glyph != null) Icon(glyph, color, 17.dp)
        Text(text, color = color, style = Type.name, maxLines = 1)
    }
}

/** A list of actions that opens from a button. */
@Composable
fun Menu(open: Boolean, close: () -> Unit, content: @Composable ColumnScope.() -> Unit) =
    MaterialTheme(shapes = MaterialTheme.shapes.copy(extraSmall = RoundedCornerShape(18.dp))) { DropdownMenu(open, close, Modifier.background(LocalSkin.current.raised), content = content) }

/** A row of choices of which one is on. */
@Composable
fun <T> Choices(options: List<Pair<T, String>>, chosen: T, modifier: Modifier = Modifier, padding: PaddingValues = PaddingValues(horizontal = GUTTER), choose: (T) -> Unit) {
    val skin = LocalSkin.current
    Row(modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(padding), Arrangement.spacedBy(6.dp)) {
        for ((value, label) in options) {
            val on = value == chosen
            val ground by animateColorAsState(if (on) skin.text else skin.surface, label = "choice")
            Box(Modifier.press { choose(value) }.heightIn(min = 40.dp).clip(CircleShape).background(ground).padding(horizontal = 12.dp).semantics { selected = on }, Alignment.Center) {
                Text(label, color = if (on) skin.bg else skin.muted, style = Type.label, maxLines = 1)
            }
        }
    }
}

@Composable
fun Heading(text: String, note: String? = null, modifier: Modifier = Modifier) {
    Row(modifier.fillMaxWidth().padding(horizontal = GUTTER), Arrangement.spacedBy(10.dp), Alignment.Bottom) {
        Text(text, color = LocalSkin.current.text, style = Type.head)
        if (note != null) Line(note, Type.small, LocalSkin.current.muted)
    }
}

/** The bar at the top of a page, with a way back. */
@Composable
fun TopBar(title: String, actions: @Composable RowScope.() -> Unit = {}) {
    Row(Modifier.fillMaxWidth().height(56.dp).padding(horizontal = 6.dp), verticalAlignment = Alignment.CenterVertically) {
        IconButton(Glyph.Back, "Back", onClick = Nav::back)
        Line(title, Type.head, modifier = Modifier.weight(1f).padding(horizontal = 6.dp))
        actions()
    }
}

/** A slider whose filled part carries the glow gradient. [done] is called when it is let go. */
@Composable
fun GlowBar(value: Float, label: String, modifier: Modifier = Modifier, state: String? = null, done: (Float) -> Unit = {}, change: (Float) -> Unit = {}) {
    val skin = LocalSkin.current
    var held by remember { mutableStateOf<Float?>(null) }
    val shown = (held ?: value).coerceIn(0f, 1f)
    val changed by rememberUpdatedState(change)
    val finished by rememberUpdatedState(done)
    Canvas(modifier.fillMaxWidth().height(34.dp).semantics {
        contentDescription = label
        if (state != null) stateDescription = state
        progressBarRangeInfo = ProgressBarRangeInfo(shown, 0f..1f)
        setProgress { changed(it.coerceIn(0f, 1f)); finished(it.coerceIn(0f, 1f)); true }
    }.pointerInput(Unit) {
        awaitEachGesture {
            fun set(x: Float) { held = (x / size.width).coerceIn(0f, 1f).also { changed(it) } }
            val down = awaitFirstDown()
            down.consume()
            set(down.position.x)
            horizontalDrag(down.id) { it.consume(); set(it.position.x) }
            held?.let { finished(it) }
            held = null
        }
    }) {
        val thick = (if (held != null) 8.dp else 5.dp).toPx()
        val top = (size.height - thick) / 2
        val round = CornerRadius(thick / 2)
        drawRoundRect(skin.text.copy(alpha = .16f), Offset(0f, top), Size(size.width, thick), round)
        drawRoundRect(skin.sweep, Offset(0f, top), Size(size.width * shown, thick), round)
        drawCircle(skin.text, (if (held != null) 9.dp else 6.dp).toPx(), Offset(size.width * shown, size.height / 2))
    }
}

/** Three bars that hop beside the song that plays. */
@Composable
fun Hopping(playing: Boolean, modifier: Modifier = Modifier) {
    val color = LocalSkin.current.live
    val time = seconds(playing)
    Canvas(modifier.size(16.dp)) {
        val wide = size.width / 5
        for (i in 0 until 3) {
            val tall = size.height * if (playing) .3f + .7f * kotlin.math.abs(kotlin.math.sin(time.floatValue * (4.1f + i * 1.3f) + i * 2)) else .3f
            drawRoundRect(color, Offset(i * wide * 2, size.height - tall), Size(wide, tall), CornerRadius(wide / 2))
        }
    }
}

@Composable
fun SongRow(track: Track, modifier: Modifier = Modifier, number: Int? = null, current: Boolean = false, playing: Boolean = false, checked: Boolean = false,
    detail: String = track.shownArtist(), time: Boolean = true, longLabel: String = "Select", onLong: (() -> Unit)? = null, tail: @Composable RowScope.() -> Unit, onClick: () -> Unit) {
    val skin = LocalSkin.current
    val ground by animateColorAsState(if (checked) skin.raised else Color.Transparent, label = "row")
    Row(modifier.fillMaxWidth().background(ground).combinedClickable(onLongClick = onLong, onLongClickLabel = if (onLong != null) longLabel else null, onClick = onClick)
        .heightIn(min = if (detail.isEmpty()) 54.dp else 62.dp).padding(start = GUTTER, end = 4.dp).semantics { selected = checked || current }, Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
        if (number != null) Box(Modifier.width(26.dp), Alignment.Center) {
            if (checked) Icon(Glyph.Check, skin.live) else if (current) Hopping(playing) else Text("$number", color = skin.muted, style = Type.digits)
        } else Box(Modifier.size(46.dp), Alignment.Center) {
            Cover(track, Modifier.size(46.dp))
            if (checked || current) Box(Modifier.size(46.dp).clip(RoundedCornerShape(10.dp)).background(Color(0xA005070D)), Alignment.Center) {
                if (checked) Icon(Glyph.Check, Color.White) else Hopping(playing)
            }
        }
        Column(Modifier.weight(1f).padding(vertical = 8.dp)) {
            Line(track.title, Type.name, if (track.missing) skin.faint else if (current) skin.live else skin.text)
            if (track.missing || detail.isNotEmpty()) Line(if (track.missing) "Not in your library now" else detail, Type.small, skin.muted)
        }
        if (time) Text(clock(track.durationMs), color = skin.muted, style = Type.digits)
        tail()
    }
}

/** A thumb at the side of a long list that can be dragged and says where it is. */
@Composable
fun FastScroll(list: LazyListState, count: Int, modifier: Modifier = Modifier, label: (Int) -> String) {
    val skin = LocalSkin.current
    val scope = rememberCoroutineScope()
    val density = LocalDensity.current
    var held by remember { mutableStateOf(false) }
    var tall by remember { mutableIntStateOf(1) }
    val at by remember { derivedStateOf { list.firstVisibleItemIndex } }
    val visible by remember { derivedStateOf { list.layoutInfo.visibleItemsInfo.size } }
    val shown by animateFloatAsState(if (held || list.isScrollInProgress) 1f else 0f, spring(stiffness = Spring.StiffnessLow), label = "thumb")
    if (count < visible * 4 || count == 0) return
    val total by rememberUpdatedState(count)
    val thumb = 52.dp
    val y = with(density) { (at / (count - visible).coerceAtLeast(1).toFloat()).coerceIn(0f, 1f) * (tall - thumb.toPx()) }
    Box(modifier.fillMaxHeight().width(150.dp)) {
        Box(Modifier.fillMaxHeight().width(26.dp).align(Alignment.CenterEnd).pointerInput(Unit) {
            tall = size.height
            fun jump(to: Float) { scope.launch { list.scrollToItem((to / size.height * total).roundToInt().coerceIn(0, total - 1)) } }
            detectDragGestures({ held = true; jump(it.y) }, { held = false }, { held = false }) { change, _ -> change.consume(); jump(change.position.y) }
        })
        if (shown > .01f) Row(Modifier.align(Alignment.TopEnd).padding(top = with(density) { y.coerceAtLeast(0f).toDp() }, end = 5.dp).height(thumb), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
            if (held) Box(Modifier.size(52.dp).clip(CircleShape).background(skin.accent), Alignment.Center) { Text(label(at.coerceAtMost(count - 1)), color = skin.onAccent, style = Type.head) }
            Box(Modifier.width(5.dp).fillMaxHeight().clip(CircleShape).background(skin.text.copy(alpha = .55f * shown)))
        }
    }
}

/** Lets rows of a list be dragged to another place by a handle. Rows need the
 *  same keys here as in the list, which has to read their order as a state. */
class Reorder(private val list: LazyListState, private val scope: CoroutineScope, private val move: (Any, Any) -> Unit, private val drop: () -> Unit) {
    var key by mutableStateOf<Any?>(null)
        private set
    private var offset by mutableFloatStateOf(0f)
    private var trade: Job? = null
    /** The place the held row was given, until the list shows it there. */
    private var due: Int? = null
    private fun row(): LazyListItemInfo? = list.layoutInfo.visibleItemsInfo.find { it.key == key }
    /** Where the held row should be drawn, relative to its place. */
    fun shift(of: Any) = if (of == key) offset else 0f

    fun handle(of: Any) = Modifier.pointerInput(of) {
        detectDragGestures({ key = of; offset = 0f; due = null; scope.launch { follow() } }, { end() }, { end() }) { change, by ->
            change.consume()
            offset += by.y
            swap()
        }
    }

    /** Trades places with the row that the held one is over. */
    private fun swap() {
        if (trade?.isActive == true) return
        val from = row() ?: return
        if (due != null && due != from.index) return
        due = null
        val middle = from.offset + offset + from.size / 2
        fun away(row: LazyListItemInfo) = maxOf(row.offset - middle, middle - row.offset - row.size, 0f)
        // A quick finger can be past the last row already.
        val to = list.layoutInfo.visibleItemsInfo.filter { it.key != key && it.contentType == "row" }.minByOrNull(::away)?.takeIf { away(it) < away(from) } ?: return
        val ahead = to.offset > from.offset
        // Wait until it would be over its own new place, or two rows of different heights would keep trading.
        if (ahead && middle < to.offset + to.size - from.size || !ahead && middle > to.offset + from.size) return
        offset += from.offset - to.offset - if (ahead) to.size - from.size else 0
        due = to.index
        val first = list.firstVisibleItemIndex
        if (first != from.index && first != to.index) return move(from.key, to.key)
        // A list holds on to its topmost row and would scroll along with it. The
        // held row has to stay on the screen, or its finger is forgotten.
        val past = list.firstVisibleItemScrollOffset
        trade = scope.launch(start = CoroutineStart.UNDISPATCHED) { move(from.key, to.key); list.scrollToItem(first, past) }
    }

    /** Scrolls while a row is held at the edge of the list. */
    private suspend fun follow() {
        while (key != null) {
            withFrameNanos { }
            val held = row() ?: continue
            val start = list.layoutInfo.viewportStartOffset
            val end = list.layoutInfo.viewportEndOffset
            val above = start - (held.offset + offset)
            val below = held.offset + offset + held.size - end
            // It stops where there is nothing more to trade places with.
            val by = if (above > 0 && held.offset < start + held.size * 2) -above else if (below > 0 && held.offset + held.size > end - held.size * 2) below else continue
            val gone = list.scrollBy((by * .25f).coerceIn(-26f, 26f))
            if (gone != 0f) { offset += gone; swap() }
        }
    }
    private fun end() {
        val held = key
        scope.launch {
            // A quick drop can be ahead of the list.
            repeat(2) {
                trade?.join()
                // One frame to lay the last trade out and one to see it.
                repeat(2) { withFrameNanos { } }
                if (key != held) return@launch
                swap()
            }
            trade?.join()
            key = null
            offset = 0f
            drop()
        }
    }
}

@Composable
fun Empty(glyph: Glyph, title: String, text: String, modifier: Modifier = Modifier, action: @Composable () -> Unit = {}) {
    val skin = LocalSkin.current
    Column(modifier.fillMaxWidth().padding(36.dp), Arrangement.spacedBy(10.dp), Alignment.CenterHorizontally) {
        Icon(glyph, skin.faint, 40.dp)
        Text(title, color = skin.text, style = Type.head, textAlign = TextAlign.Center)
        Text(text, color = skin.muted, style = Type.text, textAlign = TextAlign.Center)
        action()
    }
}

/** An album, artist or similar with its cover on top. */
@Composable
fun Tile(name: String, detail: String, cover: Track?, modifier: Modifier = Modifier, round: Boolean = false, tint: Color = LocalSkin.current.muted, onLong: (() -> Unit)? = null, onClick: () -> Unit) {
    Column(modifier.press(onLong = onLong, onClick = onClick), Arrangement.spacedBy(1.dp)) {
        Cover(cover, Modifier.fillMaxWidth().padding(bottom = 7.dp).aspectRatio(1f), if (round) CircleShape else RoundedCornerShape(16.dp))
        Line(name, Type.name)
        Line(detail, Type.small, tint)
    }
}
