package com.cptcrabhands.soulgem.data

import android.Manifest
import android.annotation.SuppressLint
import android.content.Context
import android.content.pm.PackageManager
import android.database.ContentObserver
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.provider.MediaStore
import android.util.Log
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext

sealed interface ScanState {
    data object Idle : ScanState
    data class Running(val found: Int) : ScanState
    data class Done(val added: Int, val missing: Int, val short: Int) : ScanState
    data object Failed : ScanState
}

/** Everything the app knows about the listener's music. */
@SuppressLint("StaticFieldLeak") // Holds the application, which lives as long.
object Library {
    val PERMISSION = if (Build.VERSION.SDK_INT >= 33) Manifest.permission.READ_MEDIA_AUDIO else Manifest.permission.READ_EXTERNAL_STORAGE

    val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default + CoroutineExceptionHandler { _, e -> Log.e("Soulgem", "Background work failed", e) })
    private lateinit var app: Context
    lateinit var store: Store
        private set
    /** Completes when the saved library has been read. */
    val ready = CompletableDeferred<Unit>()

    private val _catalog = MutableStateFlow(Catalog(emptyList()))
    val catalog: StateFlow<Catalog> = _catalog
    private val _plays = MutableStateFlow<List<Play>>(emptyList())
    val plays: StateFlow<List<Play>> = _plays
    private val _playlists = MutableStateFlow<List<Playlist>>(emptyList())
    val playlists: StateFlow<List<Playlist>> = _playlists
    private val _favorites = MutableStateFlow<Set<Long>>(emptySet())
    /** Liked songs, the newest first. */
    val favorites: StateFlow<Set<Long>> = _favorites
    private val _disliked = MutableStateFlow<Set<Long>>(emptySet())
    /** Songs that mixes and suggestions leave out. */
    val disliked: StateFlow<Set<Long>> = _disliked
    private val _scan = MutableStateFlow<ScanState>(ScanState.Idle)
    val scan: StateFlow<ScanState> = _scan
    private val _allowed = MutableStateFlow(false)
    val allowed: StateFlow<Boolean> = _allowed

    private val scanning = Mutex()
    private var watching = false
    private var pending: Job? = null

    fun now() = System.currentTimeMillis() / 1000

    fun start(context: Context) {
        app = context.applicationContext
        store = Store(app)
        _allowed.value = permitted()
        scope.launch(Dispatchers.IO) {
            try {
                _catalog.value = Catalog(store.tracks())
                _plays.value = store.plays()
                _playlists.value = store.playlists()
                _favorites.value = store.favorites()
                _disliked.value = store.dislikes()
            } finally {
                ready.complete(Unit)
            }
        }
    }

    private fun permitted() = app.checkSelfPermission(PERMISSION) == PackageManager.PERMISSION_GRANTED

    /** Call when the app opens and after the permission prompt. */
    fun checkAccess() {
        val before = _allowed.value
        _allowed.value = permitted()
        if (!_allowed.value) return
        if (!watching) {
            watching = true
            app.contentResolver.registerContentObserver(MediaStore.Audio.Media.EXTERNAL_CONTENT_URI, true, object : ContentObserver(Handler(Looper.getMainLooper())) {
                override fun onChange(selfChange: Boolean, uri: Uri?) = changed()
            })
            rescan()
        } else if (!before) rescan()
    }

    // Copying an album reports every file, so wait until it has been quiet a while.
    private fun changed() {
        pending?.cancel()
        pending = scope.launch { delay(2000); scan(false) }
    }

    fun rescan(thorough: Boolean = false) { scope.launch { scan(thorough) } }

    private suspend fun scan(thorough: Boolean) = withContext(Dispatchers.IO) {
        ready.await()
        scanning.withLock {
            if (!permitted()) return@withLock
            _scan.value = ScanState.Running(0)
            _scan.value = try {
                // Android may not have noticed recent files yet. The first scan should find
                // everything, so it waits for a thorough look.
                if (thorough || _catalog.value.tracks.isEmpty()) Scanner.refreshIndex(app)
                val found = Scanner.read(app, Settings.leastSeconds.value, Settings.ignored.value) { _scan.value = ScanState.Running(it) }
                val changes = reconcile(_catalog.value.byId.values.toList(), found.tracks)
                if (changes.added.isNotEmpty() || changes.updated.isNotEmpty() || changes.missing.isNotEmpty()) {
                    store.apply(changes)
                    _catalog.value = Catalog(store.tracks())
                }
                ScanState.Done(changes.added.size, changes.missing.size, found.short)
            } catch (e: Exception) {
                Log.e("Soulgem", "Scan failed", e)
                ScanState.Failed
            }
        }
    }

    fun played(track: Long) {
        scope.launch(Dispatchers.IO) {
            val play = Play(track, now())
            store.addPlay(play)
            editing.withLock { _plays.value += play }
        }
    }

    fun forgetPlays() {
        scope.launch(Dispatchers.IO) { store.clearPlays(); editing.withLock { _plays.value = emptyList() } }
    }

    private val editing = Mutex()
    /** Changes playlists one after the other and shows the result. */
    fun edit(work: Store.() -> Unit) {
        scope.launch(Dispatchers.IO) { editing.withLock { store.work(); _playlists.value = store.playlists() } }
    }

    /** Likes a song, dislikes it or, with null, takes either back. */
    fun rate(track: Long, liked: Boolean?) {
        scope.launch(Dispatchers.IO) { editing.withLock { store.rate(track, liked, now()); _favorites.value = store.favorites(); _disliked.value = store.dislikes() } }
    }

    suspend fun createPlaylist(name: String, tracks: List<Long>): Long = withContext(Dispatchers.IO) {
        editing.withLock { store.createPlaylist(name, tracks).also { _playlists.value = store.playlists() } }
    }
}
