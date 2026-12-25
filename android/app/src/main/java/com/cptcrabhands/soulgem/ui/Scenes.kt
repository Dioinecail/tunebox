package com.cptcrabhands.soulgem.ui

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.Path
import android.graphics.PorterDuff
import android.graphics.PorterDuffXfermode
import android.graphics.RadialGradient
import android.graphics.RectF
import android.graphics.Shader
import com.cptcrabhands.soulgem.play.BANDS
import com.cptcrabhands.soulgem.play.Reading
import com.cptcrabhands.soulgem.play.WAVE
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.asin
import kotlin.math.cos
import kotlin.math.exp
import kotlin.math.floor
import kotlin.math.hypot
import kotlin.math.ln
import kotlin.math.log10
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow
import kotlin.math.roundToInt
import kotlin.math.sin
import kotlin.math.tanh
import kotlin.random.Random

/** One moment of a visualizer. */
class View(
    val width: Float, val height: Float, /** Pixels per dp. */ val scale: Float,
    /** Seconds of music so far; stands still while paused. */ val clock: Float, val dt: Float,
    /** 1 while playing, easing to 0 when it stops. */ val live: Float,
    val levels: FloatArray, /** The levels without any smoothing. */ val raw: FloatArray, val wave: FloatArray,
    val inks: IntArray, val text: Int,
)

interface Scene { fun draw(c: Canvas, v: View) }

/** A visualizer with the colors it has on its own, if any. */
class Visual(val id: String, val name: String, val own: List<Long> = emptyList(), val make: () -> Scene)

val visuals = listOf(
    Visual("riff", "Riff", listOf(0xDBA79D), ::Riff),
    Visual("orbit", "Orbit", listOf(0xFF2438, 0x25CFC0, 0xF6E6C9, 0xFF8A8C), ::Orbit),
    Visual("spiral", "Spiral", listOf(0xFF7A22, 0xFF3A34, 0x35E86A, 0x28E0D0, 0x3B7BFF, 0x7B4DFF, 0xF03AD8, 0xFF3A4C), ::Spiral),
    Visual("bars", "Bars", make = ::Bars),
    Visual("scope", "Scope", make = ::Scope),
    Visual("stars", "Starfield", make = ::Stars),
    Visual("tunnel", "Tunnel", make = ::Tunnel),
    Visual("plasma", "Plasma", make = ::Plasma),
)

private const val TURN = (PI * 2).toFloat()
private fun near(from: Float, to: Float, speed: Float, dt: Float) = from + (to - from) * (1 - exp(-dt * speed))
private fun smooth(from: Float, to: Float, x: Float): Float { val t = ((x - from) / (to - from)).coerceIn(0f, 1f); return t * t * (3 - 2 * t) }
private fun mean(list: FloatArray, from: Int, to: Int): Float { var sum = 0f; for (i in from until to) sum += list[i]; return sum / (to - from) }
/** Bass that stands out, from 0 to about 1. */
private fun punch(levels: FloatArray) = max(0f, mean(levels, 0, 6) - .3f) * 1.4f
private fun alpha(a: Float) = (a.coerceIn(0f, 1f) * 255).roundToInt()
private fun stroke() = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE; strokeCap = Paint.Cap.ROUND; strokeJoin = Paint.Join.ROUND }

/** Turns raw readings into levels that rise fast and fall slowly, like a meter. */
class Meter {
    val levels = FloatArray(BANDS)
    fun follow(reading: Reading, dt: Float): FloatArray {
        for (i in 0 until BANDS) levels[i] = near(levels[i], reading.levels[i], if (reading.levels[i] > levels[i]) 34f else 7f, dt)
        return levels
    }
}

// LED columns with caps that hang and then drop.
private class Bars : Scene {
    private val caps = FloatArray(BANDS)
    private val speed = FloatArray(BANDS)
    private val paint = Paint()
    override fun draw(c: Canvas, v: View) {
        val cell = 11 * v.scale
        val gap = 3 * v.scale
        val reach = v.height * .7f
        val column = v.width / BANDS
        paint.shader = LinearGradient(0f, v.height, 0f, v.height - reach, intArrayOf(v.inks[0], v.inks[2 % v.inks.size], v.inks[1 % v.inks.size]), floatArrayOf(0f, .5f, .95f), Shader.TileMode.CLAMP)
        for (i in 0 until BANDS) {
            val rows = (v.levels[i].pow(1.7f) * reach / cell).roundToInt()
            speed[i] += v.dt * 1.5f
            caps[i] = max(rows * cell, caps[i] - speed[i] * v.dt * reach)
            if (caps[i] == rows * cell) speed[i] = -.35f
            val x = i * column + gap / 2
            for (row in 0 until rows) c.drawRect(x, v.height - (row + 1) * cell + gap, x + column - gap, v.height - row * cell, paint)
            val cap = (caps[i] / cell).roundToInt()
            if (cap > 0) c.drawRect(x, v.height - (cap + 1) * cell + gap, x + column - gap, v.height - cap * cell, paint)
        }
    }
}

