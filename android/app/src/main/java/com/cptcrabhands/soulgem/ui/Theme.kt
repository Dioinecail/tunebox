@file:OptIn(ExperimentalTextApi::class)

package com.cptcrabhands.soulgem.ui

import android.os.Build
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.text.ExperimentalTextApi
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontVariation
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import androidx.core.graphics.ColorUtils
import com.cptcrabhands.soulgem.R

/** The colors of a theme. Most are mixed from the first five. */
data class Skin(
    val id: String, val name: String, val light: Boolean,
    val bg: Color, val primary: Color, val secondary: Color, val accent: Color, val text: Color,
    val onPrimary: Color, val onAccent: Color,
    /** Primary and accent as they are used for text. */
    val link: Color, val live: Color,
    val muted: Color, val faint: Color, val surface: Color, val raised: Color, val field: Color, val line: Color,
    val glow: List<Color>,
    /** What the visualizers use. */
    val inks: List<Color>,
    /** How much color panels take from album covers. */
    val vivid: Float,
) {
    val sweep get() = Brush.horizontalGradient(0f to glow[0], .48f to glow[1], 1f to glow[2])
}

private fun c(hex: Long) = Color(0xFF000000 or hex)
private val INK = c(0x05070D)
private val WHITE = Color.White

private fun skin(
    id: String, name: String, primary: Long, secondary: Long, accent: Long, bg: Long = 0x0B0B0C, text: Long = 0xF3F5FB, light: Boolean = false,
    onPrimary: Color = INK, onAccent: Color = INK, link: Long = primary, live: Long = accent, tone: Long = primary,
    muted: Long? = null, faint: Long? = null, surface: Long? = null, raised: Long? = null, field: Long? = null,
    glow: List<Long> = listOf(accent, primary, secondary), inks: List<Long> = listOf(primary, secondary, accent), vivid: Float = 1f,
): Skin {
    val ground = c(bg)
    fun mix(to: Long, amount: Float) = lerp(ground, c(to), amount)
    return Skin(id, name, light, ground, c(primary), c(secondary), c(accent), c(text), onPrimary, onAccent, c(link), c(live),
        muted?.let(::c) ?: mix(text, .66f), faint?.let(::c) ?: mix(text, .52f), surface?.let(::c) ?: mix(tone, .07f),
        raised?.let(::c) ?: mix(tone, .14f), field?.let(::c) ?: mix(tone, .1f), mix(text, .14f), glow.map(::c), inks.map(::c), vivid)
}

