package com.cptcrabhands.soulgem.data

import java.text.Normalizer

enum class Sort(val label: String) {
    Title("Title"), Artist("Artist"), Album("Album"), Added("Date added"), Year("Year"), Length("Length")
}

private val MARKS = Regex("\\p{Mn}+")

/** Text as it is compared: without case or accents. */
fun fold(text: String): String {
    val lower = text.lowercase()
    if (lower.all { it.code < 128 }) return lower.trim()
    return MARKS.replace(Normalizer.normalize(lower, Normalizer.Form.NFD), "").trim()
}

/** The songs that are on the phone, grouped and searchable. */
class Catalog(all: List<Track>) {
    /** Includes songs whose file is gone, which playlists still show. */
    val byId: Map<Long, Track> = all.associateBy { it.id }
    val tracks: List<Track> = all.filter { !it.missing }.sortedWith(compareBy({ fold(it.title) }, { it.id }))

    // An album is one title. Songs with different artists still belong together.
    val albums: List<Group> by lazy { group(Kind.Album) { it.album } }
    val artists: List<Group> by lazy { group(Kind.Artist) { it.artist } }
    val genres: List<Group> by lazy { group(Kind.Genre) { it.genre } }
    val folders: List<Group> by lazy {
        tracks.groupBy { it.folder }.map { (path, list) -> Group(Kind.Folder, path, list.sortedWith(ALBUM_ORDER)) }
            .sortedBy { fold(it.name.substringAfterLast('/')) }
    }
    private val words: Map<Long, String> by lazy {
        tracks.associate { it.id to fold("${it.title}\n${it.artist}\n${it.album}\n${it.albumArtist}\n${it.genre}") }
    }

    private fun group(kind: Kind, name: (Track) -> String) = tracks.groupBy { fold(name(it)) }.map { (_, list) ->
        // Spellings that differ only in case count as one. Show the usual one.
        val shown = list.groupingBy(name).eachCount().maxByOrNull { it.value }!!.key.trim()
        Group(kind, shown, list.sortedWith(ALBUM_ORDER))
    }.sortedWith(compareBy({ it.name.isEmpty() }, { fold(it.name) }))

    fun find(kind: Kind, name: String): Group? = when (kind) {
        Kind.Album -> albums
        Kind.Artist -> artists
        Kind.Genre -> genres
        Kind.Folder -> folders
    }.let { list ->
        if (kind == Kind.Folder) list.find { it.name == name } else fold(name).let { key -> list.find { fold(it.name) == key } }
    }

    /** Every word has to appear somewhere in the song's tags, in any order. */
    fun search(query: String): List<Track> {
        val wanted = fold(query).split(' ').filter { it.isNotEmpty() }
        if (wanted.isEmpty()) return emptyList()
        val whole = fold(query)
        return tracks.filter { track -> words[track.id]!!.let { text -> wanted.all { it in text } } }.sortedBy {
            val title = fold(it.title)
            when { title == whole -> 0; title.startsWith(whole) -> 1; whole in title -> 2; else -> 3 }
        }
    }

    fun searchGroups(kind: Kind, query: String): List<Group> {
        val wanted = fold(query).split(' ').filter { it.isNotEmpty() }
        if (wanted.isEmpty()) return emptyList()
        return (if (kind == Kind.Album) albums else artists).filter { group ->
            group.name.isNotEmpty() && fold(group.name).let { name -> wanted.all { it in name } }
        }
    }

    companion object {
        /** Discs and tracks in sequence. Songs without a number come last. */
        val ALBUM_ORDER: Comparator<Track> = compareBy(
            { fold(it.album) }, { it.disc ?: 1 }, { it.number == null }, { it.number ?: 0 }, { fold(it.title) }, { it.id })

        fun sorted(tracks: List<Track>, sort: Sort, reverse: Boolean): List<Track> {
            val order: Comparator<Track> = when (sort) {
                Sort.Title -> compareBy({ fold(it.title) }, { it.id })
                Sort.Artist -> compareBy<Track>({ it.artist.isBlank() }, { fold(it.artist) }).then(ALBUM_ORDER)
                Sort.Album -> compareBy<Track> { it.album.isBlank() }.then(ALBUM_ORDER)
                Sort.Added -> compareByDescending<Track> { it.addedAt }.thenByDescending { it.id }
                Sort.Year -> compareBy<Track>({ it.year == null }, { -(it.year ?: 0) }).then(ALBUM_ORDER)
                Sort.Length -> compareBy({ it.durationMs }, { it.id })
            }
            val list = tracks.sortedWith(order)
            return if (reverse) list.reversed() else list
        }
    }
}
