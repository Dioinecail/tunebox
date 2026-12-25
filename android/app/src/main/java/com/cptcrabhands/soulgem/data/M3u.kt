package com.cptcrabhands.soulgem.data

import java.nio.ByteBuffer
import java.nio.charset.CharacterCodingException
import java.nio.charset.Charset

/** Reads and writes M3U playlists, including ones made on a computer. */
object M3u {
    const val MAX_BYTES = 16 * 1024 * 1024

    fun decode(bytes: ByteArray): String = try {
        Charsets.UTF_8.newDecoder().decode(ByteBuffer.wrap(bytes)).toString()
    } catch (_: CharacterCodingException) {
        String(bytes, Charset.forName("windows-1252"))
    }.removePrefix("\uFEFF")

    fun paths(text: String) = text.lineSequence().map { it.trim() }
        .filter { it.isNotEmpty() && !it.startsWith("#") && "://" !in it }
        .map { it.replace('\\', '/') }.toList()

    /** Finds each path among the songs. The folders above it differ between a
     *  computer and a phone, so the copy that shares the most of them wins. */
    fun match(paths: List<String>, tracks: List<Track>): List<Track?> {
        val byName = tracks.groupBy { it.fileName.lowercase() }
        return paths.map { path ->
            val wanted = path.lowercase().split('/').filter { it.isNotEmpty() && it != "." && it != ".." }.asReversed()
            wanted.firstOrNull()?.let { byName[it] }?.maxByOrNull { track ->
                track.path.lowercase().split('/').asReversed().zip(wanted).takeWhile { (a, b) -> a == b }.size
            }
        }
    }

    fun write(tracks: List<Track>) = buildString {
        append("#EXTM3U\n")
        for (track in tracks) {
            append("#EXTINF:${track.durationMs / 1000},")
            append(listOf(track.artist, track.title).filter { it.isNotBlank() }.joinToString(" - ").replace('\n', ' '))
            append('\n').append(track.path).append('\n')
        }
    }
}