private inline fun Path.trace(count: Int, close: Boolean = false, x: (Int) -> Float, y: (Int) -> Float) {
    rewind()
    var px = x(0)
    var py = y(0)
    moveTo(px, py)
    for (i in 1 until count) {
        val nx = x(i)
        val ny = y(i)
        quadTo(px, py, (px + nx) / 2, (py + ny) / 2)
        px = nx; py = ny
    }
    if (close) close() else lineTo(px, py)
}

// An oscilloscope: one bright line that leaves a glow behind it.
private class Scope : Scene {
    private var gain = 1f
    private val paint = stroke()
    private val past = List(5) { Path() }
    private var turn = 0
    private var since = 0f
    override fun draw(c: Canvas, v: View) {
        gain += (min(5f, .9f / max(.05f, v.wave.maxOf { abs(it) })) - gain) * min(1f, v.dt * 2)
        since += v.dt
        if (since > .028f) { since = 0f; turn++ }
        past[turn % past.size].trace(WAVE, x = { it / (WAVE - 1f) * v.width }, y = { v.height * .5f - (v.wave[it] * gain).coerceIn(-1f, 1f) * v.height * .3f })
        paint.shader = LinearGradient(0f, 0f, v.width, 0f, intArrayOf(v.inks[2 % v.inks.size], v.inks[0], v.inks[1 % v.inks.size]), null, Shader.TileMode.CLAMP)
        for (age in past.size - 1 downTo 1) {
            paint.strokeWidth = 3 * v.scale
            paint.alpha = alpha(.34f * exp(-age * .55f))
            c.drawPath(past[(turn - age + past.size * 2) % past.size], paint)
        }
        for ((line, strength) in GLOW) {
            paint.strokeWidth = line * v.scale
            paint.alpha = alpha(strength)
            c.drawPath(past[turn % past.size], paint)
        }
    }
    private companion object { val GLOW = listOf(22f to .07f, 9f to .16f, 3f to 1f) }
}

// Flying through space, faster with the bass.
private class Stars : Scene {
    private class Star(var x: Float, var y: Float, var z: Float, val ink: Float)
    private fun side() = Random.nextFloat() * 2 - 1
    private val field = List(520) { Star(side(), side(), Random.nextFloat(), Random.nextFloat()) }
    private val paint = stroke()
    override fun draw(c: Canvas, v: View) {
        val step = v.dt * v.live * (.09f + punch(v.levels) * 1.1f)
        val reach = max(v.width, v.height) * .25f
        for (star in field) {
            val before = star.z + .012f + step * 1.6f
            star.z -= step
            if (star.z < .04f) { star.x = side(); star.y = side(); star.z = 1f; continue }
            val x = v.width / 2 + star.x / star.z * reach
            val y = v.height / 2 + star.y / star.z * reach
            if (x < 0 || x > v.width || y < 0 || y > v.height) { star.z = min(star.z, .05f); continue }
            val close = 1 - star.z
            paint.color = if (star.ink < .55f) v.text else v.inks[(star.ink * 97).toInt() % v.inks.size]
            paint.alpha = alpha(close * 1.5f)
            paint.strokeWidth = (.6f + close * close * 2.6f) * v.scale
            c.drawLine(v.width / 2 + star.x / before * reach, v.height / 2 + star.y / before * reach, x, y, paint)
        }
    }
}

