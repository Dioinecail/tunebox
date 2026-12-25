package com.cptcrabhands.soulgem.data

import android.content.Context
import android.database.Cursor
import android.media.MediaScannerConnection
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.withTimeoutOrNull
import java.io.File
import java.util.concurrent.atomic.AtomicInteger

/** What a scan has to change in the library. */
class Changes(val added: List<Track>, val updated: List<Track>, val missing: List<Track>)

/** Compares what is on the phone with what the library knows. A moved or renamed
 *  file keeps its song, and with it the play history and its place in playlists. */
fun reconcile(known: List<Track>, found: List<Track>): Changes {
    val byPath = known.associateBy { it.path }
    val paths = found.mapTo(HashSet()) { it.path }
    fun mark(track: Track) = Triple(track.size, track.durationMs, fold(track.title))
    val gone = known.filter { it.path !in paths }.groupBy(::mark)
    val fresh = found.filter { it.path !in byPath }.groupBy(::mark)
    val added = mutableListOf<Track>()
    val updated = mutableListOf<Track>()
    val moved = HashSet<Long>()
    for (track in found) {
        val old = byPath[track.path] ?: mark(track).let { key ->
            // Only a unique pair is certain. Copies stay separate songs.
            gone[key]?.singleOrNull()?.takeIf { fresh[key]?.size == 1 }?.also { moved += it.id }
        }
        if (old == null) added += track
        else track.copy(id = old.id, addedAt = minOf(old.addedAt, track.addedAt)).let { if (it != old) updated += it }
    }
    val missing = known.filter { !it.missing && it.path !in paths && it.id !in moved }.map { it.copy(missing = true) }
    return Changes(added, updated, missing)
}

object Scanner {
    /** Asks Android to look through the shared storage again. It normally notices
     *  new files by itself, but files copied by some programs only show up late. */
    suspend fun refreshIndex(context: Context) {
        val done = CompletableDeferred<Unit>()
        @Suppress("DEPRECATION")
        val paths = if (Build.VERSION.SDK_INT >= 29) listOf(Environment.getExternalStorageDirectory().path) else unlisted(context)
        if (paths.isEmpty()) return
        val left = AtomicInteger(paths.size)
        MediaScannerConnection.scanFile(context, paths.toTypedArray(), null) { _, _ -> if (left.decrementAndGet() == 0) done.complete(Unit) }
        withTimeoutOrNull(60_000) { done.await() }
    }

    private val MUSIC = setOf("mp3", "m4a", "aac", "flac", "ogg", "oga", "opus", "wav", "mka", "amr")

    /** Before Android 10 only single files can be indexed, not folders, so this finds
     *  the songs Android does not list yet, on the phone and its memory cards. */
    private fun unlisted(context: Context): List<String> {
        val listed = HashSet<String>()
        context.contentResolver.query(MediaStore.Audio.Media.EXTERNAL_CONTENT_URI, arrayOf(MediaStore.Audio.Media.DATA), null, null, null)
            ?.use { while (it.moveToNext()) it.getString(0)?.let(listed::add) }
        return context.getExternalFilesDirs(null).filterNotNull().map { File(it.path.substringBefore("/Android/")) }.flatMap { root ->
            root.walkTopDown()
                .onEnter { it == root || !it.name.startsWith(".") && it != File(root, "Android") && !File(it, ".nomedia").exists() }
                .filter { it.extension.lowercase() in MUSIC && it.path !in listed && it.isFile }.map { it.path }
        }
    }

