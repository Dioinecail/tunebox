package com.cptcrabhands.soulgem.ui

import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Matrix
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

private const val THUMB = "M7 10.500V20H4a1 1 0 0 1-1-1v-7.500a1 1 0 0 1 1-1ZM7 10.500 10.800 3c2 0 3.200 1.300 3.200 3.200V9.500h5a2 2 0 0 1 1.900 2.500l-1.600 6.500a2 2 0 0 1-1.900 1.500H7Z"
private const val THUMB_DOWN = "M17 13.500V4h3a1 1 0 0 1 1 1v7.500a1 1 0 0 1-1 1ZM17 13.500 13.200 21c-2 0-3.200-1.300-3.200-3.200V14.500H5a2 2 0 0 1-1.900-2.500l1.600-6.500A2 2 0 0 1 6.600 4H17Z"
private const val HEART = "M12 20.5C5.5 15.8 3 12.4 3 9a4.8 4.8 0 0 1 9-2.3A4.8 4.8 0 0 1 21 9c0 3.4-2.5 6.8-9 11.5Z"

/** The line icons of the Windows app, on a 24 by 24 grid. */
enum class Glyph(data: String, val filled: Boolean = false) {
    Home("M3 11 12 3l9 8v9a1 1 0 0 1-1 1h-5v-7H9v7H4a1 1 0 0 1-1-1Z"),
    Library("M4 4v16M9 4v16M14 4.5l5 15.2M4 4h5M4 20h5"),
    Wave("M3 12c2-7 4-7 6 0s4 7 6 0 4-7 6 0"),
    Open("M14 4h6v6m0-6-9 9M19 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1h5"),
    Left("M15 6l-6 6 6 6"),
    Back("M20 12H4m7-7-7 7 7 7"),
    Mix("M9 5.5a6.5 6.5 0 1 0 0 13a6.5 6.5 0 1 0 0-13M15 5.5a6.5 6.5 0 1 0 0 13a6.5 6.5 0 1 0 0-13"),
    Grid("M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z"),
    List("M3 5h2m4 0h12M3 12h2m4 0h12M3 19h2m4 0h12"),
    Playlists("M3 5h18M3 11h10M3 17h7m9-7v8a3 3 0 1 1-3-3h3m0-5 3 1"),
    Grip("M4 9.500h16M4 14.500h16"),
    Artist("M16 8a4 4 0 1 1-8 0 4 4 0 1 1 8 0M4 21v-1a8 6 0 0 1 16 0v1"),
    Album("M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M15 12a3 3 0 1 1-6 0 3 3 0 1 1 6 0"),
    Genre("M3 4h9l9 9-8 8-10-10ZM8 8h.1"),
    Right("M9 6l6 6-6 6"),
    Eq("M4 8v8M9 4v16M14 10v4M19 6v12"),
    Next("M5 5v14l11-7ZM19 5v14"),
    Prev("M19 5v14L8 12ZM5 5v14"),
    Shuffle("M3 6h2c6 0 7 12 13 12h3m-3-3 3 3-3 3M3 18h2q3 0 5-3M14 9q2-3 4-3h3m-3-3 3 3-3 3"),
    Repeat("M17 2l3 3-3 3M20 5H7a4 4 0 0 0-4 4v3m4 10-3-3 3-3m-3 3h13a4 4 0 0 0 4-4v-3"),
    Queue("M3 5h18M3 11h11M3 17h8m5-3v7l6-3.5Z"),
    Up("M6 15l6-6 6 6"),
    Down("M6 9l6 6 6-6"),
    More("M4 12h1m6 0h1m6 0h1"),
    Menu("M4 6.5h16M4 12h16M4 17.5h16"),
    Eye("M2 12c2.6-4.6 6-7 10-7s7.4 2.4 10 7c-2.6 4.6-6 7-10 7s-7.4-2.4-10-7ZM15 12a3 3 0 1 1-6 0 3 3 0 1 1 6 0"),
    Like(THUMB),
    Liked(THUMB, true),
    Dislike(THUMB_DOWN),
    Disliked(THUMB_DOWN, true),
    Quote("M10 7H5a1 1 0 0 0-1 1v5h5c0 2-1 3.2-3 4l.8 1.2C9.700 17.200 11 15 11 12V8a1 1 0 0 0-1-1ZM19.500 7h-5a1 1 0 0 0-1 1v5h5c0 2-1 3.2-3 4l.8 1.2c2.900-1 4.200-3.200 4.200-6.200V8a1 1 0 0 0-1-1Z", true),
    Save("M3 6h14M3 11.500h9M3 17h7M17 11.500v8M13 15.500h8"),
    Heart(HEART),
    Hearted(HEART, true),
    Play("M6 4v16l14-8Z", true),
    Pause("M6 4v16h4V4ZM14 4v16h4V4Z", true),
    Info("M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M12 11v5m0-9v.5"),
    Folder("M3 6a2 2 0 0 1 2-2h5l2 3h7a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z"),
    Add("M12 5v14M5 12h14"),
    Music("M9 17V5l11-2v12M9 9l11-2M9 17a3 3 0 1 1-3-3h3M20 15a3 3 0 1 1-3-3h3"),
    Refresh("M20 11a8 8 0 0 0-14-5L3 9m0-5v5h5m-4 4a8 8 0 0 0 14 5l3-3m0 5v-5h-5"),
    Settings("M3 6h4m4 0h10M3 18h10m4 0h4M7 6a2 2 0 1 0 4 0 2 2 0 1 0-4 0M13 18a2 2 0 1 0 4 0 2 2 0 1 0-4 0"),
    Close("M6 6l12 12M6 18 18 6"),
    Search("M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0m-2 5 6 6"),
    Lyrics("M4 4h16v12h-9l-4 4v-4H4ZM8 8.5h8M8 12h5"),
    Edit("M4 20l1-4L16 5l3 3L8 19ZM14 7l3 3"),
    Trash("M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5"),
    Export("M12 15V4m-4 4 4-4 4 4M5 14v5h14v-5"),
    Import("M12 4v11m-4-4 4 4 4-4M5 14v5h14v-5"),
    Check("M5 13l4 4L19 7"),
    Person("M16 8a4 4 0 1 1-8 0 4 4 0 1 1 8 0M4 21c0-5 4-7 8-7s8 2 8 7"),
    Expand("M14 4h6v6M20 4l-7 7M10 20H4v-6M4 20l7-7"),
    Flame("M12 3c1 4 6 6 6 11a6 6 0 0 1-12 0c0-3 2-4 2.5-6.5 1 1 2 1.5 2 3C12 9 12.5 6 12 3Z"),
    Clock("M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M12 7v5l3 2");

    val path: Path by lazy { PathParser().parsePathString(data).toPath() }
}

@Composable
fun Icon(glyph: Glyph, color: Color = LocalSkin.current.text, size: Dp = 20.dp, modifier: Modifier = Modifier) {
    Spacer(modifier.size(size).drawWithCache {
        val factor = this.size.width / 24f
        val path = glyph.path.sized(factor)
        val line = Stroke(1.8f * factor, cap = StrokeCap.Round, join = StrokeJoin.Round)
        onDrawBehind {
            drawPath(path, color, style = line)
            if (glyph.filled) drawPath(path, color)
        }
    })
}

/** A larger copy. Scaling the canvas instead looks blurry before Android 9. */
fun Path.sized(factor: Float): Path {
    val from = this
    return Path().apply { addPath(from); transform(Matrix().apply { scale(factor, factor) }) }
}
