package com.cptcrabhands.soulgem.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.drag
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.cptcrabhands.soulgem.play.Bank
import com.cptcrabhands.soulgem.play.Eq
import com.cptcrabhands.soulgem.play.EqCurve
import com.cptcrabhands.soulgem.play.PassFilter
import kotlinx.coroutines.delay
import kotlin.math.abs
import kotlin.math.log10
import kotlin.math.pow
import kotlin.math.roundToInt

private const val RATE = 48_000
private const val REACH = 15f
/** 20 Hz to 20 kHz on a scale from 0 to 1 and back. */
private fun place(hz: Float) = log10(hz / 20) / 3
private fun hz(place: Float) = (20 * 10f.pow(place * 3)).roundToInt().coerceIn(20, 20_000)
private fun <T> List<T>.with(at: Int, value: T) = mapIndexed { i, old -> if (i == at) value else old }
private fun shownHz(hz: Int) = if (hz >= 1000) "%.1f kHz".format(hz / 1000f).replace(".0", "") else "$hz Hz"
private fun shownDb(db: Double) = "%+.1f dB".format(db)
private fun step(value: Double, size: Double) = (value / size).roundToInt() * size

@Composable
fun EqualizerScreen() {
    val skin = LocalSkin.current
    val state by Eq.state.collectAsStateWithLifecycle()
    val profiles by Eq.profiles.collectAsStateWithLifecycle()
    val curve = state.curve
    var band by rememberSaveable { mutableIntStateOf(4) }
    var naming by remember { mutableStateOf(false) }
    var clipped by remember { mutableStateOf(false) }
    LaunchedEffect(Unit) { while (true) { clipped = System.nanoTime() - Eq.clippedAt < 1_500_000_000 && Eq.clippedAt != 0L; delay(200) } }
    if (naming) NameDialog("Save profile", state.profile.orEmpty(), "Save", { naming = false }) { naming = false; Eq.save(it) }
    Column(Modifier.fillMaxSize()) {
        TopBar("Equalizer") { Switch(state.on, Eq::turn, Modifier.padding(end = 10.dp).semantics { contentDescription = "Equalizer" }) }
        Column(Modifier.verticalScroll(rememberScrollState()).padding(horizontal = GUTTER).padding(bottom = 26.dp), Arrangement.spacedBy(14.dp)) {
            Graph(curve, state.on, band, { band = it }, Eq::change)
            Text("Drag a dot up or down for loudness and sideways for its frequency.", color = skin.muted, style = Type.small)
            Card("Band ${band + 1}", "${shownHz(curve.hz[band])} · ${shownDb(curve.gains[band])}") {
                Dial("Gain", shownDb(curve.gains[band]), ((curve.gains[band] + 12) / 24).toFloat()) { Eq.change(curve.copy(gains = curve.gains.with(band, step(it * 24.0 - 12, .5)))) }
                Dial("Frequency", shownHz(curve.hz[band]), place(curve.hz[band].toFloat())) { Eq.change(curve.copy(hz = curve.hz.with(band, hz(it)))) }
                // Low Q spreads a change over more frequencies.
                Dial("Q", "%.2f".format(curve.q[band]), log10(curve.q[band].toFloat() * 10) / 2) { Eq.change(curve.copy(q = curve.q.with(band, (10f.pow(it * 2) / 10).toDouble().coerceIn(.1, 10.0)))) }
            }
            Card("Preamp", if (clipped) "Too loud. Lower it a little." else shownDb(curve.preamp), warn = clipped) {
                Dial("Preamp", null, ((curve.preamp + 24) / 36).toFloat()) { Eq.change(curve.copy(preamp = step(it * 36.0 - 24, .5))) }
            }
            Cutoff("High-pass", "Cuts what is below", curve.highpass) { Eq.change(curve.copy(highpass = it)) }
            Cutoff("Low-pass", "Cuts what is above", curve.lowpass) { Eq.change(curve.copy(lowpass = it)) }
            Text("Profiles", Modifier.padding(top = 8.dp), skin.text, style = Type.head)
            if (profiles.isNotEmpty()) Row(Modifier.horizontalScroll(rememberScrollState()), Arrangement.spacedBy(8.dp)) {
                for ((name, saved) in profiles) Pill(if (name == state.profile && saved != curve) "$name •" else name, main = name == state.profile) { Eq.use(name) }
            }
            Row(Modifier.horizontalScroll(rememberScrollState()), Arrangement.spacedBy(8.dp)) {
                Pill("Save as…", Glyph.Add) { naming = true }
                Pill("Reset to flat", Glyph.Refresh, onClick = Eq::reset)
                state.profile?.let { name -> Pill("Delete “$name”", Glyph.Trash) { Eq.delete(name) } }
            }
        }
    }
}