// Every frame zooms and turns the last one, then draws the sound in the middle.
private class Tunnel : Scene {
    private var front: Bitmap? = null
    private var back: Bitmap? = null
    private val copy = Paint(Paint.FILTER_BITMAP_FLAG)
    private val line = stroke()
    private val path = Path()
    override fun draw(c: Canvas, v: View) {
        val w = (v.width / 3).toInt().coerceAtLeast(1)
        val h = (v.height / 3).toInt().coerceAtLeast(1)
        if (front?.width != w || front?.height != h) {
            front = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
            back = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
        }
        val to = back!!
        val from = front!!
        front = to
        back = from
        to.eraseColor(0)
        val f = Canvas(to)
        val beat = punch(v.levels)
        val zoom = 1 + v.dt * v.live * (.55f + beat * 1.6f)
        f.translate(w / 2f, h / 2f)
        f.save()
        f.rotate(Math.toDegrees((sin(v.clock * .23f) * v.dt * .9f).toDouble()).toFloat())
        f.scale(zoom, zoom)
        copy.alpha = alpha(exp(-v.dt * .85f))
        f.drawBitmap(from, -w / 2f, -h / 2f, copy)
        f.restore()
        val radius = min(w, h) * .27f * (1 + beat * .3f)
        for (ring in 0 until 3) {
            line.color = v.inks[ring % v.inks.size]
            line.alpha = alpha(.9f * v.live)
            line.strokeWidth = (1 + v.levels[ring * 11 + 3] * 3) * v.scale / 2
            fun angle(i: Int) = i / WAVE.toFloat() * TURN + v.clock * (.3f + ring * .17f) * if (ring == 1) -1 else 1
            // Fade the ends into each other so the ring closes without a step.
            fun r(i: Int) = radius * (1 + ring * .16f + v.wave[i] * sin(i / (WAVE - 1f) * PI.toFloat()) * 1.1f)
            path.trace(WAVE, true, { cos(angle(it)) * r(it) }, { sin(angle(it)) * r(it) })
            f.drawPath(path, line)
        }
        copy.alpha = 255
        c.drawBitmap(to, null, RectF(0f, 0f, v.width, v.height), copy)
    }
}

// Slow overlapping waves of color, as in old demos.
private class Plasma : Scene {
    private var small: Bitmap? = null
    private var pixels = IntArray(0)
    private var heat = 0f
    private val paint = Paint(Paint.FILTER_BITMAP_FLAG)
    override fun draw(c: Canvas, v: View) {
        val cell = 9 * v.scale
        val w = (v.width / cell).toInt() + 1
        val h = (v.height / cell).toInt() + 1
        if (small?.width != w || small?.height != h) { small = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888); pixels = IntArray(w * h) }
        heat += (punch(v.levels) - heat) * min(1f, v.dt * 7)
        val t = v.clock * .55f
        val cx = w * (.5f + .34f * sin(t * .7f))
        val cy = h * (.5f + .34f * cos(t * .9f))
        for (y in 0 until h) for (x in 0 until w) {
            val value = sin(x * ZOOM + t) + sin(y * ZOOM * 1.3f - t * 1.2f) + sin((x + y) * ZOOM * .7f + t * .8f) + sin(hypot(x - cx, y - cy) * ZOOM * 1.5f - t * 2 - heat * 3)
            // Dark, first color, dark, second, dark, third.
            val at = ((value + 4) / 8 + v.clock * .035f).let { it - floor(it) } * 3
            val glow = sin((at - floor(at)) * PI.toFloat()).pow(2)
            val ink = v.inks[at.toInt() % v.inks.size]
            pixels[y * w + x] = Color.argb(alpha(glow * (.5f + heat * .7f)), Color.red(ink), Color.green(ink), Color.blue(ink))
        }
        small!!.setPixels(pixels, 0, w, 0, 0, w, h)
        c.drawBitmap(small!!, null, RectF(0f, 0f, w * cell, h * cell), paint)
    }
    private companion object { const val ZOOM = .062f }
}

/** How far some bands stand out from their usual level, from 0 to 1. */
private class Swell(private val from: Int, private val to: Int, private val rise: Float, private val fall: Float) {
    private var usual = .3f
    private var value = 0f
    fun hear(levels: FloatArray, dt: Float): Float {
        val now = mean(levels, from, to)
        usual = near(usual, now, .7f, dt)
        val goal = ((now - usual) * 2.8f + now * .4f).coerceIn(0f, 1f)
        value = near(value, goal, if (goal > value) rise else fall, dt)
        return value
    }
}

/** A small round light for each color. Drawing a picture of one is much faster
 *  than drawing thousands of circles. */
