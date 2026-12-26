package com.cptcrabhands.soulgem

import com.cptcrabhands.soulgem.data.*
import java.time.Instant
import java.time.ZoneId
import kotlin.random.Random
import org.json.JSONArray
import org.junit.Assert.*
import org.junit.Test

private const val DAY = 86_400L
private const val NOW = 1_800_000_000L

internal fun song(id: Long, title: String = "Song $id", artist: String = "Artist ${id % 5}", album: String = "Record ${(id - 1) / 10}",
    genre: String = "Genre ${id % 4}", year: Int? = 1980 + (id % 30).toInt(), disc: Int? = null, number: Int? = null,
    path: String = "/storage/emulated/0/Music/$id.mp3", size: Long = 1000 + id, missing: Boolean = false) =
    Track(id, id, path, title, artist, album, artist, genre, year, disc, number, 200_000, size, NOW - 100 * DAY + id, missing)

class DataTest {
    private val many = (1L..200).map { song(it, title = if (it % 20 == 0L) "Song $it (Club Remix)" else "Song $it") }

    @Test fun albumsKeepGuestsTogetherAndPlayInOrder() {
        val catalog = Catalog(listOf(
            song(1, "Zed", "A", "Hits", disc = 2, number = 1), song(2, "Alpha", "B", "HITS", disc = 1, number = 2),
            song(3, "Beta", "A", "Hits", number = 1), song(4, "Loose", "A", "Hits"), song(5, "Other", "C", "")))
        val album = catalog.find(Kind.Album, "hits")!!
        assertEquals("Hits", album.name)
        assertEquals(listOf(3L, 2L, 4L, 1L), album.tracks.map { it.id })
        assertEquals(setOf("A", "B"), album.artists.toSet())
        // Songs without an album come last.
        assertEquals("", catalog.albums.last().name)
    }

    @Test fun searchMatchesWordsAcrossFieldsWithoutAccents() {
        val catalog = Catalog(listOf(song(1, "Déjà Vu", "Beyoncé", "B'Day"), song(2, "Halo", "Beyoncé", "Sasha"), song(3, "Halo", missing = true)))
        assertEquals(listOf(1L), catalog.search("beyonce deja").map { it.id })
        assertEquals(listOf(2L), catalog.search("halo").map { it.id })
        assertTrue(catalog.search("  ").isEmpty())
        assertTrue(catalog.search("beyonce nothing").isEmpty())
    }

    @Test fun movedFilesKeepTheirSongButCopiesDoNot() {
        fun found(path: String, size: Long, title: String = "T") = song(0, title, path = path, size = size)
        val known = listOf(song(1, "T", path = "/a.mp3", size = 5), song(2, "T", path = "/b.mp3", size = 6), song(3, "T", path = "/c.mp3", size = 7))
        val changes = reconcile(known, listOf(found("/new/a.mp3", 5), found("/x/b.mp3", 6), found("/y/b.mp3", 6), found("/c.mp3", 7)))
        assertEquals("/new/a.mp3", changes.updated.single { it.id == 1L }.path)
        assertEquals(listOf("/x/b.mp3", "/y/b.mp3"), changes.added.map { it.path })
        assertEquals(listOf(2L), changes.missing.map { it.id })
        assertTrue(changes.missing.all { it.missing })
        // A song that returns is the same song.
        val back = reconcile(listOf(known[0].copy(missing = true)), listOf(found("/a.mp3", 5)))
        assertTrue(back.added.isEmpty() && back.updated.single().let { it.id == 1L && !it.missing })
    }

