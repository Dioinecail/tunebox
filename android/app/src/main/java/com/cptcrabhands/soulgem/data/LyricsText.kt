package com.cptcrabhands.soulgem.data

data class LyricLine(val atMs: Long?, val text: String)

private val WORD_TIME = Regex("<\\d{1,3}:\\d{1,2}(?:[.:,]\\d{1,6})?>")
private val STAMP = Regex("(\\d{1,3}):(\\d{1,2})(?:[.:,](\\d{0,6}))?")
private val LABELS = setOf("ar", "ti", "al", "au", "by", "re", "ve", "la", "length", "offset", "id", "lr", "tool")

/** "01:23.45", "1:23:45" and "01:23" in milliseconds. */
private fun time(stamp: String): Long? {
    val (minutes, seconds, part) = STAMP.matchEntire(stamp)?.destructured ?: return null
    return minutes.toLong() * 60_000 + seconds.toLong() * 1000 + part.padEnd(3, '0').take(3).toLong()
}

/** Lines of plain or LRC text. Timed lines come back in the order they are sung. */
fun parseLyrics(text: String): List<LyricLine> {
    val timed = mutableListOf<Pair<Long, String>>()
    val plain = mutableListOf<String>()
    var offset = 0L
    for (line in text.removePrefix("\uFEFF").lines()) {
        var rest = line.trim()
        val stamps = mutableListOf<Long>()
        var label = false
        while (rest.startsWith("[") && ']' in rest) {
            val tag = rest.substring(1, rest.indexOf(']'))
            val after = rest.substring(rest.indexOf(']') + 1).trim()
            val at = time(tag)
            if (at == null) {
                // "[ar:Artist]" describes the file. "[Chorus: Guest]" doesn't.
                val name = tag.substringBefore(':', "").lowercase()
                if (stamps.isEmpty() && after.isEmpty() && name in LABELS) {
                    label = true
                    if (name == "offset") offset = tag.substringAfter(':').trim().toLongOrNull() ?: 0
                }
                break
            }
            stamps += at
            rest = after
        }
        if (label) continue
        // Karaoke files time each word: "<00:12.30>One <00:12.90>two".
        val words = WORD_TIME.replace(rest, "").trim()
        if (stamps.isNotEmpty()) stamps.forEach { timed += it to words }
        // A second half without its own time belongs to the line above.
        else if (timed.isNotEmpty() && words.isNotEmpty()) timed += timed.last().first to words
        plain += words
    }
    // Some files carry a zero on every line to look timed.
    if (timed.any { it.first > 0 }) return timed.sortedBy { it.first }.map { (at, words) -> LyricLine((at - offset).coerceAtLeast(0), words) }
    val lines = mutableListOf<LyricLine>()
    for (words in plain) if (words.isNotEmpty() || lines.lastOrNull()?.text?.isNotEmpty() == true) lines += LyricLine(null, words)
    if (lines.lastOrNull()?.text?.isEmpty() == true) lines.removeAt(lines.lastIndex)
    return lines
}

/** The text of an ID3 USLT frame: encoding, language, a description, then the words. */
fun decodeUslt(data: ByteArray): String? {
    if (data.size < 5) return null
    val wide = data[0].toInt() == 1 || data[0].toInt() == 2
    val charset = when (data[0].toInt()) { 0 -> Charsets.ISO_8859_1; 1 -> Charsets.UTF_16; 2 -> Charsets.UTF_16BE; else -> Charsets.UTF_8 }
    var at = 4
    if (wide) {
        while (at + 1 < data.size && (data[at].toInt() != 0 || data[at + 1].toInt() != 0)) at += 2
        at += 2
    } else {
        while (at < data.size && data[at].toInt() != 0) at++
        at++
    }
    if (at >= data.size) return null
    return String(data, at, data.size - at, charset).trim('\u0000', '\uFEFF', ' ', '\n', '\r').ifEmpty { null }
}