    /** Genres by song. Before Android 11 they are only listed from the genre's side. */
    private fun genres(context: Context): Map<Long, String> {
        val found = HashMap<Long, String>()
        fun each(uri: Uri, columns: Array<String>, use: (Cursor) -> Unit) = context.contentResolver.query(uri, columns, null, null, null)?.use { while (it.moveToNext()) use(it) }
        each(MediaStore.Audio.Genres.EXTERNAL_CONTENT_URI, arrayOf(MediaStore.Audio.Genres._ID, MediaStore.Audio.Genres.NAME)) { genre ->
            val name = genre.getString(1)?.trim().orEmpty()
            if (name.isNotEmpty() && name != MediaStore.UNKNOWN_STRING) each(MediaStore.Audio.Genres.Members.getContentUri("external", genre.getLong(0)), arrayOf(MediaStore.Audio.Genres.Members.AUDIO_ID)) { found[it.getLong(0)] = name }
        }
        return found
    }

    class Result(val tracks: List<Track>, /** Left out for being short, such as voice messages. */ val short: Int)

    /** Every song in the phone's shared storage and on its memory cards. */
    fun read(context: Context, leastSeconds: Int, ignored: Set<String>, progress: (Int) -> Unit): Result {
        val c = MediaStore.Audio.Media.EXTERNAL_CONTENT_URI
        // Android 11 added columns for the genre and the disc.
        val full = Build.VERSION.SDK_INT >= 30
        val columns = arrayOf(
            MediaStore.Audio.Media._ID, MediaStore.Audio.Media.DATA, MediaStore.Audio.Media.TITLE, MediaStore.Audio.Media.ARTIST,
            MediaStore.Audio.Media.ALBUM, MediaStore.Audio.Media.ALBUM_ARTIST, if (full) MediaStore.Audio.Media.GENRE else MediaStore.Audio.Media._ID, MediaStore.Audio.Media.YEAR,
            if (full) MediaStore.Audio.Media.DISC_NUMBER else MediaStore.Audio.Media.TRACK,
            if (full) MediaStore.Audio.Media.CD_TRACK_NUMBER else MediaStore.Audio.Media.TRACK, MediaStore.Audio.Media.DURATION,
            MediaStore.Audio.Media.SIZE, MediaStore.Audio.Media.DATE_ADDED,
        )
        val genres = if (full) emptyMap() else genres(context)
        val tracks = mutableListOf<Track>()
        var short = 0
        val cursor = context.contentResolver.query(c, columns, "${MediaStore.Audio.Media.IS_MUSIC}!=0", null, null)
            ?: error("The media index is unavailable")
        cursor.use {
            fun text(column: Int) = it.getString(column)?.trim().orEmpty().let { value -> if (value == MediaStore.UNKNOWN_STRING) "" else value }
            // Discs and tracks may be written as "3/12".
            fun number(column: Int) = it.getString(column)?.substringBefore('/')?.trim()?.toIntOrNull()?.takeIf { n -> n > 0 }
            while (it.moveToNext()) {
                val path = it.getString(1) ?: continue
                if (ignored.any { folder -> path.startsWith("$folder/") }) continue
                val duration = it.getLong(10)
                if (duration in 1 until leastSeconds * 1000L) { short++; continue }
                val artist = text(3)
                val folder = path.substringBeforeLast('/', "").substringAfterLast('/')
                tracks += Track(
                    id = 0, mediaId = it.getLong(0), path = path,
                    title = text(2).ifEmpty { path.substringAfterLast('/').substringBeforeLast('.') },
                    artist = artist,
                    // Android puts the folder's name where a file has no album.
                    album = text(4).let { album -> if (artist.isEmpty() && album == folder) "" else album },
                    albumArtist = text(5), genre = if (full) text(6) else genres[it.getLong(0)].orEmpty(), year = number(7),
                    // Older versions write disc 2, track 5 as 2005.
                    disc = if (full) number(8) else number(8)?.div(1000)?.takeIf { n -> n > 0 },
                    number = if (full) number(9) else number(9)?.rem(1000)?.takeIf { n -> n > 0 },
                    durationMs = duration, size = it.getLong(11), addedAt = it.getLong(12),
                )
                if (tracks.size % 50 == 0) progress(tracks.size)
            }
        }
        return Result(tracks, short)
    }
}