@Composable
private fun Card(title: String, note: String, warn: Boolean = false, content: @Composable () -> Unit) {
    val skin = LocalSkin.current
    Column(Modifier.fillMaxWidth().clip(RoundedCornerShape(22.dp)).background(skin.surface).padding(16.dp, 14.dp)) {
        Row(Modifier.fillMaxWidth(), Arrangement.SpaceBetween, Alignment.Bottom) {
            Text(title, color = skin.text, style = Type.head)
            Text(note, color = if (warn) skin.live else skin.muted, style = Type.digits)
        }
        content()
    }
}

@Composable
private fun Dial(name: String, value: String?, at: Float, change: (Float) -> Unit) {
    val skin = LocalSkin.current
    if (value != null) Row(Modifier.fillMaxWidth().padding(top = 8.dp), Arrangement.SpaceBetween) {
        Text(name, color = skin.muted, style = Type.small)
        Text(value, color = skin.text, style = Type.digits)
    }
    GlowBar(at, name, state = value, change = change)
}

@Composable
private fun Cutoff(name: String, note: String, filter: PassFilter, change: (PassFilter) -> Unit) {
    val skin = LocalSkin.current
    Column(Modifier.fillMaxWidth().clip(RoundedCornerShape(22.dp)).background(skin.surface).padding(16.dp, 8.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Text(name, color = skin.text, style = Type.name)
                Text("$note ${shownHz(filter.hz)}", color = skin.muted, style = Type.small)
            }
            Switch(filter.on, { change(filter.copy(on = it)) }, Modifier.semantics { contentDescription = name })
        }
        if (filter.on) {
            Dial("Cutoff", shownHz(filter.hz), place(filter.hz.toFloat())) { change(filter.copy(hz = hz(it))) }
            Dial("Resonance", "%.1f dB".format(filter.q), ((filter.q - .1) / 9.9).toFloat()) { change(filter.copy(q = (.1 + it * 9.9).coerceIn(.1, 10.0))) }
        }
    }
}

/** The combined response of everything, with a dot for each band. */
@Composable
private fun Graph(curve: EqCurve, on: Boolean, band: Int, pick: (Int) -> Unit, change: (EqCurve) -> Unit) {
    val skin = LocalSkin.current
    val latest by rememberUpdatedState(curve)
    val changed by rememberUpdatedState(change)
    val picked by rememberUpdatedState(pick)
    val bank = remember(curve) { Bank(RATE, curve, 1) }
    Canvas(Modifier.fillMaxWidth().height(240.dp).clip(RoundedCornerShape(22.dp)).background(skin.surface).semantics {
        contentDescription = "Equalizer curve. The bands can also be set with the sliders below."
    }.pointerInput(Unit) {
        val gutter = 14.dp.toPx()
        val wide = size.width - gutter * 2
        awaitEachGesture {
            val down = awaitFirstDown()
            down.consume()
            fun x(i: Int) = gutter + place(latest.hz[i].toFloat()) * wide
            fun y(i: Int) = size.height * (.5f - latest.gains[i].toFloat() / REACH / 2)
            // Fingers are wide: take the nearest dot, mostly by where it is sideways.
            val held = (0 until 10).minByOrNull { abs(x(it) - down.position.x) + abs(y(it) - down.position.y) * .4f }!!
            picked(held)
            var at = Offset(x(held), y(held))
            drag(down.id) { move ->
                at += move.position - move.previousPosition
                move.consume()
                changed(latest.copy(hz = latest.hz.with(held, hz(((at.x - gutter) / wide).coerceIn(0f, 1f))),
                    gains = latest.gains.with(held, step(((.5 - at.y / size.height) * 2 * REACH).coerceIn(-12.0, 12.0), .1))))
            }
        }
    }) {
        val gutter = 14.dp.toPx()
        val wide = size.width - gutter * 2
        fun y(db: Double) = size.height * (.5f - (db / REACH / 2).toFloat())
        for (db in listOf(-12.0, -6.0, 0.0, 6.0, 12.0)) drawLine(skin.line, Offset(0f, y(db)), Offset(size.width, y(db)), if (db == 0.0) 2f else 1f)
        for (hz in listOf(100f, 1000f, 10_000f)) (gutter + place(hz) * wide).let { drawLine(skin.line, Offset(it, 0f), Offset(it, size.height)) }
        val line = Path()
        for (i in 0..160) {
            val at = i / 160f
            val point = y(bank.response(20 * 10.0.pow(at * 3.0), RATE).coerceIn(-40.0, 40.0))
            if (i == 0) line.moveTo(gutter, point) else line.lineTo(gutter + at * wide, point)
        }
        drawPath(line, skin.sweep, if (on) 1f else .4f, Stroke(3.dp.toPx()))
        for (i in 0 until 10) {
            val center = Offset(gutter + place(curve.hz[i].toFloat()) * wide, y(curve.gains[i]))
            if (i == band) drawCircle(skin.text.copy(alpha = .2f), 15.dp.toPx(), center)
            drawCircle(if (i == band) skin.accent else skin.text, (if (i == band) 7 else 5).dp.toPx(), center)
        }
    }
}