/** The same themes as on Windows. */
val skins = listOf(
    skin("Default", "Soulgem", 0x5B8CFF, 0xFF4D7A, 0xD4FF4F),
    skin("Mono", "Monochrome", 0xF2F2F2, 0x8A8A8A, 0xFFFFFF, 0x0A0A0A, 0xF8F8F8, tone = 0xFFFFFF, glow = listOf(0xFFFFFF, 0xA6A6A6, 0x4D4D4D), inks = listOf(0xC4C4C4, 0x6E6E6E, 0xF2F2F2), vivid = 0f),
    skin("Mint", "Mint", 0x3FE0B0, 0x7C9BFF, 0xFFE45C),
    skin("Amber", "Amber", 0xFFB347, 0xFF5A4F, 0x6FE7FF),
    skin("Lilac", "Lilac", 0xB79BFF, 0xFF6FB5, 0x7CF5D8),
    skin("Navy", "Navy", 0x26ADCF, 0x4F74D9, 0x26ADCF, 0x202740, 0xF5F6F3, link = 0x35B6D7, live = 0x35B6D7, muted = 0xA6B0AC, faint = 0x969F9F, surface = 0x293048, field = 0x2D344B, raised = 0x343A51),
    skin("Clay", "Clay", 0xFFE08A, 0x7AD3FF, 0xFF6B4A, 0x39352F, live = 0xF9AD9F, muted = 0xBEBEC1, faint = 0xBEBEC0, surface = 0x453F34, field = 0x4B4437, raised = 0x534B3B),
    skin("Paper", "Paper", 0xD1495B, 0xEDAE49, 0x00798C, 0xF4EFE6, 0x0D0E12, true, onAccent = WHITE, link = 0xA23B49, live = 0x026878, muted = 0x5C5B5A, faint = 0x5D5C5B, surface = 0xF2E5DE, field = 0xF1E0D9, raised = 0xEFD9D4),
    skin("Sky", "Sky", 0x2359B7, 0x38B6D9, 0xD9480F, 0xF3F7FF, 0x0D0E12, true, onPrimary = WHITE, live = 0xB03C10, muted = 0x5B5D63, faint = 0x5F6167, surface = 0xE9EEF8, field = 0xE4E9F4, raised = 0xDDE4F0),
    skin("Linen", "Linen", 0x994322, 0xE8A13A, 0x1F6F78, 0xFFF8EC, 0x0D0E12, true, onPrimary = WHITE, onAccent = WHITE, live = 0x1E6B74, muted = 0x5F5E5C, faint = 0x636160, surface = 0xF7EFE3, field = 0xF3EADD, raised = 0xEEE3D7),
    skin("Sage", "Sage", 0x12684F, 0x9ACB5B, 0xB8435A, 0xF1FAF4, 0x0D0E12, true, onPrimary = WHITE, onAccent = WHITE, live = 0xAA3F54, muted = 0x5B5E5F, faint = 0x5E6262, surface = 0xE7F1EB, field = 0xE1EDE6, raised = 0xDBE7E1),
    skin("YouTube", "YouTube Music", 0xFFFFFF, 0xFF7D92, 0xE6002E, 0x030303, 0xFFFFFF, onAccent = WHITE, live = 0xFF5C78, tone = 0xFFFFFF, glow = listOf(0xFF8095, 0xFF0033, 0x7A0019), inks = listOf(0xFF0033, 0xA3123A, 0xFF8A5C)),
    skin("Spotify", "Spotify", 0x1ED760, 0x2BB8A3, 0x1ED760, 0x121212, 0xFFFFFF, tone = 0xFFFFFF, glow = listOf(0xB9FFD2, 0x1ED760, 0x0A7A3C), inks = listOf(0x1ED760, 0x0D8F7F, 0x9BE86B)),
    skin("Apple", "Apple Music", 0xE0203F, 0xB659EE, 0xE0203F, 0x1A1A1C, 0xFFFFFF, onPrimary = WHITE, onAccent = WHITE, link = 0xFF7F92, live = 0xFF7F92, tone = 0xFFFFFF, glow = listOf(0xFF9FAE, 0xFA2D48, 0xA844E8), inks = listOf(0xFA2D48, 0xA23FE0, 0xFF8A5C)),
    skin("SoundCloud", "SoundCloud", 0xFF5A0A, 0xFFA726, 0xFF5A0A, 0x111111, 0xFFFFFF, link = 0xFF7A38, live = 0xFF7A38, tone = 0xFFFFFF, glow = listOf(0xFFC247, 0xFF5500, 0xD61447), inks = listOf(0xFF5500, 0xD61447, 0xFFB02E)),
    skin("Winamp", "Winamp", 0x2FE04A, 0xF0492E, 0xF2C53D, 0x13131F, 0xF0FAF0, tone = 0x8F8FD6, glow = listOf(0x2FE04A, 0xF2C53D, 0xF0492E), inks = listOf(0x2FE04A, 0xF0492E, 0xF2C53D)),
)
/** How much of a color is not grey. HSL calls an almost white one strong. */
fun Color.strength() = maxOf(red, green, blue).let { if (it == 0f) 0f else (it - minOf(red, green, blue)) / it }

/** This theme on the color of a cover, made deep or pale enough to read on. */
fun Skin.on(cover: Color): Skin {
    val tone = FloatArray(3).also { ColorUtils.colorToHSL(cover.toArgb(), it) }
    tone[1] = if (vivid == 0f) 0f else minOf(tone[1], cover.strength() * 1.2f, if (light) .5f else .62f)
    // A dark theme stays dark, however bright the cover is.
    tone[2] = if (light) tone[2].coerceIn(.88f, .93f) else tone[2].coerceIn(.055f, .13f)
    fun ground() = Color(ColorUtils.HSLToColor(tone))
    fun reads(color: Color, least: Double) = ColorUtils.calculateContrast(color.toArgb(), ground().toArgb()) >= least
    while (!reads(text, 10.0) && tone[2] in .01f.. .99f) tone[2] += if (light) .01f else -.01f
    val bg = ground()
    fun mix(amount: Float) = lerp(bg, text, amount)
    return Skin(id, name, light, bg, primary, secondary, accent, text, onPrimary, onAccent, text, if (reads(live, 4.5)) live else text,
        mix(.72f), mix(.55f), mix(.07f), mix(.13f), mix(.1f), mix(.16f), glow, inks, vivid)
}

