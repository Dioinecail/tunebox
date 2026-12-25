package com.cptcrabhands.soulgem.play

import androidx.media3.common.C
import androidx.media3.common.audio.AudioProcessor
import androidx.media3.common.audio.BaseAudioProcessor
import java.nio.ByteBuffer

/** Applies the equalizer to everything that plays and shows it to the visualizers. */
class SoundProcessor : BaseAudioProcessor() {
    private var eq: Equalizer? = null
    private var frame = DoubleArray(2)
    private var mixed = FloatArray(4096)

    override fun onConfigure(format: AudioProcessor.AudioFormat): AudioProcessor.AudioFormat {
        if (format.encoding != C.ENCODING_PCM_16BIT) throw AudioProcessor.UnhandledAudioFormatException(format)
        return format
    }

    override fun onFlush() {
        if (inputAudioFormat == AudioProcessor.AudioFormat.NOT_SET) return
        frame = DoubleArray(inputAudioFormat.channelCount)
        eq = Equalizer(inputAudioFormat.sampleRate, inputAudioFormat.channelCount, Eq.effective)
        Spectrum.restart(inputAudioFormat.sampleRate)
    }

    override fun queueInput(input: ByteBuffer) {
        val eq = eq ?: return
        eq.update(Eq.effective)
        val channels = frame.size
        val frames = input.remaining() / (2 * channels)
        val output = replaceOutputBuffer(frames * 2 * channels)
        if (mixed.size < frames) mixed = FloatArray(frames)
        val plain = eq.idle
        var clipped = false
        for (i in 0 until frames) {
            var sum = 0.0
            for (c in 0 until channels) frame[c] = input.short / 32768.0
            if (!plain) eq.run(frame)
            for (c in 0 until channels) {
                val value = frame[c]
                sum += value
                if (value > 1.0 || value < -1.0) clipped = true
                output.putShort(Math.round(value * 32768).coerceIn(-32768, 32767).toShort())
            }
            mixed[i] = (sum / channels).toFloat()
        }
        output.flip()
        if (clipped) Eq.clippedAt = System.nanoTime()
        Spectrum.push(mixed, frames)
    }
}
