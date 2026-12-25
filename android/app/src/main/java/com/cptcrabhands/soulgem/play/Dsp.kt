package com.cptcrabhands.soulgem.play

import org.json.JSONArray
import org.json.JSONObject
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.log10
import kotlin.math.pow
import kotlin.math.sin

data class PassFilter(val on: Boolean, val hz: Int, val q: Double = .5)

/** Ten bands, a preamp and two cutoff filters. */
data class EqCurve(
    val preamp: Double = 0.0,
    val gains: List<Double> = List(10) { 0.0 },
    val hz: List<Int> = BANDS,
    val q: List<Double> = List(10) { .5 },
    val highpass: PassFilter = PassFilter(false, 20),
    val lowpass: PassFilter = PassFilter(false, 20_000),
) {
    fun json(): String = JSONObject().apply {
        fun pass(filter: PassFilter) = JSONArray(listOf(filter.on, filter.hz, filter.q))
        put("preamp", preamp); put("gains", JSONArray(gains)); put("hz", JSONArray(hz)); put("q", JSONArray(q))
        put("highpass", pass(highpass)); put("lowpass", pass(lowpass))
    }.toString()

    companion object {
        val BANDS = listOf(31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16_000)

        fun of(json: String): EqCurve? = runCatching {
            val from = JSONObject(json)
            fun <T> ten(key: String, read: JSONArray.(Int) -> T) = from.getJSONArray(key).let { list -> List(10) { list.read(it) } }
            fun pass(key: String) = from.getJSONArray(key).let { PassFilter(it.getBoolean(0), it.getInt(1).coerceIn(20, 20_000), it.getDouble(2).coerceIn(.1, 10.0)) }
            EqCurve(from.getDouble("preamp").coerceIn(-24.0, 12.0), ten("gains") { getDouble(it).coerceIn(-12.0, 12.0) },
                ten("hz") { getInt(it).coerceIn(20, 20_000) }, ten("q") { getDouble(it).coerceIn(.1, 10.0) }, pass("highpass"), pass("lowpass"))
        }.getOrNull()
    }
}

/** Transposed direct form II. */
class Biquad private constructor(private val b0: Double, private val b1: Double, private val b2: Double, private val a1: Double, private val a2: Double, channels: Int) {
    private val z1 = DoubleArray(channels)
    private val z2 = DoubleArray(channels)

    fun run(x: Double, channel: Int): Double {
        val y = b0 * x + z1[channel]
        z1[channel] = b1 * x - a1 * y + z2[channel]
        z2[channel] = b2 * x - a2 * y
        return y
    }

    /** How much it raises or lowers a frequency, in decibels. */
    fun response(hz: Double, rate: Int): Double {
        val w = 2 * PI * hz / rate
        fun power(a: Double, b: Double, c: Double): Double {
            val re = a + b * cos(w) + c * cos(2 * w)
            val im = b * sin(w) + c * sin(2 * w)
            return re * re + im * im
        }
        return 10 * log10((power(b0, b1, b2) / power(1.0, a1, a2)).coerceAtLeast(1e-12))
    }

    companion object {
        fun peak(rate: Int, hz: Int, db: Double, q: Double, channels: Int): Biquad {
            val w = 2 * PI * hz / rate
            val amplitude = 10.0.pow(db / 40)
            val alpha = sin(w) / (2 * q)
            val a0 = 1 + alpha / amplitude
            val a1 = -2 * cos(w) / a0
            return Biquad((1 + alpha * amplitude) / a0, a1, (1 - alpha * amplitude) / a0, a1, (1 - alpha / amplitude) / a0, channels)
        }

        fun pass(rate: Int, filter: PassFilter, high: Boolean, channels: Int): Biquad {
            val w = 2 * PI * filter.hz / rate
            // As in Web Audio, Q is in decibels at the cutoff here.
            val alpha = sin(w) / (2 * 10.0.pow(filter.q / 20))
            val a0 = 1 + alpha
            val sign = if (high) -1 else 1
            val b0 = (1 - sign * cos(w)) / (2 * a0)
            return Biquad(b0, sign * 2 * b0, b0, -2 * cos(w) / a0, (1 - alpha) / a0, channels)
        }
    }
}

/** All filters of a curve. Bands above half the sample rate are left out. */
class Bank(rate: Int, curve: EqCurve, channels: Int) {
    private val gain = 10.0.pow(curve.preamp / 20)
    private val preamp = curve.preamp
    private val filters: Array<Biquad> = buildList {
        if (curve.highpass.on && 2 * curve.highpass.hz < rate) add(Biquad.pass(rate, curve.highpass, true, channels))
        for (i in 0 until 10) if (2 * curve.hz[i] < rate && curve.gains[i] != 0.0) add(Biquad.peak(rate, curve.hz[i], curve.gains[i], curve.q[i], channels))
        if (curve.lowpass.on && 2 * curve.lowpass.hz < rate) add(Biquad.pass(rate, curve.lowpass, false, channels))
    }.toTypedArray()
    val idle = filters.isEmpty() && gain == 1.0

    fun run(sample: Double, channel: Int): Double {
        var x = sample * gain
        for (filter in filters) x = filter.run(x, channel)
        return x
    }

    fun response(hz: Double, rate: Int) = preamp + filters.sumOf { it.response(hz, rate) }
}

/** Runs the curve over the sound and fades between curves within 20 ms. */
class Equalizer(private val rate: Int, private val channels: Int, private var target: EqCurve) {
    private var bank = Bank(rate, target, channels)
    private var next: Bank? = null
    private var faded = 0
    private val length = (rate / 50).coerceAtLeast(1)

    val idle get() = bank.idle && next == null

    // A fade finishes before the latest edit is taken, so quick changes don't pile up.
    fun update(curve: EqCurve) {
        if (next == null && curve != target) {
            target = curve
            next = Bank(rate, curve, channels)
            faded = 0
        }
    }

    fun run(frame: DoubleArray) {
        val to = next
        if (to == null) {
            for (c in 0 until channels) frame[c] = bank.run(frame[c], c)
            return
        }
        val mix = ++faded / length.toDouble()
        for (c in 0 until channels) {
            val old = bank.run(frame[c], c)
            frame[c] = old + (to.run(frame[c], c) - old) * mix
        }
        if (faded >= length) {
            bank = to
            next = null
        }
    }
}
