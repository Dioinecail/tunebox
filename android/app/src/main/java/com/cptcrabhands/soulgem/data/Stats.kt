package com.cptcrabhands.soulgem.data

import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId

enum class Period(val label: String, val days: Long?) {
    Week("7 days", 7), Month("30 days", 30), Year("12 months", 365), All("All time", null)
}

class Stats(
    val plays: Int, val listenedMs: Long,
    /** Days in a row with music, up to today or yesterday. */
    val streak: Int, val bestStreak: Int,
    val songs: List<Pair<Track, Int>>,
    val artists: List<Pair<String, Int>>,
    val albums: List<Pair<Group, Int>>,
    val genres: List<Pair<String, Int>>,
    val hours: IntArray,
    /** Songs of the library that were ever played. */
    val explored: Int, val library: Int,
)

fun stats(catalog: Catalog, plays: List<Play>, period: Period, now: Instant, zone: ZoneId): Stats {
    val today = LocalDate.ofInstant(now, zone)
    val since = period.days?.let { today.minusDays(it - 1).atStartOfDay(zone).toEpochSecond() } ?: 0
    val counted = plays.filter { it.at >= since && it.track in catalog.byId }
    val counts = counted.groupingBy { it.track }.eachCount()
    val top = counts.entries.sortedWith(compareByDescending<Map.Entry<Long, Int>> { it.value }.thenBy { it.key })
        .map { catalog.byId[it.key]!! to it.value }
    fun by(name: (Track) -> String): List<Pair<String, Int>> = top.filter { name(it.first).isNotBlank() }
        .groupBy { fold(name(it.first)) }.values.map { list -> name(list.first().first) to list.sumOf { it.second } }
        .sortedByDescending { it.second }.take(10)

    val days = plays.map { LocalDate.ofInstant(Instant.ofEpochSecond(it.at), zone) }.toSortedSet().toList()
    var best = 0
    var run = 0
    days.forEachIndexed { i, day ->
        run = if (i > 0 && days[i - 1].plusDays(1) == day) run + 1 else 1
        best = maxOf(best, run)
    }
    val current = if (days.isNotEmpty() && days.last() >= today.minusDays(1)) run else 0
    val hours = IntArray(24)
    counted.forEach { hours[Instant.ofEpochSecond(it.at).atZone(zone).hour]++ }
    val ever = plays.mapTo(HashSet()) { it.track }
    return Stats(
        plays = counted.size,
        listenedMs = counts.entries.sumOf { (id, count) -> catalog.byId[id]!!.durationMs * count },
        streak = current, bestStreak = best,
        songs = top.take(10),
        artists = by { it.artist },
        albums = by { it.album }.mapNotNull { (name, count) -> catalog.find(Kind.Album, name)?.let { it to count } },
        genres = by { it.genre }, hours = hours,
        explored = catalog.tracks.count { it.id in ever }, library = catalog.tracks.size,
    )
}
