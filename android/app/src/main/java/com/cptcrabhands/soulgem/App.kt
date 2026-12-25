package com.cptcrabhands.soulgem

import android.app.Application
import com.cptcrabhands.soulgem.data.Library
import com.cptcrabhands.soulgem.data.Settings
import com.cptcrabhands.soulgem.play.Eq
import com.cptcrabhands.soulgem.play.Playback

class App : Application() {
    override fun onCreate() {
        super.onCreate()
        Settings.load(this)
        Library.start(this)
        Eq.load()
        Playback.start(this)
    }
}
