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
    Home("Home", Glyph.Home), Search("Search", Glyph.Search), Library("Library", Glyph.Library), Profile("Profile", Glyph.Person)
}

/** The lists inside the library. */
enum class Section(val label: String, val glyph: Glyph) {
    Songs("Songs", Glyph.Music), Albums("Albums", Glyph.Album), Playlists("Playlists", Glyph.Playlists), Favorites("Favorites", Glyph.Heart),
    Artists("Artists", Glyph.Artist), Genres("Genres", Glyph.Genre), Folders("Folders", Glyph.Folder),
    Added("Recently added", Glyph.Add), Played("Recently played", Glyph.Clock)
}

sealed interface Page {
    data class Browse(val section: Section) : Page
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
        if (tab == to) while (stack.isNotEmpty()) back() else tab = to
    }
    fun open(page: Page) {
        player = false
        menu = null
        if (this.page != page) stack.add(page)
    }
    fun open(section: Section) = open(Page.Browse(section))
    fun open(group: Group) = open(Page.Songs(group.kind, group.name))
    fun back() { stack.removeLastOrNull()?.let { if (it !in stack) left(tab, it) } }
    /** Called for a page that was closed, whose place in its list no longer matters. */
    var left: (Tab, Page) -> Unit = { _, _ -> }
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
    val mix = mixFrom(seeds.filter { !it.missing }, Library.catalog.value.tracks.filter { it.id !in Library.disliked.value }, Library.playlists.value)
    if (mix.size < 2) return Playback.notice("There aren’t enough songs for a mix yet.")
    Playback.play(mix, 0, shuffle = false, from = if (seeds.size == 1) "${mix[0].title} mix" else "Your mix")
}
