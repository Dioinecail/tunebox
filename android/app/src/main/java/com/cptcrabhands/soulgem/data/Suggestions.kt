package com.cptcrabhands.soulgem.data

import kotlin.math.abs
import kotlin.math.exp
import kotlin.math.ln
import kotlin.random.Random

private const val DAY = 86_400L
private const val MIX_SIZE = 40
private const val SPEED_DIAL = 9
private const val SHELF = 14

class Mix(val key: String, val name: String, val detail: String, val tracks: List<Track>) {
    /** Four different albums make a better collage than four of the same. */
    val covers: List<Track> = tracks.distinctBy { fold(it.album) }.take(4)
}

/** An album with the days since its last listen, or null when it was never played. */
class Suggestion(val album: Group, val idleDays: Int?)

class Home(
    val week: Int,
    /** False until there is history, when the speed dial shows random picks. */
    val personal: Boolean,
    val spotlight: Group?,
    val speedDial: List<Track>,
    val mixes: List<Mix>,
    val recent: List<Group>,
    val forgotten: List<Suggestion>,
    val fresh: List<Group>,
)

/** An album, or a song that is on none. */
class Recent(val album: Group?, val song: Track) {
    val key get() = if (album == null) "song:${song.id}" else "album:${album.name}"
}

private fun recent(catalog: Catalog, time: (Track) -> Long?): List<Recent> = catalog.albums
    .flatMap { album -> if (album.name.isEmpty()) album.tracks.map { Recent(null, it) to time(it) } else listOf(Recent(album, album.tracks[0]) to album.tracks.mapNotNull(time).maxOrNull()) }
    .filter { it.second != null }.sortedByDescending { it.second }.map { it.first }

fun recentlyAdded(catalog: Catalog) = recent(catalog) { it.addedAt }
fun recentlyPlayed(catalog: Catalog, plays: List<Play>): List<Recent> {
    val latest = HashMap<Long, Long>()
    for (play in plays) latest.merge(play.track, play.at, ::maxOf)
    return recent(catalog) { latest[it.id] }
}

private fun <T> List<T>.pick(random: Random, count: Int) = shuffled(random).take(count)

/** The same day and spin always produce the same suggestions.
 *  [day] is the listener's local day, so they change at their own midnight. */
fun suggest(catalog: Catalog, plays: List<Play>, now: Long, day: Long, spin: Int, disliked: Set<Long> = emptySet()): Home? {
    if (catalog.tracks.isEmpty()) return null
    val tracks = catalog.tracks.filter { it.id !in disliked }.ifEmpty { catalog.tracks }.sortedBy { it.id }
    val random = Random(day shl 16 xor spin.toLong())
    val present = catalog.tracks.associateBy { it.id }
    val heard = plays.filter { it.track in present }
    val latest = HashMap<Long, Long>()
    val counts = HashMap<Long, Int>()
    // A listen loses half its weight every 30 days, so the dial follows current
    // taste without forgetting long-term favourites at once.
    val weight = HashMap<Long, Double>()
    for (play in heard) {
        latest.merge(play.track, play.at, ::maxOf)
        counts.merge(play.track, 1, Int::plus)
        weight.merge(play.track, 1.0 / (1 + (now - play.at).coerceAtLeast(0) / (30.0 * DAY)), Double::plus)
    }
    val favourites = weight.entries.filter { it.key !in disliked }
        .sortedWith(compareByDescending<Map.Entry<Long, Double>> { it.value }.thenByDescending { latest[it.key]!! }.thenBy { it.key })
        .take(SPEED_DIAL).map { present[it.key]!! }
    val dial = (favourites + tracks.pick(Random(random.nextLong()), SPEED_DIAL * 2)).distinctBy { it.id }.take(SPEED_DIAL)

    val albums = catalog.albums.filter { it.name.isNotEmpty() }
    val lastPlayed = albums.associateWith { album -> album.tracks.mapNotNull { latest[it.id] }.maxOrNull() }
    val recent = albums.filter { (lastPlayed[it] ?: 0) > now - 30 * DAY }.sortedByDescending { lastPlayed[it] }.take(SHELF)
    // Albums that went quiet for three weeks, or that nobody has played yet. Draw
    // from the longest neglected, and lead with music the listener once liked.
    val forgotten = albums.filter { (lastPlayed[it] ?: 0) < now - 21 * DAY }
        .sortedWith(compareBy({ lastPlayed[it] == null }, { lastPlayed[it] ?: 0 }, { a -> a.tracks.maxOf { it.addedAt } }))
        .take(60).pick(Random(random.nextLong()), SHELF)
        .map { album -> Suggestion(album, lastPlayed[album]?.let { ((now - it) / DAY).toInt() }) }
        .sortedBy { it.idleDays == null }
    val fresh = albums.sortedByDescending { a -> a.tracks.maxOf { it.addedAt } }.take(SHELF)

    return Home(
        week = heard.count { it.at > now - 7 * DAY },
        personal = favourites.isNotEmpty(),
        spotlight = albums.randomOrNull(random),
        speedDial = dial,
        mixes = mixes(tracks, heard, latest, counts, now, random),
        recent = recent, forgotten = forgotten, fresh = fresh,
    )
}

