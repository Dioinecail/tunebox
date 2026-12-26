package com.cptcrabhands.soulgem.data

import android.content.ContentValues
import android.content.Context
import android.database.Cursor
import android.database.sqlite.SQLiteDatabase
import android.database.sqlite.SQLiteOpenHelper

private const val FAVORITES = "CREATE TABLE favorites (id INTEGER PRIMARY KEY, track_id INTEGER NOT NULL UNIQUE REFERENCES tracks(id) ON DELETE CASCADE, added_at INTEGER NOT NULL)"
private const val DISLIKES = "CREATE TABLE dislikes (track_id INTEGER PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE)"

/** The library on disk. Call it from a background thread. */
class Store(context: Context) : SQLiteOpenHelper(context, "soulgem.sqlite3", null, 3) {
    override fun onConfigure(db: SQLiteDatabase) {
        db.setForeignKeyConstraintsEnabled(true)
        db.enableWriteAheadLogging()
    }

    override fun onCreate(db: SQLiteDatabase) {
        for (statement in listOf(
            """CREATE TABLE tracks (id INTEGER PRIMARY KEY, media_id INTEGER NOT NULL, path TEXT NOT NULL UNIQUE,
                title TEXT NOT NULL, artist TEXT NOT NULL, album TEXT NOT NULL, album_artist TEXT NOT NULL, genre TEXT NOT NULL,
                year INTEGER, disc INTEGER, number INTEGER, duration_ms INTEGER NOT NULL, size INTEGER NOT NULL,
                added_at INTEGER NOT NULL, missing INTEGER NOT NULL DEFAULT 0)""",
            "CREATE TABLE plays (id INTEGER PRIMARY KEY, track_id INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE, played_at INTEGER NOT NULL)",
            "CREATE INDEX plays_by_track ON plays(track_id)",
            "CREATE TABLE playlists (id INTEGER PRIMARY KEY, name TEXT NOT NULL)",
            """CREATE TABLE entries (id INTEGER PRIMARY KEY, playlist_id INTEGER NOT NULL REFERENCES playlists(id) ON DELETE CASCADE,
                track_id INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE, position INTEGER NOT NULL)""",
            "CREATE INDEX entries_by_place ON entries(playlist_id,position)",
            "CREATE INDEX entries_by_track ON entries(track_id)",
            // Kind is 'text', 'instrumental' or 'none', which means nothing was found online.
            """CREATE TABLE lyrics (track_id INTEGER PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE, kind TEXT NOT NULL,
                text TEXT NOT NULL DEFAULT '', chosen INTEGER NOT NULL DEFAULT 0, checked_at INTEGER NOT NULL)""",
            "CREATE TABLE eq_profiles (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE COLLATE NOCASE, curve TEXT NOT NULL)",
            FAVORITES, DISLIKES,
        )) db.execSQL(statement)
    }

    override fun onUpgrade(db: SQLiteDatabase, from: Int, to: Int) {
        if (from < 2) db.execSQL(FAVORITES)
        if (from < 3) db.execSQL(DISLIKES)
    }

    private fun <T> list(sql: String, vararg args: String, map: (Cursor) -> T): List<T> =
        readableDatabase.rawQuery(sql, args).use { c -> buildList(c.count) { while (c.moveToNext()) add(map(c)) } }

    private inline fun <T> change(work: SQLiteDatabase.() -> T): T {
        val db = writableDatabase
        db.beginTransaction()
        try {
            return db.work().also { db.setTransactionSuccessful() }
        } finally {
            db.endTransaction()
        }
    }

    fun tracks() = list("SELECT id,media_id,path,title,artist,album,album_artist,genre,year,disc,number,duration_ms,size,added_at,missing FROM tracks") {
        fun number(column: Int) = if (it.isNull(column)) null else it.getInt(column)
        Track(it.getLong(0), it.getLong(1), it.getString(2), it.getString(3), it.getString(4), it.getString(5), it.getString(6), it.getString(7),
            number(8), number(9), number(10), it.getLong(11), it.getLong(12), it.getLong(13), it.getInt(14) != 0)
    }

    private fun values(track: Track) = ContentValues().apply {
        put("media_id", track.mediaId); put("path", track.path); put("title", track.title); put("artist", track.artist)
        put("album", track.album); put("album_artist", track.albumArtist); put("genre", track.genre)
        put("year", track.year); put("disc", track.disc); put("number", track.number)
        put("duration_ms", track.durationMs); put("size", track.size); put("added_at", track.addedAt); put("missing", if (track.missing) 1 else 0)
    }

    fun apply(changes: Changes) = change {
        // Two files may have swapped names, so free every path before setting it.
        for (track in changes.updated) execSQL("UPDATE tracks SET path='moving:'||id WHERE id=?", arrayOf(track.id))
        for (track in changes.updated + changes.missing) update("tracks", values(track), "id=?", arrayOf(track.id.toString()))
        for (track in changes.added) insertOrThrow("tracks", null, values(track))
    }

