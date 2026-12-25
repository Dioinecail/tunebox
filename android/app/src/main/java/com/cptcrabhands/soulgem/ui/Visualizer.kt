package com.cptcrabhands.soulgem.ui

import androidx.compose.foundation.Canvas
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.semantics.clearAndSetSemantics
import com.cptcrabhands.soulgem.data.Track
import com.cptcrabhands.soulgem.play.Spectrum
import kotlin.math.abs
import kotlin.math.exp

val inkSources = listOf("theme" to "Theme colors", "original" to "Original colors", "cover" to "Cover colors")
fun <T> after(list: List<T>, item: T?): T = list[(list.indexOf(item) + 1) % list.size]

/** Draws the chosen visualizer while [playing], and rests when it stops. */
@Composable
fun Visualizer(id: String, source: String, track: Track?, playing: Boolean, modifier: Modifier = Modifier) {
    val skin = LocalSkin.current
    val visual = remember(id) { visuals.find { it.id == id } ?: visuals[0] }
    val covers by produceState(emptyList<Color>(), track) { value = track?.let { Covers.colors(it) }.orEmpty() }
    val inks = remember(visual, source, skin, covers) {
        when {
            source == "original" && visual.own.isNotEmpty() -> visual.own.map { Color(0xFF000000 or it) }
            source == "cover" && covers.isNotEmpty() -> List(3) { covers[it % covers.size] }
            else -> skin.inks
        }.map { it.toArgb() }.toIntArray()
    }
    val scene = remember(visual) { visual.make() }
    val meter = remember(visual) { Meter() }
    val state = remember { State() }
    val frame = remember { mutableLongStateOf(0L) }
    val running by rememberUpdatedState(playing)
    LaunchedEffect(playing) {
        // Keep drawing for a moment after the music stops, so it comes to rest.
        while (running || state.live > .004f) withFrameNanos { frame.longValue = it }
        state.last = 0
    }
    Canvas(modifier.clipToBounds().clearAndSetSemantics { }) {
        val now = frame.longValue
        val dt = if (state.last == 0L) 0f else ((now - state.last) / 1e9f).coerceIn(0f, .1f)
        state.last = now
        val goal = if (playing) 1f else 0f
        state.live += (goal - state.live) * (1 - exp(-dt * 4))
        if (abs(goal - state.live) < .003f) state.live = goal
        state.clock += dt * state.live
        val sound = Spectrum.now()
        drawIntoCanvas {
            scene.draw(it.nativeCanvas, View(size.width, size.height, density, state.clock, dt, state.live, meter.follow(sound, dt), sound.levels, sound.wave, inks, skin.text.toArgb()))
        }
    }
}

private class State { var last = 0L; var clock = 0f; var live = 0f }
