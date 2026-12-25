package com.cptcrabhands.soulgem.play

import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.net.Uri
import androidx.media3.common.util.BitmapLoader
import androidx.media3.session.CacheBitmapLoader
import androidx.media3.session.DefaultMediaNotificationProvider
import androidx.media3.session.MediaSession
import androidx.media3.session.MediaSessionService
import com.cptcrabhands.soulgem.MainActivity
import com.cptcrabhands.soulgem.R
import com.cptcrabhands.soulgem.data.Library
import com.cptcrabhands.soulgem.data.picture
import com.google.common.util.concurrent.ListenableFuture
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.guava.future

/** Keeps music going in the background and offers it to the lock screen, the
 *  notification, headsets and watches. */
class PlayerService : MediaSessionService() {
    private var session: MediaSession? = null

    override fun onCreate() {
        super.onCreate()
        setMediaNotificationProvider(DefaultMediaNotificationProvider(this).apply { setSmallIcon(R.drawable.ic_notification) })
        val open = PendingIntent.getActivity(this, 0, Intent(this, MainActivity::class.java).putExtra(MainActivity.SHOW_PLAYER, true),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        session = MediaSession.Builder(this, Playback.player)
            .setSessionActivity(open)
            .setBitmapLoader(CacheBitmapLoader(CoverLoader(this)))
            .setCallback(object : MediaSession.Callback {
                // A headset button or the system's player asks for the last queue.
                override fun onPlaybackResumption(session: MediaSession, controller: MediaSession.ControllerInfo) =
                    CoroutineScope(SupervisorJob() + Dispatchers.Main).future {
                        Playback.restored.await()
                        val player = Playback.player
                        if (player.mediaItemCount == 0) throw UnsupportedOperationException("Nothing was playing")
                        MediaSession.MediaItemsWithStartPosition(
                            List(player.mediaItemCount) { player.getMediaItemAt(it) }, player.currentMediaItemIndex, player.currentPosition)
                    }
            }).build()
    }

    override fun onGetSession(controllerInfo: MediaSession.ControllerInfo) = session

    override fun onTaskRemoved(rootIntent: Intent?) {
        if (!Playback.player.playWhenReady || Playback.player.mediaItemCount == 0) stopSelf()
    }

    override fun onDestroy() {
        Playback.savePosition()
        session?.release()
        session = null
        // Frees the decoder. The queue and the position stay.
        Playback.player.stop()
        super.onDestroy()
    }
}

/** Reads covers the way the app does: from the song, or a picture in its folder. */
private class CoverLoader(private val context: Context) : BitmapLoader {
    override fun supportsMimeType(mimeType: String) = mimeType.startsWith("image/")
    override fun decodeBitmap(data: ByteArray): ListenableFuture<Bitmap> = Library.scope.future(Dispatchers.IO) {
        BitmapFactory.decodeByteArray(data, 0, data.size) ?: throw IllegalArgumentException("Not a picture")
    }
    override fun loadBitmap(uri: Uri): ListenableFuture<Bitmap> = Library.scope.future(Dispatchers.IO) {
        context.picture(uri, 512)
    }
}
