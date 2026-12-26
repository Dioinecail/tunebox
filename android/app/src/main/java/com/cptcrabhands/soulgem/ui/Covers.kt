package com.cptcrabhands.soulgem.ui

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Bitmap
import android.util.LruCache
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.unit.dp
import androidx.palette.graphics.Palette
import com.cptcrabhands.soulgem.data.Track
import com.cptcrabhands.soulgem.data.picture
import com.cptcrabhands.soulgem.data.uri
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.sync.Semaphore
import kotlinx.coroutines.sync.withPermit
import kotlinx.coroutines.withContext

/** Album covers. Android finds them inside the song or beside it and keeps small
 *  copies on disk, so only the ones on screen are held here. */
@SuppressLint("StaticFieldLeak") // Holds the application, which lives as long.
object Covers {
    lateinit var app: Context
    private const val SMALL = 320
    private const val LARGE = 1024
    private val memory = object : LruCache<String, Bitmap>((Runtime.getRuntime().maxMemory() / 6 / 1024).toInt()) {
        override fun sizeOf(key: String, value: Bitmap) = value.byteCount / 1024
    }
    private val none = LruCache<String, Boolean>(4000)
    private val busy = Semaphore(4)

    // The size tells a changed file from the one seen before.
    private fun key(track: Track, large: Boolean) = "${track.mediaId}/${track.size}/$large"
    fun ready(track: Track, large: Boolean): Bitmap? = memory[key(track, large)]

    suspend fun load(track: Track, large: Boolean): Bitmap? {
        val key = key(track, large)
        memory[key]?.let { return it }
        if (track.missing || none[key] == true) return null
        return withContext(Dispatchers.IO) {
            busy.withPermit {
                memory[key] ?: try {
                    val side = if (large) LARGE else SMALL
                    app.picture(track.uri, side).also { memory.put(key, it) }
                } catch (e: CancellationException) {
                    throw e
                } catch (_: Exception) {
                    none.put(key, true)
                    null
                }
            }
        }
    }

    private val palettes = LruCache<String, List<Color>>(200)
    /** The colors a cover is remembered by, strongest first, or none. */
    suspend fun colors(track: Track): List<Color> {
        val key = key(track, false)
        palettes[key]?.let { return it }
        val picture = load(track, false) ?: return emptyList()
        return withContext(Dispatchers.Default) {
            val palette = Palette.from(picture.copy(Bitmap.Config.ARGB_8888, false)).maximumColorCount(16).generate()
            listOfNotNull(palette.vibrantSwatch, palette.lightVibrantSwatch, palette.darkVibrantSwatch, palette.mutedSwatch, palette.lightMutedSwatch, palette.dominantSwatch)
                .map { Color(it.rgb) }.distinct().also { palettes.put(key, it) }
        }
    }
    private val tones = LruCache<String, Color>(200)
    fun toneReady(track: Track): Color? = tones[key(track, false)]
    /** The color that fills most of a cover's lower half, or no color without a cover. */
    suspend fun tone(track: Track): Color {
        toneReady(track)?.let { return it }
        val picture = load(track, false) ?: return Color.Unspecified
        return withContext(Dispatchers.Default) {
            val swatches = Palette.from(picture.copy(Bitmap.Config.ARGB_8888, false)).setRegion(0, picture.height / 2, picture.width, picture.height).clearFilters().maximumColorCount(12).generate().swatches
            // A strong color may fill a little less than a grey one.
            (swatches.maxByOrNull { it.population * (.35f + Color(it.rgb).strength()) }?.let { Color(it.rgb) } ?: Color.Unspecified).also { tones.put(key(track, false), it) }
        }
    }
    fun forget() = none.evictAll()
}

@Composable
fun Cover(track: Track?, modifier: Modifier = Modifier, shape: Shape = RoundedCornerShape(10.dp), large: Boolean = false) {
    val skin = LocalSkin.current
    val first = remember(track, large) { track?.let { Covers.ready(it, large) ?: Covers.ready(it, false) } }
    val picture by produceState(first, track, large) { value = first; if (track != null) value = Covers.load(track, large) ?: first }
    val shown by animateFloatAsState(if (picture != null) 1f else 0f, tween(if (first != null) 0 else 220), label = "cover")
    BoxWithConstraints(modifier.clip(shape).background(skin.raised), Alignment.Center) {
        if (shown < 1f) Icon(Glyph.Music, skin.faint, maxWidth * .36f)
        picture?.let { Image(remember(it) { it.asImageBitmap() }, null, Modifier.fillMaxSize(), alpha = shown, contentScale = ContentScale.Crop) }
    }
}

/** Lets a cover run out into [color] at [end], and shades the edge below the status bar. */
fun melting(color: Color, end: Float): Brush {
    fun at(place: Float, amount: Float) = place to color.copy(alpha = amount)
    return Brush.verticalGradient(at(0f, .5f), at(.17f, 0f), at(.44f, 0f), at(.56f, .13f), at(.67f, .4f), at(.78f, .74f), at(.89f, .95f), at(1f, 1f), endY = end)
}

/** One cover, or four in a square. */
@Composable
fun Collage(tracks: List<Track>, modifier: Modifier = Modifier, shape: Shape = RoundedCornerShape(16.dp)) {
    if (tracks.size < 4) return Cover(tracks.firstOrNull(), modifier, shape)
    val square = RoundedCornerShape(0.dp)
    Column(modifier.clip(shape)) {
        for (row in tracks.take(4).chunked(2)) Row(Modifier.weight(1f)) { for (track in row) Cover(track, Modifier.weight(1f).fillMaxSize(), square) }
    }
}

/** The strongest color of a cover, or the theme's when it has none. */
@Composable
fun tintOf(track: Track?): Color {
    val skin = LocalSkin.current
    val colors by produceState(emptyList<Color>(), track) { value = track?.let { Covers.colors(it) }.orEmpty() }
    return colors.firstOrNull()?.takeIf { skin.vivid > 0 } ?: skin.raised
}
