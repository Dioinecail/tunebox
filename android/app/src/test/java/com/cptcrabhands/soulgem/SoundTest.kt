package com.cptcrabhands.soulgem

import com.cptcrabhands.soulgem.play.*
import org.junit.Assert.*
import org.junit.Test
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.hypot
import kotlin.math.log10
import kotlin.math.sin
import kotlin.math.cos

class SoundTest {
    private fun measure(curve: EqCurve, hz: Double, rate: Int = 48_000): Double {
        val eq = Equalizer(rate, 2, curve)
        var input = 0.0
        var output = 0.0
        for (i in 0 until rate) {
            val x = sin(2 * PI * hz * i / rate) * .1
            val frame = doubleArrayOf(x, 0.0)
            eq.run(frame)
            assertEquals(0.0, frame[1], 0.0)
            if (i >= rate / 2) { input += x * x; output += frame[0] * frame[0] }
        }
        return 10 * log10(output / input)
    }

    @Test fun bandsReachTheirGainAndMatchTheDrawnCurve() {
        for (band in 0 until 10) for (db in listOf(-6.0, 6.0)) {
            val curve = EqCurve(gains = List(10) { if (it == band) db else 0.0 })
            val hz = curve.hz[band].toDouble()
            assertEquals(db, measure(curve, hz), .03)
            assertEquals(measure(curve, 700.0), Bank(48_000, curve, 1).response(700.0, 48_000), .03)
        }
    }

    @Test fun cutoffsRejectTheOtherSide() {
        val high = EqCurve(highpass = PassFilter(true, 1000, 3.0))
        assertEquals(3.0, measure(high, 1000.0), .02)
        assertTrue(measure(high, 100.0) < -39)
        assertEquals(0.0, measure(high, 10_000.0), .1)
        assertTrue(measure(EqCurve(lowpass = PassFilter(true, 1000, 3.0)), 10_000.0) < -39)
    }

    @Test fun switchingCurvesKeepsAContinuousTone() {
        fun curve(db: Double) = EqCurve(gains = List(10) { if (it == 5) db else 0.0 })
        val eq = Equalizer(48_000, 2, curve(-6.0))
        var previous = 0.0
        for (i in 0 until 24_000) {
            if (i % 2400 == 600) eq.update(curve(if (i / 2400 % 2 == 0) 6.0 else -6.0))
            val frame = doubleArrayOf(sin(2 * PI * i / 48) * .2, cos(2 * PI * i / 48) * .2)
            eq.run(frame)
            if (i > 480) {
                assertTrue(hypot(frame[0], frame[1]) in .095.. .41)
                assertTrue(abs(frame[0] - previous) < .055)
            }
            previous = frame[0]
        }
    }

    @Test fun curvesSurviveSaving() {
        val curve = EqCurve(-3.5, List(10) { it - 4.5 }, highpass = PassFilter(true, 40, 1.2))
        assertEquals(curve, EqCurve.of(curve.json()))
        assertNull(EqCurve.of("{}"))
    }

    @Test fun tonesLandInRisingBands() {
        var last = -1
        for ((hz, rate) in listOf(60.0 to 44_100, 440.0 to 48_000, 3000.0 to 96_000, 9000.0 to 48_000)) {
            val analyzer = Analyzer(rate)
            repeat(Analyzer.WINDOW * 2) { analyzer.push(sin(2 * PI * hz * it / rate).toFloat()) }
            val reading = analyzer.read(0)
            val loudest = reading.levels.indices.maxByOrNull { reading.levels[it] }!!
            assertTrue("$hz Hz in band $loudest", loudest > last && reading.levels[loudest] > .78f)
            last = loudest
        }
        val analyzer = Analyzer(48_000)
        repeat(Analyzer.WINDOW * 2) { analyzer.push(sin(2 * PI * 200 * it / 48_000).toFloat()) }
        val wave = analyzer.read(0).wave
        assertTrue(wave[0] in 0f..0.5f && wave[4] > wave[0] && wave.max() > .84f && wave.min() < -.84f)
    }

    @Test fun shuffleKeepsTheCurrentSongFirst() {
        val order = Order.shuffled(50, 7)
        assertEquals(7, order.first())
        assertEquals((0 until 50).toList(), order.sorted())
        assertTrue(Order.shuffled(0, 0).isEmpty())
    }

    @Test fun queuedSongsFindTheirPlaceInAShuffledOrder() {
        // Two songs go in after queue index 0, which plays second.
        assertEquals(listOf(4, 0, 1, 2, 3), Order.inserted(listOf(2, 0, 1), 1, 2, 0))
        assertEquals(listOf(2, 0, 1, 3), Order.inserted(listOf(2, 0, 1), 3, 1, null))
        assertEquals(listOf("b", "c", "a"), Order.moved(listOf("a", "b", "c"), 0, 2))
    }

    @Test fun aListenCountsOnceEnoughWasHeard() {
        val listen = Listen()
        fun play(key: String, from: Long, to: Long, length: Long = 200_000) = (from..to step 500).count { listen.update(key, it, length) }
        assertEquals(0, play("1", 0, 29_000))
        assertEquals(1, play("1", 29_500, 90_000))
        // Repeat one.
        assertEquals(1, play("1", 0, 40_000))
        // Seeking to the end isn't listening.
        assertEquals(0, play("2", 0, 2000) + play("2", 195_000, 200_000))
        assertEquals(1, play("3", 0, 5000, 8000))
    }
}
