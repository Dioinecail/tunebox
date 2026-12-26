package com.cptcrabhands.soulgem.play

import android.annotation.SuppressLint
import android.content.Context
import android.util.Log
import androidx.media3.common.AudioAttributes
import androidx.media3.common.C
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import androidx.media3.common.Timeline
import androidx.media3.exoplayer.DefaultRenderersFactory
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.exoplayer.audio.AudioSink
import androidx.media3.exoplayer.audio.DefaultAudioSink
import androidx.media3.exoplayer.source.ShuffleOrder
import com.cptcrabhands.soulgem.data.Library
import com.cptcrabhands.soulgem.data.Settings
import com.cptcrabhands.soulgem.data.Track
import com.cptcrabhands.soulgem.data.uri
import java.io.File
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch
import org.json.JSONArray
import org.json.JSONObject

/** One occurrence of a song in the queue. */
data class QueueEntry(val key: String, val track: Long)

data class Now(
    val entries: List<QueueEntry> = emptyList(),
    /** The current song's place in [entries]. */
    val cursor: Int = 0,
    val playing: Boolean = false,
    val shuffle: Boolean = false,
    val repeat: Int = Player.REPEAT_MODE_OFF,
    /** The album, playlist or mix it was started from, or empty. */
    val name: String = "",
) {
    val current get() = entries.getOrNull(cursor)
}

/** The player and its queue. Everything here belongs on the main thread. It lives
 *  as long as the app; [PlayerService] shows it to the system. */
@SuppressLint("StaticFieldLeak") // Holds the application, which lives as long.
object Playback {
    private lateinit var app: Context
    private val scope = MainScope()
    private val _now = MutableStateFlow(Now())
    val now: StateFlow<Now> = _now
    private val _notices = MutableSharedFlow<String>(extraBufferCapacity = 4, onBufferOverflow = BufferOverflow.DROP_OLDEST)
    /** Short messages for the listener. */
    val notices: SharedFlow<String> = _notices
    fun notice(text: String) { _notices.tryEmit(text) }

    /** Completes once the last queue is back. */
    val restored = CompletableDeferred<Unit>()
    private var nextKey = 0L
    private var name = ""
    private var failures = 0
    private var ticker: Job? = null
    private val listen = Listen()
    private val file get() = File(app.filesDir, "queue.json")

    val player: ExoPlayer by lazy {
        val renderers = object : DefaultRenderersFactory(app) {
            override fun buildAudioSink(context: Context, enableFloatOutput: Boolean, enableAudioTrackPlaybackParams: Boolean): AudioSink =
                DefaultAudioSink.Builder(context).setAudioProcessors(arrayOf(SoundProcessor())).build()
        }
        ExoPlayer.Builder(app, renderers)
            .setAudioAttributes(AudioAttributes.Builder().setUsage(C.USAGE_MEDIA).setContentType(C.AUDIO_CONTENT_TYPE_MUSIC).build(), true)
            .setHandleAudioBecomingNoisy(true)
            .setWakeMode(C.WAKE_MODE_LOCAL)
            .build().also { it.addListener(Watcher) }
    }

    fun start(context: Context) {
        app = context.applicationContext
        scope.launch {
            Library.ready.await()
            try { restore() } catch (e: Exception) { Log.w("Soulgem", "The last queue could not be read", e) }
            restored.complete(Unit)
        }
    }

    private object Watcher : Player.Listener {
        override fun onTimelineChanged(timeline: Timeline, reason: Int) {
            if (reason != Player.TIMELINE_CHANGE_REASON_PLAYLIST_CHANGED) return
            publish()
            saveQueue()
        }
        override fun onMediaItemTransition(item: MediaItem?, reason: Int) { publish(); savePosition() }
        override fun onRepeatModeChanged(mode: Int) { publish(); savePosition() }
        override fun onShuffleModeEnabledChanged(on: Boolean) {
            if (on) arrange(Order.shuffled(player.mediaItemCount, player.currentMediaItemIndex))
            publish()
            saveQueue()
        }
        override fun onIsPlayingChanged(playing: Boolean) {
            Spectrum.setPlaying(playing)
            publish()
            savePosition()
            ticker?.cancel()
            if (playing) ticker = scope.launch { tick() }
        }
        override fun onPlayerError(error: PlaybackException) {
            Log.w("Soulgem", "Could not play a song", error)
            val title = player.currentMediaItem?.mediaMetadata?.title ?: "this song"
            // Skip what can't be read, but don't race through a whole missing library.
            if (player.hasNextMediaItem() && ++failures < 5) {
                notice("Skipped “$title”. The file can’t be played.")
                player.seekToNextMediaItem()
                player.prepare()
            } else {
                notice("“$title” can’t be played.")
                failures = 0
                player.pause()
            }
        }
    }