private class Bulbs(private val hazy: Boolean = false) {
    private var made: IntArray? = null
    private var lights = emptyList<Bitmap>()
    fun of(tones: IntArray): List<Bitmap> {
        if (made.contentEquals(tones)) return lights
        made = tones.copyOf()
        lights = tones.map { tone ->
            Bitmap.createBitmap(48, 48, Bitmap.Config.ARGB_8888).also { light ->
                val c = Canvas(light)
                val clear = tone and 0xFFFFFF
                fun layer(size: Float, strength: Float, colors: IntArray, stops: FloatArray) = c.drawRect(0f, 0f, 48f, 48f, Paint().apply {
                    shader = RadialGradient(24f, 24f, size, colors, stops, Shader.TileMode.CLAMP)
                    alpha = alpha(strength)
                })
                if (hazy) layer(24f, 1f, intArrayOf(tone, clear or (0x60 shl 24), clear or (0x1C shl 24), clear), floatArrayOf(0f, .4f, .7f, 1f))
                else {
                    layer(24f, .3f, intArrayOf(tone, clear), floatArrayOf(0f, 1f))
                    layer(9f, 1f, intArrayOf(tone, tone, clear), floatArrayOf(0f, .68f, 1f))
                    layer(6f, .5f, intArrayOf(Color.WHITE, 0xFFFFFF), floatArrayOf(0f, 1f))
                }
            }
        }
        return lights
    }
}
private fun glowing() = Paint(Paint.FILTER_BITMAP_FLAG).apply { xfermode = PorterDuffXfermode(PorterDuff.Mode.ADD) }
/** A light is this much wider than its bright middle. */
private const val HALO = 3

// Trails of small lights around an empty middle.
private class Orbit : Scene {
    private class Swarm(val count: Int, val color: Int, val few: Int, val pace: Float, val size: Float, val ear: Swell, val path: (u: Float, i: Int, push: Float, to: FloatArray) -> Unit)
    private fun put(to: FloatArray, x: Float, y: Float, z: Float) { to[0] = x; to[1] = y; to[2] = z }
    private val swarms = listOf(
        // A wide disc of rings that breathe with the melody.
        Swarm(10, 1, 0, 1.25f, 1f, Swell(9, 20, 7f, 2.6f)) { u, i, push, to ->
            val a = u * (1 + i * .011f) + i * TURN / 10
            val r = .92f + .11f * sin(u * .23f + i * 1.9f) + .24f * push
            put(to, r * cos(a), -.16f + .07f * sin(a + i * .8f) + .04f * sin(a * 2.3f + i) + .07f * push * sin(a * 3 + i), r * sin(a))
        },
        // A ribbon that the bass throws high across the whole picture.
        Swarm(4, 0, 1, .95f, 1.3f, Swell(0, 6, 12f, 3f)) { u, i, push, to ->
            val wide = .96f + (i - 1.5f) * .06f + push * .12f
            put(to, wide * (.98f * cos(u) + .3f * cos(u * 2.3f + 1.1f + i * .1f)), .2f + .36f * sin(u * .63f + .6f) + .14f * sin(u * 1.9f + i * .12f) + push * .24f,
                wide * (.56f * sin(u + i * .05f) + .24f * sin(u * 1.7f)))
        },
        // Pale strands crossing the middle.
        Swarm(3, 2, 2, 1.2f, 1.05f, Swell(20, 31, 9f, 3f)) { u, i, push, to ->
            val wide = 1 + push * .35f + i * .05f
            put(to, wide * (.84f * cos(u + i * .13f) - .1f), .1f + .28f * sin(u * .53f + i * .16f) + push * .2f, wide * .72f * sin(u * .77f + 1 + i * .1f))
        },
        // A funnel below everything.
        Swarm(3, 3, 1, 2.5f, .9f, Swell(6, 14, 8f, 3f)) { u, i, push, to ->
            val deep = .5f + .5f * sin(u * .27f + i * .22f)
            val r = (.12f + .4f * (1 - deep)) * (1 + push * .7f)
            val a = u + i * .3f
            put(to, r * cos(a), -.26f - .66f * deep, r * sin(a))
        },
    )
    private val total = swarms.sumOf { it.count }
    private val xs = FloatArray(total * TRAIL)
    private val ys = FloatArray(total * TRAIL)
    private val zs = FloatArray(total * TRAIL)
    private val glow = FloatArray(total * TRAIL)
    private val walked = FloatArray(swarms.size) { 3 + it * 2.6f }
    private val push = FloatArray(swarms.size)
    // The way bends more gently than the light changes, so no trail has a kink.
    private val bend = FloatArray(swarms.size)
    private val spot = FloatArray(3)
    private val bulbs = Bulbs()
    private val paint = glowing()
    private val box = RectF()
    private var step = 0
    private var due = 0f
    init { repeat(TRAIL) { leave() } }

