package com.cptcrabhands.soulgem.data

import android.content.Context
import android.content.SharedPreferences
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

/** A choice that is remembered on this phone. */
class Setting<T>(first: T, private val read: SharedPreferences.() -> T?, private val write: SharedPreferences.Editor.(T) -> Unit) {
    private val state = MutableStateFlow(first)
    val flow: StateFlow<T> = state.asStateFlow()
    val value get() = state.value
    fun load() { Settings.prefs.read()?.let { state.value = it } }
    fun set(value: T) {
        state.value = value
        Settings.prefs.edit().also { it.write(value) }.apply()
    }
}

object Settings {
    lateinit var prefs: SharedPreferences
        private set

    private fun text(key: String, first: String) = Setting(first, { getString(key, null) }, { putString(key, it) })
    private fun switch(key: String, first: Boolean) = Setting(first, { if (contains(key)) getBoolean(key, first) else null }, { putBoolean(key, it) })

    val theme = text("theme", "Default")
    val visual = text("visual", "riff")
    /** Where the visualizer gets its colors: theme, original or cover. */
    val inks = text("visual-colors", "theme")
    /** Whether the bar shows the cover as a big record or as a square. */
    val disc = switch("bar-disc", true)
    /** What the player shows above its buttons: cover, record or visual. */
    val view = text("player-view", "cover")
    val lyricsOnline = switch("lyrics-online", true)
    val awake = switch("awake", true)
    val sort = text("sort", Sort.Title.name)
    val reverse = switch("sort-reverse", false)
    /** Shorter files are taken for voice messages and other clips. */
    val leastSeconds = Setting(30, { if (contains("least-seconds")) getInt("least-seconds", 30) else null }, { putInt("least-seconds", it) })
    val ignored = Setting<Set<String>>(emptySet(), { getStringSet("ignored", null)?.toSet() }, { putStringSet("ignored", it) })

    fun load(context: Context) {
        prefs = context.getSharedPreferences("settings", Context.MODE_PRIVATE)
        listOf(theme, visual, inks, disc, view, lyricsOnline, awake, sort, reverse, leastSeconds, ignored).forEach { it.load() }
    }
}
