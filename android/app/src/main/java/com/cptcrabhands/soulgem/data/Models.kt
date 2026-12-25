package com.cptcrabhands.soulgem.data

/** A song on this phone. The id is Soulgem's own and stays when the file moves. */
data class Track(
    val id: Long,
    /** The file's row in Android's media index, which can change. */
    val mediaId: Long,
    val path: String,
    val title: String,
    val artist: String,
    val album: String,
    val albumArtist: String,
    val genre: String,
    val year: Int?,
    val disc: Int?,
    val number: Int?,
    val durationMs: Long,
    val size: Long,
    /** Seconds since 1970. */
    val addedAt: Long,
    val missing: Boolean = false,
) {
    val folder: String get() = path.substringBeforeLast('/', "")
    val fileName: String get() = path.substringAfterLast('/')
}

enum class Kind { Album, Artist, Genre, Folder }

/** Songs that belong together, such as an album. */
data class Group(val kind: Kind, val name: String, val tracks: List<Track>) {
    /** Songs without an album seldom have a cover. */
    val cover: Track? get() = tracks.firstOrNull { it.album.isNotEmpty() } ?: tracks.firstOrNull()
    /** One song from each of up to four albums. */
    val covers: List<Track> by lazy { tracks.sortedBy { it.album.isEmpty() }.distinctBy { fold(it.album) }.take(4) }
    val artists: List<String> by lazy { tracks.map { it.artist }.filter { it.isNotBlank() }.distinctBy { it.lowercase() } }
}

data class Play(val track: Long, /** Seconds since 1970. */ val at: Long)

data class Playlist(val id: Long, val name: String, val entries: List<Entry>) {
    /** Each occurrence of a song has its own id. */
    data class Entry(val id: Long, val track: Long)
}

fun Track.shownArtist() = artist.ifBlank { "Unknown artist" }
fun Track.shownAlbum() = album.ifBlank { "Unknown album" }

fun songs(count: Int) = if (count == 1) "1 song" else "%,d songs".format(count)

fun clock(ms: Long): String {
    val seconds = ms.coerceAtLeast(0) / 1000
    return if (seconds >= 3600) "%d:%02d:%02d".format(seconds / 3600, seconds / 60 % 60, seconds % 60)
    else "%d:%02d".format(seconds / 60, seconds % 60)
}

/** "3 h 20 min", for lengths nobody reads to the second. */
fun span(ms: Long): String {
    val minutes = ms / 60_000
    return if (minutes >= 60) "%,d h %d min".format(minutes / 60, minutes % 60) else "$minutes min"
}

val Track.uri: android.net.Uri
    get() = android.content.ContentUris.withAppendedId(android.provider.MediaStore.Audio.Media.EXTERNAL_CONTENT_URI, mediaId)