    private fun leave() {
        val at = step++ % TRAIL
        var n = 0
        swarms.forEachIndexed { s, swarm ->
            bend[s] = near(bend[s], push[s], 4f, EVERY)
            walked[s] += EVERY * swarm.pace * (.72f + .75f * bend[s])
            for (i in 0 until swarm.count) {
                val slot = n++ * TRAIL + at
                swarm.path(walked[s], i, bend[s], spot)
                xs[slot] = spot[0]; ys[slot] = spot[1]; zs[slot] = spot[2]
                glow[slot] = .42f + .58f * push[s]
            }
        }
    }

    override fun draw(c: Canvas, v: View) {
        swarms.forEachIndexed { i, swarm -> push[i] = swarm.ear.hear(v.levels, v.dt) }
        due = min(.1f, due + v.dt * v.live)
        while (due >= EVERY) { due -= EVERY; leave() }
        val lights = bulbs.of(v.inks)
        val across = min(v.width * .4f, v.height * .47f)
        val turn = v.clock * .11f
        val sin = sin(turn)
        val cos = cos(turn)
        val lean = .4f + .09f * sin(v.clock * .13f)
        val down = sin(lean)
        val level = cos(lean)
        val dot = 3.3f * v.scale * HALO
        var n = 0
        for (swarm in swarms) {
            val picture = lights[(if (lights.size > 3) swarm.color else swarm.few) % lights.size]
            repeat(swarm.count) {
                for (j in 0 until TRAIL) {
                    val slot = n * TRAIL + j
                    val age = (((step - 1 - j) % TRAIL) + due / EVERY) / TRAIL
                    val fade = 1 - age
                    // Old lights drift outward a little and go out.
                    val loose = 1 + age * .07f
                    val x = xs[slot] * loose
                    val y = ys[slot]
                    val z = zs[slot] * loose
                    val near = z * cos - x * sin
                    val side = x * cos + z * sin
                    val lens = 4.2f / (4.2f - near * level - y * down)
                    val half = dot * swarm.size * lens * lens * (.45f + .55f * fade) * (.62f + .5f * glow[slot]) / 2
                    val strength = smooth(0f, .3f, fade) * (.4f + .6f * glow[slot]) * min(1.15f, lens)
                    if (strength < .02f) continue
                    paint.alpha = alpha(strength)
                    val px = v.width / 2 + side * across * lens
                    val py = v.height * .52f - (y * level - near * down) * across * lens
                    box.set(px - half, py - half, px + half, py + half)
                    c.drawBitmap(picture, null, box, paint)
                }
                n++
            }
        }
    }
    // Fewer lights than on a computer, further apart in time.
    private companion object { const val EVERY = 1 / 36f; const val TRAIL = 150 }
}

// Comets thrown out of a turning flower.
private class Spiral : Scene {
    private class Comet(val angle: Float, var age: Float, val life: Float, val far: Float, val quick: Float, val twist: Float, val tone: Int, val size: Float)
    private val comets = ArrayList<Comet>()
    private val kick = Swell(0, 6, 20f, 5f)
    private val whole = Swell(4, 30, 12f, 3f)
    private val usual = FloatArray(BANDS) { .3f }
    private val share = FloatArray(BANDS)
    // Streaks spread evenly around the middle, each on its own way out.
    private val petals = List(120) { (it * 61 % 120 + Random.nextFloat()) / 120 * TURN to Random.nextFloat() }
    private val bulbs = Bulbs()
    private val mist = Bulbs(true)
    private val paint = glowing()
    private val box = RectF()
    private var spin = 0f
    private var flow = 0f
    private var due = 0f

