package com.cptcrabhands.soulgem

import android.content.ComponentName
import android.content.Intent
import android.graphics.Color
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.media3.session.MediaController
import androidx.media3.session.SessionToken
import com.cptcrabhands.soulgem.data.Library
import com.cptcrabhands.soulgem.data.Settings
import com.cptcrabhands.soulgem.play.PlayerService
import com.cptcrabhands.soulgem.ui.Covers
import com.cptcrabhands.soulgem.ui.Nav
import com.cptcrabhands.soulgem.ui.Shell
import com.cptcrabhands.soulgem.ui.SoulgemTheme
import com.cptcrabhands.soulgem.ui.skinOf
import com.google.common.util.concurrent.ListenableFuture

class MainActivity : ComponentActivity() {
    // Holding a controller keeps the service up, which shows the notification.
    private var controller: ListenableFuture<MediaController>? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        Covers.app = applicationContext
        if (savedInstanceState == null) follow(intent)
        // Once before the first layout, which Android 7 does not redo, and again for each theme.
        enableEdgeToEdge(SystemBarStyle.dark(Color.TRANSPARENT), SystemBarStyle.dark(Color.TRANSPARENT))
        setContent {
            val theme by Settings.theme.flow.collectAsStateWithLifecycle()
            val skin = skinOf(theme)
            LaunchedEffect(skin) {
                // Android 7 only has white navigation buttons, so a light theme shades them.
                val style = if (skin.light) SystemBarStyle.light(Color.TRANSPARENT, 0x66000000) else SystemBarStyle.dark(Color.TRANSPARENT)
                enableEdgeToEdge(style, style)
                window.decorView.requestApplyInsets()
            }
            SoulgemTheme(skin) { Shell() }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        follow(intent)
    }

    private fun follow(intent: Intent?) { if (intent?.getBooleanExtra(SHOW_PLAYER, false) == true) Nav.player = true }

    override fun onStart() {
        super.onStart()
        Library.checkAccess()
        controller = MediaController.Builder(this, SessionToken(this, ComponentName(this, PlayerService::class.java))).buildAsync()
    }

    override fun onStop() {
        controller?.let(MediaController::releaseFuture)
        controller = null
        super.onStop()
    }

    companion object { const val SHOW_PLAYER = "show-player" }
}
