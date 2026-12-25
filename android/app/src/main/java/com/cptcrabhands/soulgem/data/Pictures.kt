package com.cptcrabhands.soulgem.data

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.media.MediaMetadataRetriever
import android.net.Uri
import android.os.Build
import android.util.Size
import java.io.IOException

/** A song's cover, about [side] pixels wide. Throws when it has none. */
fun Context.picture(song: Uri, side: Int): Bitmap {
    if (Build.VERSION.SDK_INT >= 29) return contentResolver.loadThumbnail(song, Size(side, side), null)
    // The album's picture, which may be one from its folder, or else the one inside the song.
    val data = try {
        contentResolver.openInputStream(Uri.withAppendedPath(song, "albumart"))?.use { it.readBytes() }
    } catch (_: Exception) {
        null
    } ?: inside(song) ?: throw IOException("No cover")
    val options = BitmapFactory.Options().apply { inJustDecodeBounds = true }
    BitmapFactory.decodeByteArray(data, 0, data.size, options)
    options.inSampleSize = 1
    while (minOf(options.outWidth, options.outHeight) / (options.inSampleSize * 2) >= side) options.inSampleSize *= 2
    options.inJustDecodeBounds = false
    return BitmapFactory.decodeByteArray(data, 0, data.size, options) ?: throw IOException("Not a picture")
}

private fun Context.inside(song: Uri): ByteArray? {
    val reader = MediaMetadataRetriever()
    try {
        reader.setDataSource(this, song)
        return reader.embeddedPicture
    } finally {
        reader.release()
    }
}