    private suspend fun tick() {
        var turns = 0
        while (true) {
            val current = _now.value.current
            if (current != null) {
                if (player.currentPosition > 1000) failures = 0
                if (listen.update(current.key, player.currentPosition, player.duration.coerceAtLeast(0))) Library.played(current.track)
            }
            if (++turns % 10 == 0) savePosition()
            delay(500)
        }
    }

    private fun item(track: Track) = MediaItem.Builder()
        .setMediaId("${++nextKey}:${track.id}").setUri(track.uri)
        .setMediaMetadata(MediaMetadata.Builder()
            .setTitle(track.title).setArtist(track.artist.ifBlank { null }).setAlbumTitle(track.album.ifBlank { null })
            .setArtworkUri(track.uri).setIsPlayable(true).setIsBrowsable(false).setMediaType(MediaMetadata.MEDIA_TYPE_MUSIC).build())
        .build()

    /** Queue indices in the order they play. */
    private fun order(): List<Int> {
        val timeline = player.currentTimeline
        val shuffle = player.shuffleModeEnabled
        return buildList(timeline.windowCount) {
            var at = timeline.getFirstWindowIndex(shuffle)
            while (at != C.INDEX_UNSET) {
                add(at)
                at = timeline.getNextWindowIndex(at, Player.REPEAT_MODE_OFF, shuffle)
            }
        }
    }

    private fun arrange(order: List<Int>) {
        if (order.size == player.mediaItemCount) player.setShuffleOrder(ShuffleOrder.DefaultShuffleOrder(order.toIntArray(), nextKey))
    }

    private fun publish() {
        val order = order()
        val entries = order.map { index -> player.getMediaItemAt(index).mediaId.let { QueueEntry(it, it.substringAfter(':').toLong()) } }
        _now.value = Now(entries, order.indexOf(player.currentMediaItemIndex).coerceAtLeast(0), player.isPlaying, player.shuffleModeEnabled, player.repeatMode, name)
    }

    /** Replaces the queue. Without [start] a shuffled queue begins anywhere. [from] is what the songs belong to. */
    fun play(tracks: List<Track>, start: Int? = null, shuffle: Boolean = player.shuffleModeEnabled, from: String = "") {
        val wanted = start?.let { tracks.getOrNull(it) }
        val present = tracks.withIndex().filter { !it.value.missing }
        if (present.isEmpty() || wanted?.missing == true) return notice("The file is no longer on this phone.")
        val at = if (start != null) present.indexOfFirst { it.index == start } else if (shuffle) present.indices.random() else 0
        failures = 0
        name = from
        player.setMediaItems(present.map { item(it.value) }, at, 0)
        if (player.shuffleModeEnabled != shuffle) player.shuffleModeEnabled = shuffle
        if (shuffle) arrange(Order.shuffled(present.size, at))
        resume()
    }

    fun add(tracks: List<Track>, next: Boolean) {
        val present = tracks.filter { !it.missing }
        if (present.isEmpty()) return notice("The file is no longer on this phone.")
        if (player.mediaItemCount == 0) return play(present, 0)
        insert(present, next)
        val what = if (present.size == 1) "“${present[0].title}”" else "${present.size} songs"
        notice(if (next) "$what will play next" else "$what added to the queue")
    }

    /** Returns the place of the first one in the player's list. */
    private fun insert(tracks: List<Track>, next: Boolean): Int {
        val order = order()
        val current = player.currentMediaItemIndex
        val at = if (next) current + 1 else player.mediaItemCount
        player.addMediaItems(at, tracks.map(::item))
        if (player.shuffleModeEnabled) arrange(Order.inserted(order, at, tracks.size, if (next) current else null))
        return at
    }

