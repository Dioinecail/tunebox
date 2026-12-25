package com.cptcrabhands.soulgem.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.cptcrabhands.soulgem.data.Group
import com.cptcrabhands.soulgem.data.Kind
import com.cptcrabhands.soulgem.data.Library
import com.cptcrabhands.soulgem.data.Track
import com.cptcrabhands.soulgem.data.mixFrom
import com.cptcrabhands.soulgem.play.Playback

enum class Tab(val label: String, val glyph: Glyph) {
    Home("Home", Glyph.Home), Library("Library", Glyph.Library), Playlists("Playlists", Glyph.Playlists), Profile("Profile", Glyph.Person)
}

sealed interface Page {
    data class Songs(val kind: Kind, val name: String) : Page
    data class List(val id: Long) : Page
    data object Equalizer : Page
    data object Settings : Page
}

/** What a menu or a dialog is about. */
class Subject(
    val title: String, val detail: String, val tracks: List<Track>,
    /** Offers to go to its album and artist. */
    val song: Track? = null,
    /** More actions, such as removing it from the list it is in. */
    val extra: List<Triple<Glyph, String, () -> Unit>> = emptyList(),
)

/** Where the listener is in the app. */
object Nav {
    var tab by mutableStateOf(Tab.Home)
        private set
    private val stacks = Tab.entries.associateWith { mutableStateListOf<Page>() }
    val stack get() = stacks[tab]!!
    val page get() = stack.lastOrNull()

    var player by mutableStateOf(false)
    var menu by mutableStateOf<Subject?>(null)
    var details by mutableStateOf<Track?>(null)
    /** Songs waiting for a playlist to be picked. */
    var collecting by mutableStateOf<List<Track>?>(null)

    fun go(to: Tab) {
        if (tab == to) stack.clear() else tab = to
    }
    fun open(page: Page) {
        player = false
        menu = null
        if (this.page != page) stack.add(page)
    }
    fun open(group: Group) = open(Page.Songs(group.kind, group.name))
    fun back() { stack.removeLastOrNull() }
}

fun menuFor(track: Track, extra: List<Triple<Glyph, String, () -> Unit>> = emptyList()) {
    Nav.menu = Subject(track.title, listOf(track.artist, track.album).filter { it.isNotBlank() }.joinToString(" · "), listOf(track), track, extra)
}
fun menuFor(group: Group) {
    Nav.menu = Subject(group.shownName(), com.cptcrabhands.soulgem.data.songs(group.tracks.size), group.tracks)
}

fun Group.shownName() = when {
    kind == Kind.Folder -> name.substringAfterLast('/').let { if (name.count { c -> c == '/' } <= 3 && it == "0") "Internal storage" else it }
    name.isEmpty() -> "Unknown ${kind.name.lowercase()}"
    else -> name
}

fun startMix(seeds: List<Track>) {
    val mix = mixFrom(seeds.filter { !it.missing }, Library.catalog.value.tracks, Library.playlists.value)
    if (mix.size < 2) return Playback.notice("There aren’t enough songs for a mix yet.")
    Playback.play(mix, 0, shuffle = false)
}
