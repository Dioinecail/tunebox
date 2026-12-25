package com.cptcrabhands.soulgem.play

import kotlin.random.Random

/** The order songs play in while shuffled, as indices into the queue. */
object Order {
    /** The current song stays first and the rest is random. */
    fun shuffled(count: Int, current: Int, random: Random = Random.Default): List<Int> =
        listOfNotNull(current.takeIf { it in 0 until count }) + (0 until count).filter { it != current }.shuffled(random)

    /** Songs were inserted into the queue at [at]. They play right after the song
     *  that was at [after], or at the end. */
    fun inserted(order: List<Int>, at: Int, count: Int, after: Int?): List<Int> {
        val moved = order.map { if (it >= at) it + count else it }
        val place = after?.let { order.indexOf(it) + 1 }?.takeIf { it > 0 } ?: moved.size
        return moved.take(place) + (at until at + count) + moved.drop(place)
    }

    fun <T> moved(order: List<T>, from: Int, to: Int): List<T> =
        order.toMutableList().apply { if (from in indices && to in indices) add(to, removeAt(from)) }
}

/** Counts a song as played once enough of it was actually heard. Skipping through
 *  a song or seeking to its end does not make it a favourite. */
class Listen {
    private var key: String? = null
    private var position = 0L
    private var heard = 0L
    private var counted = false

    fun update(key: String, position: Long, duration: Long): Boolean {
        // Repeating a song starts it over.
        if (this.key != key || counted && position + 2000 < this.position) {
            this.key = key
            this.position = 0
            heard = 0
            counted = false
        }
        val step = position - this.position
        if (step in 0 until 2000) heard += step
        this.position = position
        val enough = if (duration > 0) minOf(30_000, duration / 2) else 30_000
        val count = !counted && heard > 0 && heard >= enough
        counted = counted || count
        return count
    }
}