    override fun draw(c: Canvas, v: View) {
        val bass = kick.hear(v.levels, v.dt)
        val loud = whole.hear(v.levels, v.dt)
        spin += v.dt * v.live * (.22f + .5f * loud)
        flow += v.dt * v.live * (.16f + .3f * bass)
        val lights = bulbs.of(v.inks)
        val haze = mist.of(v.inks)
        val plenty = lights.size > 3
        val heart = if (plenty) 0 else 2 % lights.size
        val ring = 1 % lights.size
        val first = if (plenty) 2 else 0

        // Comets leave in the arms of the spiral. Bands that stand out send more.
        var sum = 0f
        for (i in 0 until BANDS) {
            usual[i] = near(usual[i], v.levels[i], .8f, v.dt)
            sum += max(0f, v.levels[i] - usual[i] * .82f).pow(1.4f)
            share[i] = sum
        }
        due = min(26f, due + v.dt * v.live * (20 + 190 * bass * bass + 100 * loud))
        while (due >= 1) {
            due--
            if (comets.size >= MOST) continue
            val pick = Random.nextFloat() * sum
            val band = if (sum > .01f) share.indexOfFirst { it >= pick }.coerceAtLeast(0) else Random.nextInt(BANDS)
            val far = .35f + 1.5f * Random.nextFloat().pow(1.4f) + if (Random.nextFloat() < .26f) 3.6f * Random.nextFloat() else 0f
            comets += Comet(spin + (Random.nextInt(ARMS) + (Random.nextFloat() + Random.nextFloat() - 1) * .42f) / ARMS * TURN, 0f,
                1.1f + far * .22f + Random.nextFloat() * .7f, far * (1.15f + .6f * bass), 1 + Random.nextFloat() * .6f, .85f + Random.nextFloat() * .3f,
                first + ((band / BANDS.toFloat() + (Random.nextFloat() - .5f) * .3f).coerceIn(0f, .999f) * (lights.size - first)).toInt(), .8f + Random.nextFloat() * .8f)
        }

        val cx = v.width / 2
        val cy = v.height / 2
        val small = min(v.width, v.height) * .2f
        val edge = small * (1 + .2f * bass)
        val dot = 3.3f * v.scale * HALO
        fun light(picture: Bitmap, x: Float, y: Float, wide: Float, strength: Float) {
            paint.alpha = alpha(strength)
            box.set(x - wide / 2, y - wide / 2, x + wide / 2, y + wide / 2)
            c.drawBitmap(picture, null, box, paint)
        }
        fun put(tone: Int, angle: Float, r: Float, size: Float, strength: Float) = light(lights[tone], cx + cos(angle) * r, cy + sin(angle) * r, dot * size, strength)

        // A breath of light around the middle.
        light(haze[(first + if (plenty) 1 else 0) % haze.size], cx, cy, edge * 7, .1f * (.6f + .6f * bass))
        light(haze[ring], cx, cy, edge * 3.4f, .16f * (.6f + .6f * bass))
        // Inside: a flower that opens into a turning ring of streaks.
        for ((angle, start) in petals) {
            val at = (start + flow) % 1
            val flower = 1 - smooth(.36f, .5f, at)
            val strength = smooth(0f, .08f, at) * (1 - smooth(.86f, 1f, at)) * (1 - .85f * smooth(.3f, .4f, at) * (1 - smooth(.44f, .54f, at)))
            val long = (.018f + .016f * bass) * (1 + flower * .3f)
            for (j in 0 until 6) {
                val r = at - j * long
                if (r < .03f) break
                put(if (flower > .5f) heart else ring, angle - spin * .8f + ln(r) * (1.25f - flower * .85f), r * edge * .97f, .72f * (1 - j * .09f), strength * (.7f + .4f * bass) * (1 - j * .12f))
            }
        }
        // The line around it trembles with the sound.
        for (i in 0 until 120) {
            val at = abs(i / 120f * 2 - 1) * 127
            val k = at.toInt()
            put(ring, i / 120f * TURN + spin * .3f, edge * (1.03f + (v.wave[k] + (v.wave[min(127, k + 1)] - v.wave[k]) * (at - k)) * .05f), .5f, .7f)
        }
        // Outside: the comets, each with a tail along the way it came.
        val each = comets.iterator()
        while (each.hasNext()) {
            val comet = each.next()
            comet.age += v.dt * v.live
            if (comet.age >= comet.life) { each.remove(); continue }
            val strength = smooth(0f, .07f, comet.age) * (1 - smooth(.45f, 1f, comet.age / comet.life))
            for (j in 0 until 10) {
                val age = comet.age - j * .034f
                if (age < 0) break
                val r = 1.04f + comet.far * (1 - exp(-age * comet.quick))
                put(comet.tone, comet.angle + ln(r) * comet.twist, r * small * (1 + .2f * bass / r), comet.size * if (j > 0) .84f - j * .055f else 1.4f, strength * if (j > 0) .88f - j * .08f else 1f)
            }
        }
    }
    private companion object { const val ARMS = 7; const val MOST = 220 }
}