private val REMIX = Regex("remix|extended mix|club mix| edit\\)|rework|bootleg|mashup| dub\\)", RegexOption.IGNORE_CASE)

private fun mixes(
    tracks: List<Track>, plays: List<Play>, latest: Map<Long, Long>, counts: Map<Long, Int>, now: Long, random: Random,
): List<Mix> {
    val made = mutableListOf<Mix>()
    fun add(key: String, name: String, detail: String, least: Int, filter: (Track) -> Boolean) {
        val found = tracks.filter(filter)
        if (found.size >= least) made += Mix(key, name, detail, found.pick(random, MIX_SIZE))
    }
    val lately = plays.filter { it.at > now - 45 * DAY }.groupingBy { it.track }.eachCount()
    add("repeat", "Heavy rotation", "What you’ve had on lately", 8) { (lately[it.id] ?: 0) > 1 }
    add("again", "Been a while", "Songs you used to play", 8) { track -> latest[track.id]?.let { it < now - 21 * DAY } == true }
    val personal = made.size

    // Weigh artists and genres by listens, then by how much of them there is.
    fun popular(name: (Track) -> String) = tracks.filter { name(it).isNotBlank() }.groupBy { fold(name(it)) }.values
        .filter { it.size >= 8 }
        .sortedWith(compareByDescending<List<Track>> { list -> list.sumOf { counts[it.id] ?: 0 } }.thenByDescending { it.size })
        .take(9).map { name(it.first()) }.pick(random, 3)
    for (artist in popular { it.artist }) add("artist:$artist", "$artist mix", "Deep cuts and favourites", 8) { fold(it.artist) == fold(artist) }
    for (genre in popular { it.genre }) add("genre:$genre", "$genre mix", "One genre, shuffled", 8) { fold(it.genre) == fold(genre) }

    tracks.mapNotNull { it.year }.filter { it >= 1900 }.groupingBy { it / 10 * 10 }.eachCount().filter { it.value >= 12 }.keys.sorted()
        .randomOrNull(random)?.let { decade -> add("decade", "${decade}s", "Everything from the decade", 12) { it.year != null && it.year / 10 * 10 == decade } }
    add("remix", "Remixes", "Remixes, edits and extended cuts", 4) { REMIX.containsMatchIn(it.title) }
    add("unplayed", "Never played", "Songs still waiting for a first listen", 8) { it.id !in latest }
    // Rotate which mixes lead, but keep the personal ones in front.
    return made.take(personal) + made.drop(personal).shuffled(random)
}

/** What kind of songs to offer below a queue. */
enum class Kin(val label: String) { Similar("Similar"), Familiar("Familiar"), Discover("Discover"), Deep("Deep cuts") }

/** Songs that go with [seeds] but are not among them, best first. */
fun offers(kin: Kin, seeds: List<Track>, tracks: List<Track>, plays: List<Play>, playlists: List<Playlist>, random: Random = Random.Default): List<Track> {
    val ids = seeds.map { it.id }.toSet()
    val artists = seeds.map { fold(it.artist) }.filter { it.isNotEmpty() }.toSet()
    val counts = plays.groupingBy { it.track }.eachCount()
    val fitting = tracks.filter {
        val heard = counts[it.id] ?: 0
        it.id !in ids && when (kin) {
            Kin.Similar -> true
            Kin.Familiar -> heard > 0
            Kin.Discover -> heard == 0
            Kin.Deep -> heard < 2 && fold(it.artist) in artists
        }
    }
    return mixFrom(seeds, fitting, playlists, random).drop(1)
}