    /** Plays a song at once and goes on with the queue after it. */
    fun playNow(track: Track) {
        if (track.missing || player.mediaItemCount == 0) return play(listOf(track), 0)
        player.seekTo(insert(listOf(track), next = true), 0)
        resume()
    }

    /** Places are positions in [Now.entries]. */
    fun move(from: Int, to: Int) {
        if (player.shuffleModeEnabled) arrange(Order.moved(order(), from, to)) else player.moveMediaItem(from, to)
    }
    fun remove(key: String) {
        val index = (0 until player.mediaItemCount).firstOrNull { player.getMediaItemAt(it).mediaId == key } ?: return
        player.removeMediaItem(index)
    }
    fun jump(key: String) {
        val index = (0 until player.mediaItemCount).firstOrNull { player.getMediaItemAt(it).mediaId == key } ?: return
        player.seekTo(index, 0)
        resume()
    }
    fun clear() = player.clearMediaItems()

    fun resume() {
        if (player.playbackState == Player.STATE_IDLE) player.prepare()
        if (player.playbackState == Player.STATE_ENDED) player.seekToDefaultPosition()
        player.play()
    }
    fun toggle() = if (player.playWhenReady && player.playbackState == Player.STATE_READY) player.pause() else resume()
    fun next() { if (player.hasNextMediaItem()) player.seekToNextMediaItem() }
    fun previous() = player.seekToPrevious()
    fun shuffle(on: Boolean) { player.shuffleModeEnabled = on }
    fun cycleRepeat() {
        player.repeatMode = when (player.repeatMode) {
            Player.REPEAT_MODE_OFF -> Player.REPEAT_MODE_ALL
            Player.REPEAT_MODE_ALL -> Player.REPEAT_MODE_ONE
            else -> Player.REPEAT_MODE_OFF
        }
    }

    // The queue changes rarely and can be long, so the position is kept apart.
    private var saving: Job? = null
    private fun saveQueue() {
        if (!restored.isCompleted) return
        saving?.cancel()
        saving = scope.launch {
            delay(300)
            val ids = (0 until player.mediaItemCount).map { player.getMediaItemAt(it).mediaId.substringAfter(':').toLong() }
            val order = if (player.shuffleModeEnabled) order() else null
            savePosition()
            launch(Dispatchers.IO) {
                val json = JSONObject().put("tracks", JSONArray(ids)).put("name", name).apply { if (order != null) put("order", JSONArray(order)) }
                val fresh = File(app.filesDir, "queue.new")
                fresh.writeText(json.toString())
                fresh.renameTo(file)
            }
        }
    }

    fun savePosition() {
        if (!restored.isCompleted) return
        Settings.prefs.edit().putInt("queue-index", player.currentMediaItemIndex).putLong("queue-position", player.currentPosition)
            .putInt("queue-repeat", player.repeatMode).apply()
    }

    private fun restore() {
        if (!file.exists() || player.mediaItemCount > 0) return
        val saved = JSONObject(file.readText())
        val ids = saved.getJSONArray("tracks").let { list -> List(list.length()) { list.getLong(it) } }
        val songs = Library.catalog.value.byId
        // Leave out what is gone, and move the saved places accordingly.
        val kept = ids.indices.filter { songs[ids[it]]?.missing == false }
        if (kept.isEmpty()) return
        val places = kept.withIndex().associate { (new, old) -> old to new }
        val index = Settings.prefs.getInt("queue-index", 0)
        val same = places[index]
        player.repeatMode = Settings.prefs.getInt("queue-repeat", Player.REPEAT_MODE_OFF)
        player.setMediaItems(kept.map { item(songs[ids[it]]!!) }, same ?: 0, if (same != null) Settings.prefs.getLong("queue-position", 0) else 0)
        name = saved.optString("name")
        val order = saved.optJSONArray("order")?.let { list -> List(list.length()) { list.getInt(it) }.mapNotNull(places::get) }
        if (order != null) {
            player.shuffleModeEnabled = true
            if (order.toSet().size == kept.size) arrange(order)
        }
        publish()
    }
}
