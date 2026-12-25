package com.cptcrabhands.soulgem.ui

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.cptcrabhands.soulgem.data.Library
import com.cptcrabhands.soulgem.data.Track
import com.cptcrabhands.soulgem.data.shownArtist
import com.cptcrabhands.soulgem.play.Now
import com.cptcrabhands.soulgem.play.Playback
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.collectLatest

@Composable
fun currentTrack(now: Now): Track? {
    val catalog by Library.catalog.collectAsStateWithLifecycle()
    return now.current?.let { catalog.byId[it.track] }
}

@Composable
fun Shell() {
    val skin = LocalSkin.current
    val allowed by Library.allowed.collectAsStateWithLifecycle()
    val catalog by Library.catalog.collectAsStateWithLifecycle()
    val now by Playback.now.collectAsStateWithLifecycle()
    val snacks = remember { SnackbarHostState() }
    LaunchedEffect(Unit) { Playback.notices.collectLatest { snacks.showSnackbar(it, duration = SnackbarDuration.Short) } }
    Box(Modifier.fillMaxSize().background(skin.bg)) {
        if (!allowed || catalog.tracks.isEmpty()) Welcome(allowed)
        else {
            BackHandler(Nav.page != null || Nav.tab != Tab.Home) { if (Nav.page != null) Nav.back() else Nav.go(Tab.Home) }
            val keep = rememberSaveableStateHolder()
            Column(Modifier.fillMaxSize().imePadding()) {
                AnimatedContent(Nav.tab to Nav.page, Modifier.weight(1f).statusBarsPadding(),
                    transitionSpec = { (fadeIn(tween(220)) + slideInVertically(tween(260)) { it / 30 }) togetherWith fadeOut(tween(90)) }, label = "page") { (tab, page) ->
                    keep.SaveableStateProvider("$tab/$page") {
                        when (page) {
                            is Page.Songs -> GroupScreen(page)
                            is Page.List -> PlaylistScreen(page.id)
                            Page.Equalizer -> EqualizerScreen()
                            Page.Settings -> SettingsScreen()
                            null -> when (tab) {
                                Tab.Home -> HomeScreen()
                                Tab.Library -> LibraryScreen()
                                Tab.Playlists -> PlaylistsScreen()
                                Tab.Profile -> ProfileScreen()
                            }
                        }
                    }
                }
                if (now.current != null) MiniPlayer(now)
                Tabs()
            }
        }
        AnimatedVisibility(Nav.player && now.current != null, enter = slideInVertically(tween(320)) { it }, exit = slideOutVertically(tween(260)) { it }) {
            BackHandler { Nav.player = false }
            PlayerScreen()
        }
        Sheets()
        SnackbarHost(snacks, Modifier.align(Alignment.BottomCenter).navigationBarsPadding().padding(horizontal = 14.dp).padding(bottom = if (Nav.player) 14.dp else 142.dp)) {
            Text(it.visuals.message, Modifier.clip(RoundedCornerShape(16.dp)).background(skin.text).padding(16.dp, 12.dp), skin.bg, style = Type.label)
        }
    }
}

@Composable
private fun Tabs() {
    val skin = LocalSkin.current
    Row(Modifier.fillMaxWidth().background(skin.bg).navigationBarsPadding().height(60.dp)) {
        for (tab in Tab.entries) {
            val on = tab == Nav.tab
            Column(Modifier.weight(1f).press { Nav.go(tab) }.padding(top = 8.dp).semantics(true) { selected = on; role = Role.Tab },
                Arrangement.spacedBy(3.dp), Alignment.CenterHorizontally) {
                Icon(tab.glyph, if (on) skin.live else skin.muted, 21.dp)
                Text(tab.label, color = if (on) skin.text else skin.muted, style = Type.small)
            }
        }
    }
}

/** The song that plays, above the tabs. Swipe it to change the song. */
@Composable
private fun MiniPlayer(now: Now) {
    val skin = LocalSkin.current
    val track = currentTrack(now) ?: return
    val position = remember { mutableLongStateOf(0L) }
    LaunchedEffect(now.playing, now.current) { while (true) { position.longValue = Playback.player.currentPosition; if (!now.playing) break; delay(500) } }
    Box(Modifier.padding(horizontal = 8.dp).clip(RoundedCornerShape(20.dp)).background(skin.raised)) {
        Row(Modifier.fillMaxWidth().press("Open the player") { Nav.player = true }.pointerInput(Unit) {
            var far = 0f
            detectHorizontalDragGestures({ far = 0f }, { if (far < -90) Playback.next() else if (far > 90) Playback.previous() }) { change, by -> change.consume(); far += by }
        }.padding(8.dp), Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
            Record(track, now.playing, Modifier.size(48.dp).clearAndSetSemantics { })
            Column(Modifier.weight(1f)) {
                Line(track.title, Type.name)
                Line(track.shownArtist(), Type.small, skin.muted)
            }
            IconButton(if (now.playing) Glyph.Pause else Glyph.Play, if (now.playing) "Pause" else "Play", ground = if (now.playing) skin.accent else skin.text,
                color = if (now.playing) skin.onAccent else skin.bg, size = 17.dp, area = 46.dp, shape = if (now.playing) RoundedCornerShape(15.dp) else CircleShape, onClick = Playback::toggle)
            IconButton(Glyph.Next, "Next", size = 18.dp, onClick = Playback::next)
        }
        Canvas(Modifier.align(Alignment.BottomStart).padding(horizontal = 20.dp).fillMaxWidth().height(2.dp)) {
            drawRect(skin.sweep, Offset.Zero, Size(size.width * (position.longValue / track.durationMs.coerceAtLeast(1).toFloat()).coerceIn(0f, 1f), size.height))
        }
    }
}
