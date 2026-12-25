package com.cptcrabhands.soulgem.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.FloatState
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.MotionDurationScale
import kotlinx.coroutines.currentCoroutineContext

/** True when the listener has turned animations off in Android's settings. */
private suspend fun still() = currentCoroutineContext()[MotionDurationScale]?.scaleFactor == 0f

/** Seconds that pass while [running]. Read it only while drawing. */
@Composable
fun seconds(running: Boolean): FloatState {
    val time = remember { mutableFloatStateOf(0f) }
    LaunchedEffect(running) {
        if (!running || still()) return@LaunchedEffect
        var last = withFrameNanos { it }
        while (true) withFrameNanos { now -> time.floatValue += ((now - last) / 1e9f).coerceIn(0f, .1f); last = now }
    }
    return time
}

/** The turn of a record in degrees. It winds up and coasts to a stop. */
@Composable
fun turning(playing: Boolean, secondsPerTurn: Float = 4.2f): FloatState {
    val angle = remember { mutableFloatStateOf(0f) }
    val speed = remember { mutableFloatStateOf(0f) }
    LaunchedEffect(playing) {
        if (still()) return@LaunchedEffect
        val from = speed.floatValue
        val goal = if (playing) 1f else 0f
        val length = if (playing) .9f else 1.3f
        val start = withFrameNanos { it }
        var last = start
        while (true) {
            var done = false
            withFrameNanos { now ->
                val t = ((now - start) / 1e9f / length).coerceIn(0f, 1f)
                speed.floatValue = from + (goal - from) * (1 - (1 - t) * (1 - t))
                angle.floatValue = (angle.floatValue + (now - last) / 1e9f * speed.floatValue * 360 / secondsPerTurn) % 360
                last = now
                done = t >= 1 && !playing
            }
            if (done) break
        }
    }
    return angle
}
