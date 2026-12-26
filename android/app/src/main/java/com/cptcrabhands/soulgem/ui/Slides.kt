package com.cptcrabhands.soulgem.ui

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.spring
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.nestedscroll.NestedScrollConnection
import androidx.compose.ui.input.nestedscroll.NestedScrollSource
import androidx.compose.ui.unit.Velocity
import kotlin.math.abs
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.launch

/** Faster than this, in pixels a second, a finger throws a sheet instead of leaving it. */
private const val THROW = 700f
private val SETTLE = spring<Float>(stiffness = 420f)

/** The player on its way up from the bar: 0 is closed and 1 is open. */
class Rise(private val scope: CoroutineScope) {
    val at = Animatable(0f).apply { updateBounds(0f, 1f) }
    /** The pixels between closed and open. */
    var way = 1f

    fun drag(by: Float) { scope.launch(start = CoroutineStart.UNDISPATCHED) { at.snapTo(at.value - by / way) } }
    fun settle(speed: Float) {
        val open = if (abs(speed) > THROW) speed < 0 else at.value > if (Nav.player) .8f else .2f
        go(open, speed)
        Nav.player = open
    }
    fun go(open: Boolean, speed: Float = 0f) {
        val to = if (open) 1f else 0f
        if (at.isRunning && at.targetValue == to) return
        scope.launch { at.animateTo(to, SETTLE, -speed / way) }
    }
}

/** The sheet at the foot of the player: 0 shows one line, 1 leaves room for the
 *  buttons and 2 fills the screen. */
class Pull(private val scope: CoroutineScope) : NestedScrollConnection {
    val at = Animatable(0f).apply { updateBounds(0f, 2f) }
    /** The sheet's height in pixels at 0, 1 and 2. */
    var stops by mutableStateOf(listOf(0f, 1f, 2f))
    /** Only the lyrics stop in the middle, and not on a wide screen, which has no room for that. */
    var middle = false

    val height: Float get() = at.value.let { if (it < 1) stops[0] + (stops[1] - stops[0]) * it else stops[1] + (stops[2] - stops[1]) * (it - 1) }
    private fun place(height: Float) = if (height < stops[1]) (height - stops[0]) / (stops[1] - stops[0]) else 1 + (height - stops[1]) / (stops[2] - stops[1])

    /** Returns how much of the way it could go. */
    fun drag(by: Float): Float {
        val from = height
        val to = (from - by).coerceIn(stops[0], stops[2])
        if (to != from) scope.launch(start = CoroutineStart.UNDISPATCHED) { at.snapTo(place(to)) }
        return from - to
    }
    fun settle(speed: Float) {
        val places = if (middle) listOf(0f, 1f, 2f) else listOf(0f, 2f)
        go(when {
            speed < -THROW -> places.firstOrNull { it > at.value + .02f } ?: 2f
            speed > THROW -> places.lastOrNull { it < at.value - .02f } ?: 0f
            else -> places.minBy { abs(stops[it.toInt()] - height) }
        })
    }
    fun go(to: Float) { scope.launch { at.animateTo(to, SETTLE) } }

    // A list inside moves the sheet first on the way up, and after it reached its top on the way down.
    private val between get() = at.value.let { it != 0f && it != 2f && !(middle && it == 1f) }
    override fun onPreScroll(available: Offset, source: NestedScrollSource) = if (available.y < 0 && source == NestedScrollSource.Drag) Offset(0f, drag(available.y)) else Offset.Zero
    override fun onPostScroll(consumed: Offset, available: Offset, source: NestedScrollSource) = if (available.y > 0 && source == NestedScrollSource.Drag) Offset(0f, drag(available.y)) else Offset.Zero
    override suspend fun onPreFling(available: Velocity): Velocity {
        if (!between) return Velocity.Zero
        settle(available.y)
        return available
    }
}