    fun plays() = list("SELECT track_id,played_at FROM plays ORDER BY played_at") { Play(it.getLong(0), it.getLong(1)) }
    fun addPlay(play: Play) = writableDatabase.execSQL(
        "INSERT INTO plays(track_id,played_at) SELECT id,? FROM tracks WHERE id=?", arrayOf(play.at, play.track))
    fun clearPlays() = writableDatabase.execSQL("DELETE FROM plays")

    /** The newest first. */
    fun favorites(): Set<Long> = list("SELECT track_id FROM favorites ORDER BY id DESC") { it.getLong(0) }.toSet()
    fun dislikes(): Set<Long> = list("SELECT track_id FROM dislikes") { it.getLong(0) }.toSet()
    /** A song is liked, disliked or, for null, neither. */
    fun rate(track: Long, liked: Boolean?, now: Long) = change {
        execSQL("DELETE FROM favorites WHERE track_id=?", arrayOf(track))
        execSQL("DELETE FROM dislikes WHERE track_id=?", arrayOf(track))
        if (liked == true) execSQL("INSERT INTO favorites(track_id,added_at) SELECT id,? FROM tracks WHERE id=?", arrayOf(now, track))
        if (liked == false) execSQL("INSERT INTO dislikes(track_id) SELECT id FROM tracks WHERE id=?", arrayOf(track))
    }

    fun playlists(): List<Playlist> {
        val entries = list("SELECT playlist_id,id,track_id FROM entries ORDER BY playlist_id,position") {
            it.getLong(0) to Playlist.Entry(it.getLong(1), it.getLong(2))
        }.groupBy({ it.first }, { it.second })
        return list("SELECT id,name FROM playlists ORDER BY name COLLATE NOCASE,id") {
            Playlist(it.getLong(0), it.getString(1), entries[it.getLong(0)].orEmpty())
        }
    }

    fun createPlaylist(name: String, tracks: List<Long>): Long = change {
        val id = insertOrThrow("playlists", null, ContentValues().apply { put("name", name) })
        append(id, tracks)
        id
    }

    private fun SQLiteDatabase.append(playlist: Long, tracks: List<Long>) {
        val from = rawQuery("SELECT coalesce(max(position)+1,0) FROM entries WHERE playlist_id=?", arrayOf(playlist.toString())).use { it.moveToFirst(); it.getInt(0) }
        tracks.forEachIndexed { i, track ->
            execSQL("INSERT INTO entries(playlist_id,track_id,position) VALUES(?,?,?)", arrayOf(playlist, track, from + i))
        }
    }

    fun addToPlaylist(id: Long, tracks: List<Long>) = change { append(id, tracks) }
    fun renamePlaylist(id: Long, name: String) = writableDatabase.execSQL("UPDATE playlists SET name=? WHERE id=?", arrayOf(name, id))
    fun deletePlaylist(id: Long) = writableDatabase.execSQL("DELETE FROM playlists WHERE id=?", arrayOf(id))
    fun removeEntry(id: Long) = writableDatabase.execSQL("DELETE FROM entries WHERE id=?", arrayOf(id))
    fun arrange(entries: List<Long>) = change {
        entries.forEachIndexed { i, id -> execSQL("UPDATE entries SET position=? WHERE id=?", arrayOf(i, id)) }
    }

    class SavedLyrics(val kind: String, val text: String, val chosen: Boolean, val checkedAt: Long)

    fun lyrics(track: Long) = list("SELECT kind,text,chosen,checked_at FROM lyrics WHERE track_id=?", track.toString()) {
        SavedLyrics(it.getString(0), it.getString(1), it.getInt(2) != 0, it.getLong(3))
    }.firstOrNull()
    fun saveLyrics(track: Long, kind: String, text: String, chosen: Boolean, now: Long) = writableDatabase.execSQL(
        "INSERT OR REPLACE INTO lyrics(track_id,kind,text,chosen,checked_at) SELECT id,?,?,?,? FROM tracks WHERE id=?",
        arrayOf(kind, text, if (chosen) 1 else 0, now, track))
    fun forgetLyrics(track: Long) = writableDatabase.execSQL("DELETE FROM lyrics WHERE track_id=?", arrayOf(track))

    fun eqProfiles() = list("SELECT name,curve FROM eq_profiles ORDER BY name COLLATE NOCASE") { it.getString(0) to it.getString(1) }
    fun saveEqProfile(name: String, curve: String) =
        writableDatabase.execSQL("INSERT OR REPLACE INTO eq_profiles(name,curve) VALUES(?,?)", arrayOf(name, curve))
    fun deleteEqProfile(name: String) = writableDatabase.execSQL("DELETE FROM eq_profiles WHERE name=?", arrayOf(name))
}