private const val SEEDS = 12
private val GENRE_MARKS = charArrayOf(';', '/', ',', '|')

/** About 40 songs that go with the seeds, judged by genre, year, artist and the
 *  playlists that hold them. Begins with the first seed. */
fun mixFrom(seeds: List<Track>, tracks: List<Track>, playlists: List<Playlist>, random: Random = Random.Default): List<Track> {
    val lead = seeds.firstOrNull() ?: return emptyList()
    val from = if (seeds.size > SEEDS) seeds.shuffled(random).take(SEEDS) else seeds
    fun genres(track: Track) = track.genre.split(*GENRE_MARKS).map { fold(it) }.filter { it.isNotEmpty() }
    val all = tracks.associate { it.id to genres(it) }
    val counts = all.values.flatten().groupingBy { it }.eachCount()
    val total = ln(tracks.size.coerceAtLeast(2).toDouble())
    // A genre that covers the whole library says little.
    fun rarity(genre: String) = (1 - ln((counts[genre] ?: 1).toDouble()) / total).coerceIn(0.0, 1.0) * .6 + .4
    fun words(list: List<String>) = list.flatMap { it.split(' ', '-') }.toSet()
    val ids = from.map { it.id }.toSet()
    val company = HashMap<Long, Int>()
    for (list in playlists) if (list.entries.any { it.track in ids }) list.entries.map { it.track }.distinct().forEach { company.merge(it, 1, Int::plus) }
    val most = (company.values.maxOrNull() ?: 1).toDouble()

    fun kin(seed: Track, song: Track): Double {
        val a = genres(seed)
        val b = all[song.id].orEmpty()
        val same = a.filter { it in b }.maxOfOrNull(::rarity)
        // "Alternative Rock" is still near "Rock".
        val genre = same ?: words(a).let { x -> words(b).let { y -> .6 * x.intersect(y).size / x.union(y).size.coerceAtLeast(1) } }
        val year = if (seed.year != null && song.year != null) (abs(seed.year - song.year) / 9.0).let { exp(-it * it) } else .3
        return .36 * (if (seed.artist.isNotBlank() && fold(seed.artist) == fold(song.artist)) 1.0 else 0.0) + .47 * genre + .17 * year
    }
    val scores = tracks.associate { song ->
        // An album has quiet and loud songs. Fitting some of them is enough.
        song.id to from.map { kin(it, song) }.sortedDescending().take(3).average() +
            .25 * (company[song.id] ?: 0) / most + random.nextDouble() * .12
    }
    val ranked = tracks.filter { it.id != lead.id }.sortedByDescending { scores[it.id]!! }
        .distinctBy { fold(it.title) to fold(it.artist) }
    val floor = ranked.take(5).map { scores[it.id]!! }.average() * .5
    var left = ranked.filter { scores[it.id]!! >= floor }.take(MIX_SIZE * 5)
    val chosen = mutableListOf<Track>()
    val artists = hashMapOf(fold(lead.artist) to 1)
    val albums = HashMap<String, Int>()
    // A limit for each artist and album, unless there is too little else.
    for (limit in listOf(3, 5, 9, MIX_SIZE)) left = left.filter { song ->
        val artist = fold(song.artist)
        val album = fold(song.album)
        val full = chosen.size + 1 >= MIX_SIZE || (artists[artist] ?: 0) >= limit || (album.isNotEmpty() && (albums[album] ?: 0) >= limit)
        if (!full) {
            artists.merge(artist, 1, Int::plus)
            albums.merge(album, 1, Int::plus)
            chosen += song
        }
        full
    }
    // Best first, but avoid the same artist twice in a row.
    val order = mutableListOf(lead)
    val rest = chosen.sortedByDescending { scores[it.id]!! }.toMutableList()
    while (rest.isNotEmpty()) {
        val next = rest.indexOfFirst { fold(it.artist) != fold(order.last().artist) }.coerceAtLeast(0)
        order += rest.removeAt(next)
    }
    return order
}