// Guitars live in these bands, from about 220 Hz to 4 kHz. Kicks are below them
// and cymbals above.
private const val FROM = 10
private const val TO = 25

/** Listens for guitar riffs: how hard they drive, from 0 to 1. */
private class Ear {
    private var peak = .35f
    private var drive = 0f
    fun hear(levels: FloatArray, dt: Float): Float {
        val loud = mean(levels, FROM, TO)
        var top = 0f
        for (i in FROM until TO) top = max(top, levels[i])
        // Distortion fills the gaps between the notes, so all bands are up at once.
        var full = 0
        for (i in FROM until TO) if (levels[i] > top * .7f) full++
        val dense = ((full / (TO - FROM).toFloat() - .3f) / .5f).coerceIn(0f, 1f)
        // Loud is what is loud for this song. A quiet one still gets its moments.
        peak = maxOf(.35f, loud, peak - dt * .012f)
        val push = ((loud / peak - .52f) / .4f).coerceIn(0f, 1f).pow(1.3f) * (.25f + .75f * dense)
        drive = near(drive, push, if (push > drive) 15f else 5f, dt)
        return drive
    }
}

/** Follows how the sound swells and dies away: 0 for its weakest moment lately, 1
 *  for its strongest. A distorted guitar is loud all the time and moves by a few
 *  decibels only, so what counts is the last second and not the whole scale. */
private class Pump(private val from: Int = FROM, private val to: Int = TO) {
    private var now = -50f
    private var high = -50f
    private var low = -50f
    private var peak = -30f
    fun hear(raw: FloatArray, wave: FloatArray, dt: Float): Float {
        var power = 1e-5f
        for (at in wave) power += at * at / wave.size
        // Both in decibels. The bands are full at 0, and empty 54 below.
        now = near(now, (mean(raw, from, to) - 1) * 27 + 5 * log10(power), 60f, dt)
        high = near(high, now, if (now > high) 30f else .8f, dt)
        low = near(low, now, if (now < low) 30f else 1.1f, dt)
        peak = maxOf(-30f, high, peak - dt * .2f)
        val beat = (.38f + (now - (high + low) / 2) / max(2.6f, (high - low) * .74f)).coerceIn(0f, 1f)
        // A quiet part of the song stays smaller than a loud one.
        return beat * beat * (3 - 2 * beat) * (1 - (peak - high) / 20).coerceIn(0f, 1f)
    }
}

// Strands of light that hang loosely, draw together in the gaps and burst with every hit.
private class Riff : Scene {
    private fun deal() = List(COUNT) { it / (COUNT - 1f) }.shuffled()
    private class Strand(val way: Int, val start: Float, val own: Float, var roll: Float, val speed: Float, val tight: Float,
        val late: Int, val rise: Float, val fall: Float, val notes: Pump, val reach: Float, val place: Float) {
        var swell = 0f
        val open = FloatArray(STEPS)
    }
    private val ear = Ear()
    private val pump = Pump()
    private val past = FloatArray(LATE + 1)
    private var torn = 0f
    private var due = 0f
    // Everything moves on without a break. The sound only decides how wide the
    // strands spread and swing and how fast they scroll, so nothing ever jumps.
    private var pace = 0f
    private var drift = Random.nextFloat() * 40
    private var run = Random.nextFloat() * 40
    private var shake = 0f
    // No strand does as the next one. Each has its own speed, reach and waves, comes
    // sooner or later, and is hit at a place of its own, from where the burst runs on.
    private val strands = run {
        val speeds = deal()
        val delays = deal()
        val reaches = deal()
        val places = deal()
        List(COUNT) { i ->
            Strand(if (i % 2 == 1) -1 else 1, Random.nextFloat() * TURN, Random.nextFloat() * TURN, Random.nextFloat() * 20, .55f + .75f * speeds[i],
                1.22f - .4f * speeds[i] + .1f * Random.nextFloat(), (LATE * delays[i]).roundToInt(), 48 - 14 * delays[i], 25 - 9 * delays[i],
                Pump(FROM + (i * 2.4f).roundToInt(), FROM + (i * 2.4f).roundToInt() + 3),
                // The one that comes first swings far wider than the others.
                if (delays[i] == 0f) 1.75f else .55f + .5f * reaches[i], .12f + .76f * places[i])
        }
    }
    private val paint = stroke()
    private var paths = emptyList<Path>()
    /** A wave between a sine and a zigzag: straight flanks with round tips. */
    private fun bent(at: Float) = asin(.86f * sin(at)) / BEND

