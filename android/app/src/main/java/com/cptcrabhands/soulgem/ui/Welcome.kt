package com.cptcrabhands.soulgem.ui

import android.content.Intent
import android.net.Uri
import android.provider.Settings.ACTION_APPLICATION_DETAILS_SETTINGS
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.cptcrabhands.soulgem.data.Library
import com.cptcrabhands.soulgem.data.ScanState
import com.cptcrabhands.soulgem.data.Settings
import com.cptcrabhands.soulgem.data.songs

/** Asks for the music on the phone, then shows it coming in. */
@Composable
fun Welcome(allowed: Boolean) {
    val skin = LocalSkin.current
    val context = LocalContext.current
    val scan by Library.scan.collectAsStateWithLifecycle()
    // Android stops showing its prompt after it was declined twice.
    var declined by rememberSaveable { mutableStateOf(false) }
    val ask = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        declined = !granted
        Library.checkAccess()
    }
    val busy = allowed && (scan is ScanState.Running || scan is ScanState.Idle)
    Column(Modifier.fillMaxSize().systemBarsPadding().verticalScroll(rememberScrollState()).padding(30.dp), Arrangement.Center, Alignment.CenterHorizontally) {
        Box(Modifier.size(190.dp), Alignment.Center) {
            val angle = turning(busy)
            Canvas(Modifier.fillMaxSize()) {
                val r = size.minDimension / 2
                if (busy) {
                    drawCircle(Color(0xFF0B0C12), r)
                    var ring = .5f
                    while (ring < 1) { drawCircle(Color(0x18FFFFFF), r * ring, style = Stroke(1.5f)); ring += .05f }
                    drawArc(skin.sweep, angle.floatValue, 80f, false, style = Stroke(r * .05f, cap = androidx.compose.ui.graphics.StrokeCap.Round), topLeft = androidx.compose.ui.geometry.Offset(r * .05f, r * .05f),
                        size = androidx.compose.ui.geometry.Size(r * 1.9f, r * 1.9f))
                }
            }
            Gem(Modifier.size(if (busy) 88.dp else 150.dp))
        }
        Spacer(Modifier.height(26.dp))
        val (title, text) = when {
            !allowed -> "Bring your music in" to "Soulgem can look through this phone and its memory card for songs, in every folder at once. Android will ask you to allow it."
            busy -> "Looking for music" to ((scan as? ScanState.Running)?.found?.takeIf { it > 0 }?.let { "${songs(it)} so far" } ?: "This only takes a moment.")
            scan is ScanState.Failed -> "The scan didn’t finish" to "Something went wrong while reading Android’s list of music files."
            else -> "No music here yet" to "Copy songs to this phone, to Music, Download, Documents or any other folder. They show up here by themselves."
        }
        Text(title, color = skin.text, style = Type.hero, textAlign = TextAlign.Center)
        Spacer(Modifier.height(12.dp))
        Text(text, color = skin.muted, style = Type.text, textAlign = TextAlign.Center)
        Spacer(Modifier.height(26.dp))
        if (!allowed) {
            Pill("Scan this phone", Glyph.Search, main = true) { ask.launch(Library.PERMISSION) }
            Spacer(Modifier.height(14.dp))
            if (declined) {
                Text("Without access there is nothing to play. If Android no longer asks, allow “Music and audio” in its settings.", Modifier.fillMaxWidth().padding(bottom = 12.dp), skin.muted, style = Type.small, textAlign = TextAlign.Center)
                Pill("Open settings", Glyph.Settings) { context.startActivity(Intent(ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", context.packageName, null))) }
            } else Text("Your music and listening history stay on this phone.", color = skin.muted, style = Type.small, textAlign = TextAlign.Center)
        } else if (!busy) {
            Pill("Scan again", Glyph.Refresh, main = true) { Library.rescan(thorough = true) }
            val short = (scan as? ScanState.Done)?.short ?: 0
            if (short > 0) {
                Spacer(Modifier.height(14.dp))
                Text("${songs(short)} under ${Settings.leastSeconds.value} seconds left out.", color = skin.muted, style = Type.small)
                Spacer(Modifier.height(8.dp))
                Pill("Include them") { Settings.leastSeconds.set(0); Library.rescan() }
            }
        }
    }
}
