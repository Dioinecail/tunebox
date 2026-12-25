package com.cptcrabhands.soulgem.play

import com.cptcrabhands.soulgem.data.Library
import com.cptcrabhands.soulgem.data.Settings
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch

/** The equalizer's settings. The audio thread reads [effective]. */
object Eq {
    data class State(val on: Boolean, val curve: EqCurve, val profile: String?)

    private val flat = EqCurve()
    private val _state = MutableStateFlow(State(false, flat, null))
    val state: StateFlow<State> = _state
    private val _profiles = MutableStateFlow<List<Pair<String, EqCurve>>>(emptyList())
    val profiles: StateFlow<List<Pair<String, EqCurve>>> = _profiles
    @Volatile var effective = flat
        private set
    /** When a sample last went over full scale, in nanoseconds. */
    @Volatile var clippedAt = 0L

    fun load() {
        val prefs = Settings.prefs
        show(State(prefs.getBoolean("eq-on", false), prefs.getString("eq-curve", null)?.let(EqCurve::of) ?: flat, prefs.getString("eq-profile", null)))
        Library.scope.launch(Dispatchers.IO) { refresh() }
    }

    private fun show(state: State) {
        _state.value = state
        effective = if (state.on) state.curve else flat
    }

    private fun set(state: State) {
        show(state)
        Settings.prefs.edit().putBoolean("eq-on", state.on).putString("eq-curve", state.curve.json()).putString("eq-profile", state.profile).apply()
    }

    fun turn(on: Boolean) = set(_state.value.copy(on = on))
    fun change(curve: EqCurve) = set(_state.value.copy(curve = curve))
    fun reset() = set(_state.value.copy(curve = flat, profile = null))
    fun use(name: String) { _profiles.value.find { it.first == name }?.let { set(State(true, it.second, name)) } }

    private fun refresh() { _profiles.value = Library.store.eqProfiles().mapNotNull { (name, json) -> EqCurve.of(json)?.let { name to it } } }
    fun save(name: String) {
        val curve = _state.value.curve
        set(_state.value.copy(profile = name))
        Library.scope.launch(Dispatchers.IO) { Library.store.saveEqProfile(name, curve.json()); refresh() }
    }
    fun delete(name: String) {
        if (_state.value.profile == name) set(_state.value.copy(profile = null))
        Library.scope.launch(Dispatchers.IO) { Library.store.deleteEqProfile(name); refresh() }
    }
}