    override fun draw(c: Canvas, v: View) {
        val dt = v.dt
        torn = near(torn, ear.hear(v.levels, dt), 14f, dt)
        val all = pump.hear(v.raw, v.wave, dt) * (.6f + .4f * torn)
        due += dt
        while (due > 0) { due -= 1 / 120f; past.copyInto(past, 1, 0, LATE); past[0] = all }
        pace = near(pace, torn, 3f, dt)
        drift += dt * v.live * (.3f + .6f * torn)
        run += dt * v.live * (.15f + .55f * torn)
        shake += dt * v.live * (2.4f + 3 * torn) * TURN
        val half = min(v.width * .4f, v.height * .5f)
        if (paths.size != v.inks.size) paths = v.inks.map { Path() }
        paths.forEach { it.rewind() }
        strands.forEachIndexed { s, strand ->
            val own = strand.own
            strand.roll += dt * v.live * (.32f + .55f * pace) * strand.speed
            val want = past[strand.late] * (.58f + .42f * strand.notes.hear(v.raw, v.wave, dt))
            // It bursts open at once and closes a little slower.
            strand.swell = near(strand.swell, want, if (want > strand.swell) strand.rise else strand.fall, dt)
            for (i in 0 until STEPS) strand.open[i] = near(strand.open[i], if (i > 0) strand.open[i - 1] else strand.swell, if (i > 0) 55f else 42f, dt)
            val far = (STEPS - 1) / max(strand.place, 1 - strand.place)
            val path = paths[s % paths.size]
            for (i in 0..POINTS) {
                val at = i / POINTS.toFloat()
                val y = at - strand.roll
                val step = abs(at - strand.place) * far
                val first = min(STEPS - 2, step.toInt())
                val wider = strand.open[first] + (strand.open[first + 1] - strand.open[first]) * (step - first)
                // Where the strand hangs. They part and meet again, in slow bulges.
                val hang = .56f * sin(y * 5.1f + own + drift * .9f * strand.way) + .3f * sin(y * 10.7f - own * 2 - drift * 1.3f) + (s / (COUNT - 1f) - .5f) * .5f
                val bend = 1.5f * sin(y * 7.3f + own * 3 + drift * 1.1f) + .8f * sin(y * 17.9f - own + drift * 1.7f)
                val phase = strand.start + TURN * (y * 12.5f * strand.tight + run * strand.way) + bend
                val size = .64f + .3f * sin(y * 8.3f - own * 2 + drift * 1.9f * strand.way) + .12f * sin(y * 3.1f - shake * .5f + own)
                val warble = 1 + .16f * sin(y * 9 - shake + own)
                val ripple = .2f * sin(phase * 2.3f + own - run * 3) + .06f * sin(y * 210 * strand.tight + own + drift * 5)
                // Drawn together to a cord in the gaps, thrown wide apart by the hits.
                val off = half * (hang * (.07f + .53f * wider * min(1f, strand.reach)) + (bent(phase) + ripple) * size * warble * (.014f + .5f * (wider * strand.reach).pow(1.25f)))
                // The widest swings bend back softly before the edge.
                val x = v.width / 2 * (1 + tanh(off / v.width * 2))
                if (i == 0) path.moveTo(x, 0f) else path.lineTo(x, at * v.height)
            }
        }
        // One path for each color, so strands that touch melt together.
        for ((size, strength) in GLOW) {
            paint.strokeWidth = 3.6f * v.scale * size
            paths.forEachIndexed { i, path -> paint.color = v.inks[i]; paint.alpha = alpha(strength); c.drawPath(path, paint) }
        }
    }
    private companion object {
        const val COUNT = 6
        /** The latest strand comes this many steps of 1/120 second after the first. */
        const val LATE = 17
        /** How many steps a burst takes along a strand. */
        const val STEPS = 5
        const val POINTS = 300
        val BEND = asin(.86f)
        val GLOW = listOf(4.6f to .07f, 2.9f to .16f, 1.8f to .28f, 1f to 1f)
    }
}
