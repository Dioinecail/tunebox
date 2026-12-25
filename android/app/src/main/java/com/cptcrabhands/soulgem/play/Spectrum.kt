package com.cptcrabhands.soulgem.play

import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.log10
import kotlin.math.pow
import kotlin.math.roundToInt
import kotlin.math.sin
import kotlin.math.sqrt

const val BANDS = 32
const val WAVE = 128

/** Loudness from bass to treble from 0 to 1, and a short waveform from -1 to 1. */
class Reading(val at: Long, val levels: FloatArray, val wave: FloatArray)

/** Finds band levels and a waveform in the sound. */
class Analyzer(private val rate: Int) {
    private val shape = FloatArray(WINDOW) { (.5 - .5 * cos(2 * PI * it / WINDOW)).toFloat() }
    private val cosines = FloatArray(WINDOW / 2) { cos(2 * PI * it / WINDOW).toFloat() }
    private val sines = FloatArray(WINDOW / 2) { -sin(2 * PI * it / WINDOW).toFloat() }
    private val re = FloatArray(WINDOW)
    private val im = FloatArray(WINDOW)
    private val history = FloatArray(WINDOW)
    private var head = 0
    // Samples averaged into each point of the waveform.
    private val stride = (rate / 8000).coerceIn(1, WINDOW / WAVE / 2)
    private val hop = (rate / 60).coerceAtLeast(1)
    private var since = 0
    private val edges = IntArray(BANDS + 1).also { edges ->
        val top = minOf(16_000.0, rate * .45)
        for (i in edges.indices) edges[i] = (32 * (top / 32).pow(i / BANDS.toDouble()) * WINDOW / rate).roundToInt()
        // Low bands are narrower than one bin. Give each at least its own.
        for (i in 1..BANDS) edges[i] = maxOf(edges[i], edges[i - 1] + 1).coerceAtMost(WINDOW / 2)
    }

    /** True when it is time for a new reading. */
    fun push(sample: Float): Boolean {
        history[head] = sample
        head = (head + 1) % WINDOW
        if (++since < hop) return false
        since = 0
        return true
    }

    private fun past(i: Int) = history[(head + i) % WINDOW]

    fun read(at: Long) = Reading(at, levels(), wave())

    // Start on a rising zero crossing, like an oscilloscope, so a steady tone stands still.
    private fun wave(): FloatArray {
        val latest = WINDOW - WAVE * stride
        var start = latest
        for (i in latest - 1 downTo 1) if (past(i - 1) <= 0 && past(i) > 0) { start = i; break }
        return FloatArray(WAVE) { i ->
            var sum = 0f
            for (j in 0 until stride) sum += past(start + i * stride + j)
            (sum / stride).coerceIn(-1f, 1f)
        }
    }

    private fun levels(): FloatArray {
        for (i in 0 until WINDOW) {
            val to = Integer.reverse(i) ushr (32 - BITS)
            re[to] = past(i) * shape[i]
            im[to] = 0f
        }
        var size = 2
        while (size <= WINDOW) {
            val half = size / 2
            val step = WINDOW / size
            for (from in 0 until WINDOW step size) for (k in 0 until half) {
                val a = from + k
                val b = a + half
                val c = cosines[k * step]
                val s = sines[k * step]
                val x = re[b] * c - im[b] * s
                val y = re[b] * s + im[b] * c
                re[b] = re[a] - x; im[b] = im[a] - y
                re[a] += x; im[a] += y
            }
            size *= 2
        }
        return FloatArray(BANDS) { i ->
            var peak = 0f
            for (bin in edges[i] until maxOf(edges[i + 1], edges[i] + 1)) peak = maxOf(peak, re[bin] * re[bin] + im[bin] * im[bin])
            // A full-scale sine peaks at a quarter of the window length. Music falls
            // away towards the treble, so lift each band a little more.
            val db = 20 * log10((sqrt(peak) / (WINDOW / 4f)).coerceAtLeast(1e-6f)) + i * .55f
            ((db + 66) / 54).coerceIn(0f, 1f)
        }
    }

    companion object {
        const val BITS = 11
        const val WINDOW = 1 shl BITS
    }
}

/** What is audible right now, for the visualizers. The player hands over sound up
 *  to a second before it is heard, so readings wait here for their moment. */
object Spectrum {
    private val silence = Reading(0, FloatArray(BANDS), FloatArray(WAVE))
    private val pending = ArrayDeque<Reading>()
    private var analyzer: Analyzer? = null
    private var rate = 48_000
    private var pushed = 0L
    private var shown = silence
    private var playing = false
    /** Frames heard before [since], and the time from which more are heard. */
    private var heard = 0L
    private var since = 0L
    @Volatile private var polled = 0L

    @Synchronized private fun audible(now: Long): Long {
        var frames = heard + if (playing) (now - since) * rate / 1_000_000_000 else 0
        // The two clocks drift apart slowly, and sound can run dry.
        val least = pushed - rate * 3 / 2
        if (frames > pushed || frames < least) {
            heard += frames.coerceIn(least, pushed) - frames
            frames = frames.coerceIn(least, pushed)
        }
        return frames
    }

    @Synchronized fun setPlaying(on: Boolean) {
        val now = System.nanoTime()
        heard = audible(now)
        since = now
        playing = on
    }

    /** The sound starts somewhere else. */
    @Synchronized fun restart(newRate: Int) {
        if (analyzer == null || rate != newRate) analyzer = Analyzer(newRate)
        rate = newRate
        pushed = 0
        heard = 0
        since = System.nanoTime()
        pending.clear()
    }

    /** One mixed sample, on the audio thread. */
    fun push(samples: FloatArray, count: Int) {
        // Skip the work while nothing is drawing.
        val wanted = System.nanoTime() - polled < 1_000_000_000
        val by = analyzer
        if (!wanted || by == null) {
            synchronized(this) { pushed += count }
            return
        }
        val base = synchronized(this) { pushed }
        for (i in 0 until count) if (by.push(samples[i])) {
            val reading = by.read(base + i)
            synchronized(this) { pending += reading; if (pending.size > 150) pending.removeFirst() }
        }
        synchronized(this) { pushed += count }
    }

    fun now(): Reading {
        val now = System.nanoTime()
        polled = now
        synchronized(this) {
            if (!playing) return silence
            // A little more for the way from Android's mixer to the speaker.
            val at = audible(now) - rate / 20
            while (pending.isNotEmpty() && pending.first().at <= at) shown = pending.removeFirst()
            return shown
        }
    }
}