    @Test fun suggestionsAreStableForADayAndRotateAfterIt() {
        val catalog = Catalog(many)
        fun shape(day: Long, spin: Int) = suggest(catalog, emptyList(), NOW, day, spin)!!.let { home ->
            home.speedDial.map { it.id } to home.mixes.map { mix -> mix.key to mix.tracks.map { it.id } }
        }
        assertEquals(shape(20_000, 0), shape(20_000, 0))
        assertNotEquals(shape(20_000, 0), shape(20_001, 0))
        assertNotEquals(shape(20_000, 0), shape(20_000, 1))
        val home = suggest(catalog, emptyList(), NOW, 20_000, 0)!!
        assertFalse(home.personal)
        assertEquals(9, home.speedDial.size)
        assertEquals(10, home.mixes.single { it.key == "remix" }.tracks.size)
        assertTrue(home.mixes.all { it.tracks.size <= 40 && it.covers.size in 1..4 })
        assertNull(suggest(Catalog(many.map { it.copy(missing = true) }), emptyList(), NOW, 1, 0))
    }

    @Test fun historyRanksFavouritesAndFindsNeglectedAlbums() {
        fun plays(id: Long, count: Int, days: Long) = List(count) { Play(id, NOW - days * DAY - 60) }
        // Four old listens weigh less than three from yesterday.
        val home = suggest(Catalog(many), plays(11, 3, 1) + plays(55, 4, 200) + plays(31, 1, 0), NOW, 1, 0)!!
        assertTrue(home.personal)
        assertEquals(4, home.week)
        assertEquals(11L, home.speedDial[0].id)
        assertEquals(listOf("Record 3", "Record 1"), home.recent.map { it.name })
        assertTrue(home.forgotten.none { it.album.name in setOf("Record 1", "Record 3") })
        assertTrue(home.forgotten.filter { it.idleDays != null }.all { it.album.name == "Record 5" && it.idleDays == 200 })
    }

    @Test fun recentMusicIsListedByAlbumAndLooseSongsStandAlone() {
        val catalog = Catalog(listOf(song(1, album = "Old"), song(2, album = "Mixed"), song(3, album = ""), song(4, album = "New"), song(5, album = "mixed"), song(6, album = ""), song(7, album = "Gone", missing = true)))
        // An album is as recent as its latest song.
        assertEquals(listOf("song:6", "album:Mixed", "album:New", "song:3", "album:Old"), recentlyAdded(catalog).map { it.key })
        val plays = listOf(Play(4, NOW - 50), Play(1, NOW - 40), Play(3, NOW - 30), Play(4, NOW - 20), Play(7, NOW), Play(99, NOW))
        assertEquals(listOf("album:New", "song:3", "album:Old"), recentlyPlayed(catalog, plays).map { it.key })
        assertTrue(recentlyPlayed(catalog, emptyList()).isEmpty())
    }

    @Test fun dislikedSongsAreNotSuggested() {
        val disliked = (1L..100).toSet()
        val home = suggest(Catalog(many), List(9) { Play(it + 1L, NOW - 60) }, NOW, 1, 0, disliked)!!
        assertTrue(home.speedDial.none { it.id in disliked } && home.mixes.isNotEmpty() && home.mixes.all { mix -> mix.tracks.none { it.id in disliked } })
        // They still count as listened to, and a library of nothing else still suggests something.
        assertEquals(9, home.week)
        assertEquals(9, suggest(Catalog(many), emptyList(), NOW, 1, 0, many.map { it.id }.toSet())!!.speedDial.size)
    }

    @Test fun offersFitWhatWasAskedFor() {
        val seeds = many.take(3)
        val plays = List(20) { Play(it + 1L, NOW - 60) }
        fun ids(kin: Kin) = offers(kin, seeds, many, plays, emptyList(), Random(1)).map { it.id }
        assertTrue(Kin.entries.all { kin -> ids(kin).isNotEmpty() && ids(kin).none { id -> seeds.any { it.id == id } } })
        assertTrue(ids(Kin.Familiar).all { it <= 20 } && ids(Kin.Discover).all { it > 20 })
        assertTrue(offers(Kin.Deep, seeds, many, plays, emptyList(), Random(1)).all { song -> seeds.any { it.artist == song.artist } })
        assertTrue(offers(Kin.Similar, seeds, seeds, plays, emptyList()).isEmpty())
    }

