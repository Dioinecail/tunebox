package com.cptcrabhands.soulgem.data

import android.content.Context
import android.util.Log
import androidx.media3.common.MediaItem
import androidx.media3.exoplayer.MetadataRetriever
import androidx.media3.extractor.metadata.id3.BinaryFrame
import androidx.media3.extractor.metadata.id3.TextInformationFrame
import androidx.media3.extractor.metadata.vorbis.VorbisComment
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.guava.await
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import org.json.JSONTokener
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import java.net.URLEncoder
import kotlin.math.abs

class Lyrics(val origin: String, val text: String) {
    val lines = parseLyrics(text)
    val synced = lines.firstOrNull()?.atMs != null
    val instrumental = lines.isEmpty()
}

/** The listener's own lyrics, the ones inside the file, or a copy found online. */
object LyricsFinder {
    private const val HOST = "https://lrclib.net/api"
    // The collection grows, so a song without lyrics gets another look some day.
    private const val LOOK_AGAIN = 7 * 86_400L
    /** Counts up when lyrics were written or removed. */
    val revision = MutableStateFlow(0)

    /** Throws an IOException if the lyrics service can't be reached. */
    suspend fun find(context: Context, track: Track, online: Boolean): Lyrics? = withContext(Dispatchers.IO) {
        val store = Library.store
        val saved = store.lyrics(track.id)
        if (saved?.chosen == true) return@withContext Lyrics("Your own", saved.text)
        embedded(context, track)?.let { return@withContext Lyrics("Saved in the song file", it) }
        val origin = "Found on LRCLIB"
        if (saved != null && saved.kind != "none") return@withContext Lyrics(origin, saved.text)
        val recent = saved != null && saved.checkedAt > Library.now() - LOOK_AGAIN
        if (!online || recent || track.title.isBlank()) return@withContext null
        val found = search(track)
        val kind = when { found == null -> "none"; found.isEmpty() -> "instrumental"; else -> "text" }
        store.saveLyrics(track.id, kind, found.orEmpty(), false, Library.now())
        found?.let { Lyrics(origin, it) }
    }

    suspend fun choose(track: Long, text: String) = withContext(Dispatchers.IO) {
        if (text.isBlank()) Library.store.forgetLyrics(track) else Library.store.saveLyrics(track, "text", text, true, Library.now())
        revision.value++
    }

    private suspend fun embedded(context: Context, track: Track): String? = try {
        val groups = MetadataRetriever.retrieveMetadata(context, MediaItem.fromUri(track.uri)).await()
        var found: String? = null
        for (g in 0 until groups.length) for (f in 0 until groups[g].length) {
            val metadata = groups[g].getFormat(f).metadata ?: continue
            for (i in 0 until metadata.length()) {
                val text = when (val entry = metadata[i]) {
                    is BinaryFrame -> if (entry.id == "USLT") decodeUslt(entry.data) else null
                    is TextInformationFrame -> if (entry.id == "USLT") entry.values.joinToString("\n") else null
                    is VorbisComment -> if (entry.key.uppercase() in setOf("LYRICS", "UNSYNCEDLYRICS", "SYNCEDLYRICS")) entry.value else null
                    else -> null
                }
                if (!text.isNullOrBlank()) found = found ?: text
            }
        }
        found?.takeIf { parseLyrics(it).isNotEmpty() }
    } catch (e: CancellationException) {
        throw e
    } catch (e: Exception) {
        Log.w("Soulgem", "Could not read lyrics from the file", e)
        null
    }

    private fun get(path: String, query: List<Pair<String, String>>): Any? {
        val words = query.joinToString("&") { (key, value) -> "$key=${URLEncoder.encode(value, "UTF-8")}" }
        val connection = URL("$HOST/$path?$words").openConnection() as HttpURLConnection
        try {
            connection.connectTimeout = 10_000
            connection.readTimeout = 15_000
            connection.setRequestProperty("User-Agent", "Soulgem")
            if (connection.responseCode == 404) return null
            if (connection.responseCode != 200) throw IOException("The lyrics service answered ${connection.responseCode}")
            return JSONTokener(connection.inputStream.bufferedReader().use { it.readText() }).nextValue()
        } finally {
            connection.disconnect()
        }
    }

    /** Null when nothing fits, and empty for a song without words. */
    private fun search(track: Track): String? {
        val query = buildList {
            add("track_name" to track.title)
            if (track.artist.isNotBlank()) add("artist_name" to track.artist)
        }
        return bestLyrics(track, get("search", query) as? JSONArray ?: return null)
    }
}

private val EXTRA = Regex("[(\\[](feat|ft|with|remaster|live|album version|single version|official).*?[)\\]]|\\s-\\s.*remaster.*$|\\s(feat|ft)\\.?\\s.*$", RegexOption.IGNORE_CASE)
private fun bare(title: String) = fold(EXTRA.replace(title, "")).filter { it.isLetterOrDigit() }

/** The best entry that is clearly this song. Timed lyrics from another cut run
 *  out of step, so their length has to agree. */
fun bestLyrics(track: Track, found: JSONArray): String? {
    val artist = fold(track.artist).filter { it.isLetterOrDigit() }
    var best: Pair<Double, String>? = null
    for (i in 0 until found.length()) {
        val entry: JSONObject = found.optJSONObject(i) ?: continue
        fun text(key: String) = if (entry.isNull(key)) "" else entry.optString(key)
        val synced = text("syncedLyrics")
        val words = synced.ifEmpty { text("plainLyrics") }
        if (words.isEmpty() && !entry.optBoolean("instrumental")) continue
        if (bare(text("trackName")) != bare(track.title)) continue
        val by = fold(text("artistName")).filter { it.isLetterOrDigit() }
        val apart = abs(entry.optDouble("duration", track.durationMs / 1000.0 + 6) - track.durationMs / 1000.0)
        // Without an artist only a matching length can confirm the title.
        val sure = if (artist.isEmpty()) apart <= 2 else by == artist || minOf(by.length, artist.length) >= 3 && (by in artist || artist in by)
        if (!sure || apart > if (synced.isNotEmpty()) 3 else 12) continue
        val score = (if (synced.isNotEmpty()) .6 else 0.0) + (if (by == artist) .2 else 0.0) - apart * .04
        if (best == null || score > best.first) best = score to words
    }
    return best?.second
}