/** A dark version of a light theme for the visualizers, which are made of light. */
fun Skin.night(): Skin = if (!light) this else skins[0].on(bg).copy(inks = inks, vivid = vivid)

fun skinOf(id: String) = skins.find { it.id == id } ?: skins[0]

val LocalSkin = staticCompositionLocalOf { skins[0] }

// Android 7 cannot vary a font, so each style also comes as a file of its own.
private fun archivo(weight: Int, width: Float, fixed: Int) = if (Build.VERSION.SDK_INT < 26) Font(fixed, FontWeight(weight)) else Font(R.font.archivo, FontWeight(weight),
    variationSettings = FontVariation.Settings(FontVariation.weight(weight), FontVariation.width(width)))
private val body = FontFamily(archivo(450, 100f, R.font.archivo_text), archivo(560, 100f, R.font.archivo_label), archivo(680, 100f, R.font.archivo_name))
private val wide = FontFamily(archivo(760, 118f, R.font.archivo_title), archivo(840, 118f, R.font.archivo_hero))

object Type {
    val hero = TextStyle(fontFamily = wide, fontWeight = FontWeight(840), fontSize = 33.sp, lineHeight = 36.sp, letterSpacing = (-.035).em)
    val title = TextStyle(fontFamily = wide, fontWeight = FontWeight(760), fontSize = 24.sp, lineHeight = 28.sp, letterSpacing = (-.022).em)
    val head = TextStyle(fontFamily = wide, fontWeight = FontWeight(760), fontSize = 18.sp, lineHeight = 22.sp, letterSpacing = (-.02).em)
    val name = TextStyle(fontFamily = body, fontWeight = FontWeight(680), fontSize = 15.sp, lineHeight = 20.sp)
    val text = TextStyle(fontFamily = body, fontWeight = FontWeight(450), fontSize = 15.sp, lineHeight = 21.sp)
    val label = TextStyle(fontFamily = body, fontWeight = FontWeight(560), fontSize = 14.sp, lineHeight = 18.sp)
    val small = TextStyle(fontFamily = body, fontWeight = FontWeight(450), fontSize = 13.sp, lineHeight = 17.sp)
    /** Digits of equal width, so times don't wobble. */
    val digits = small.copy(fontFeatureSettings = "tnum")
}

@Composable
fun SoulgemTheme(skin: Skin, content: @Composable () -> Unit) {
    val scheme = remember(skin) {
        (if (skin.light) lightColorScheme() else darkColorScheme()).copy(
            primary = skin.primary, onPrimary = skin.onPrimary, secondary = skin.secondary, tertiary = skin.accent, onTertiary = skin.onAccent,
            background = skin.bg, onBackground = skin.text, surface = skin.bg, onSurface = skin.text, surfaceVariant = skin.raised, onSurfaceVariant = skin.muted,
            surfaceTint = Color.Transparent, surfaceContainer = skin.surface, surfaceContainerLow = skin.surface, surfaceContainerHigh = skin.raised,
            surfaceContainerHighest = skin.raised, outline = skin.faint, outlineVariant = skin.line, primaryContainer = skin.raised, onPrimaryContainer = skin.text,
            secondaryContainer = skin.raised, onSecondaryContainer = skin.text,
        )
    }
    CompositionLocalProvider(LocalSkin provides skin) {
        MaterialTheme(colorScheme = scheme, typography = MaterialTheme.typography.copy(
            bodyLarge = Type.text, bodyMedium = Type.text, bodySmall = Type.small, labelLarge = Type.label, titleLarge = Type.title, titleMedium = Type.head, headlineSmall = Type.title),
            content = content)
    }
}
