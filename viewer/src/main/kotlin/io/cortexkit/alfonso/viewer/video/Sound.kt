package io.cortexkit.alfonso.viewer.video

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioManager
import android.os.Handler

/**
 * The right to be heard. Other apps' music pauses while this one plays, and goes on afterwards. [onSilence] is called
 * when this one has to be quiet: a call comes, another app plays, or the headphones are pulled out and everybody in the
 * room would hear it.
 */
internal class Sound(private val context: Context, private val handler: Handler, private val onSilence: () -> Unit) {
    val attributes: AudioAttributes = AudioAttributes.Builder()
        .setUsage(AudioAttributes.USAGE_MEDIA)
        .setContentType(AudioAttributes.CONTENT_TYPE_MOVIE)
        .build()

    private val manager = context.getSystemService(AudioManager::class.java)

    // "Transient" is what lets the music come back by itself.
    private val request = AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN_TRANSIENT)
        .setAudioAttributes(attributes)
        // A message of another app makes the video quieter for a moment. Android does that by itself, and it's no reason to stop.
        .setOnAudioFocusChangeListener({ if (it == AudioManager.AUDIOFOCUS_LOSS || it == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT) beQuiet() }, handler)
        .build()

    private val unplugged = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) = beQuiet()
    }
    private var isOurs = false

    private fun beQuiet() {
        // It can still arrive after the video has stopped by itself.
        if (isOurs) onSilence()
    }

    /** False when nobody may play now, for example during a call. */
    fun take(): Boolean {
        if (isOurs) return true
        if (manager.requestAudioFocus(request) != AudioManager.AUDIOFOCUS_REQUEST_GRANTED) return false
        context.registerReceiver(unplugged, IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY), null, handler)
        isOurs = true
        return true
    }

    fun giveBack() {
        if (!isOurs) return
        isOurs = false
        context.unregisterReceiver(unplugged)
        manager.abandonAudioFocusRequest(request)
    }
}