    @Test fun mixesBeginWithTheSeedAndSpreadArtists() {
        val mix = mixFrom(listOf(many[4]), many, emptyList(), Random(3))
        assertEquals(many[4].id, mix.first().id)
        assertEquals(mix.size, mix.distinctBy { it.id }.size)
        assertTrue(mix.size in 20..40)
        assertTrue(mix.count { it.genre == many[4].genre } > mix.size / 2)
        assertTrue(mixFrom(emptyList(), many, emptyList()).isEmpty())
    }

    @Test fun statsCountStreaksAndPeriods() {
        val zone = ZoneId.of("UTC")
        val days = listOf(0L, 1, 2, 10, 11, 12, 13, 400)
        val stats = stats(Catalog(many), days.map { Play(1, NOW - it * DAY) } + Play(999, NOW), Period.Week, Instant.ofEpochSecond(NOW), zone)
        assertEquals(3, stats.plays)
        assertEquals(600_000L, stats.listenedMs)
        assertEquals(4, stats.bestStreak)
        assertEquals(3, stats.streak)
        assertEquals("Artist 1" to 3, stats.artists.single())
        assertEquals(3, stats.hours.sum())
    }

    @Test fun lyricsAreReadInOrder() {
        val lines = parseLyrics("[ar:Someone]\n[offset:500]\n[00:10.50][00:30]Chorus\n[00:20.000]<00:20.10>One <00:21.00>two\nsecond half\n[Verse: Guest]")
        assertEquals(listOf(10_000L, 19_500L, 19_500L, 19_500L, 29_500L), lines.map { it.atMs })
        assertEquals("One two", lines[1].text)
        assertEquals(listOf(null, null, null), parseLyrics("[00:00.00]a\n\n\n[00:00.00]b\n\n").map { it.atMs })
        assertTrue(parseLyrics("").isEmpty())
    }

    @Test fun id3LyricsSkipTheirDescription() {
        assertEquals("Words", decodeUslt(byteArrayOf(3) + "engdesc\u0000Words".toByteArray()))
        val wide = byteArrayOf(1) + "eng".toByteArray() + byteArrayOf(-1, -2, 0, 0) + byteArrayOf(-1, -2) + "Ночь".toByteArray(Charsets.UTF_16LE)
        assertEquals("Ночь", decodeUslt(wide))
        assertNull(decodeUslt(byteArrayOf(0, 1)))
    }

    @Test fun onlineLyricsHaveToBeTheSameSong() {
        fun entry(title: String, artist: String, seconds: Int, synced: String) =
            """{"trackName":"$title","artistName":"$artist","duration":$seconds,"syncedLyrics":"$synced","plainLyrics":"plain"}"""
        val track = song(1, "Halo (Remastered 2011)", "Beyoncé")
        assertEquals("right", bestLyrics(track, JSONArray("[${entry("Halo", "Other", 200, "a")},${entry("Halo", "Beyonce", 230, "b")},${entry("Halo", "Beyonce", 201, "right")}]")))
        assertNull(bestLyrics(track, JSONArray("[${entry("Hello", "Beyonce", 200, "a")}]")))
        assertEquals("", bestLyrics(track, JSONArray("""[{"trackName":"Halo","artistName":"Beyonce","duration":200,"syncedLyrics":null,"plainLyrics":null,"instrumental":true}]""")))
    }

    @Test fun playlistsFromAComputerFindTheirSongs() {
        val songs = listOf(song(1, path = "/storage/emulated/0/Music/A/01 Song.mp3"), song(2, path = "/storage/emulated/0/Music/B/01 Song.mp3"))
        val paths = M3u.paths("#EXTM3U\n#EXTINF:1,x\nD:\\Music\\B\\01 Song.mp3\nhttp://radio/x\n..\\A\\01 song.MP3\nC:\\gone.mp3\n")
        assertEquals(listOf(2L, 1L, null), M3u.match(paths, songs).map { it?.id })
        assertEquals("é", M3u.decode(byteArrayOf(0xE9.toByte())))
        assertEquals(songs.map { it.path }, M3u.paths(M3u.write(songs)))
    }
}
