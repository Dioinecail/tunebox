package com.cptcrabhands.soulgem.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.TileMode
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.vector.PathParser
import com.cptcrabhands.soulgem.data.Track

/** A picture disc: the cover pressed into a record that turns while it plays. */
@Composable
fun Record(track: Track?, playing: Boolean, modifier: Modifier = Modifier, large: Boolean = false) {
    val angle = turning(playing)
    val hole = LocalSkin.current.bg
    Box(modifier.aspectRatio(1f)) {
        Cover(track, Modifier.fillMaxSize().graphicsLayer { rotationZ = angle.floatValue }, CircleShape, large)
        // The light stays put while the record turns beneath it.
        Canvas(Modifier.fillMaxSize()) {
            val r = size.minDimension / 2
            val fine = Stroke(r / 260)
            drawCircle(Brush.radialGradient(0f to Color(0x38000000), .45f to Color.Transparent, 1f to Color.Transparent, radius = r * .021f, tileMode = TileMode.Repeated))
            for (gap in listOf(.22f, .455f, .585f, .74f)) drawCircle(Color(0x50000000), r * gap, style = Stroke(r / 90))
            // Not quite a full turn: the ends of the gradient would show as a line.
            drawArc(Brush.sweepGradient(0f to Color.Transparent, .06f to Color(0x30FFFFFF), .13f to Color.Transparent, .5f to Color.Transparent, .58f to Color(0x20FFFFFF), .66f to Color.Transparent, 1f to Color.Transparent), 2f, 356f, true)
            drawCircle(Color(0x90000000), r * .985f, style = Stroke(r * .02f))
            drawCircle(Color(0x38FFFFFF), r * .997f, style = Stroke(r * .006f))
            drawCircle(Color(0x66000000), r * .1f)
            drawCircle(hole, r * .045f)
            drawCircle(Color(0x40FFFFFF), r * .045f, style = fine)
        }
    }
}

private fun path(data: String): Path = PathParser().parsePathString(data).toPath()
private val bars by lazy {
    listOf("M2 13.1 6.24 8.25V18.25Z", "M7.94 5.21 9 4h3.18v20.36L7.94 19.21Z", "M13.88 5.1h4.24v22.43L16 30.1 13.88 27.53Z", "M19.82 4H23l1.06 1.21v14L19.82 24.36Z", "M30 13.1 25.76 8.25V18.25Z").map(::path)
}
private val pulse by lazy { path("M-1 12.31 2 13.1 9.05 14.95 10.1 10.8 11.15 15.25 14.35 16.3 16 21.7 17.65 16.3 20.85 15.25 21.9 10.8 22.95 14.95 30 13.1 33 12.31") }

/** The color halfway around the color wheel, which stays as bright as the two. */
private fun between(a: Color, b: Color): Color {
    val x = FloatArray(3).also { android.graphics.Color.colorToHSV(a.toArgb(), it) }
    val y = FloatArray(3).also { android.graphics.Color.colorToHSV(b.toArgb(), it) }
    // Grey has no hue of its own.
    if (x[1] < .05f) x[0] = y[0]
    if (y[1] < .05f) y[0] = x[0]
    val way = (y[0] - x[0] + 540) % 360 - 180
    return Color.hsv((x[0] + way / 2 + 360) % 360, (x[1] + y[1]) / 2, (x[2] + y[2]) / 2)
}

/** The Soulgem mark: a cut gem made of level bars with a pulse running through it. */
@Composable
fun Gem(modifier: Modifier = Modifier) {
    val skin = LocalSkin.current
    val colors = listOf(skin.accent, between(skin.accent, skin.primary), skin.primary, between(skin.primary, skin.secondary), skin.secondary)
    Canvas(modifier.aspectRatio(1f).graphicsLayer { compositingStrategy = androidx.compose.ui.graphics.CompositingStrategy.Offscreen }) {
        val factor = size.width / 32
        bars.forEachIndexed { i, bar -> drawPath(bar.sized(factor), colors[i]) }
        drawPath(pulse.sized(factor), Color.Black, style = Stroke(1.3f * factor), blendMode = androidx.compose.ui.graphics.BlendMode.Clear)
    }
}
