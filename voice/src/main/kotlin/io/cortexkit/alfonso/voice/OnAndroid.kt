package io.cortexkit.alfonso.voice

import android.Manifest
import android.annotation.SuppressLint
import android.content.Context
import android.content.pm.PackageManager
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioFormat
import android.media.AudioManager
import android.media.AudioRecord
import android.media.AudioRecordingConfiguration
import android.media.MediaRecorder
import android.os.Handler
import android.os.Looper
import android.os.Process
import java.io.Closeable
import java.util.concurrent.Executor
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit

/** Android keeps the sound of so many seconds while a slow storage holds up the writing. */
private const val SECONDS_KEPT = 4

internal fun partsOf(context: Context): RecorderParts {
    val audio = context.getSystemService(AudioManager::class.java)
    return RecorderParts(
        AndroidMicrophone(context),
        AndroidQuiet(audio),
        Disk,
        // Ringing counts: the person hears it, and so would the recording.
        isCall = { audio.mode != AudioManager.MODE_NORMAL },
    )
}

/** One thread, so that a recording begins only after the one before has let go of the microphone. */
internal val voiceThread: Executor = oneThread("voice") {
    // On a busy phone, an ordinary thread could come too late for the last tenth of a second.
    Process.setThreadPriority(Process.THREAD_PRIORITY_AUDIO)
}

/** It ends when it has had nothing to do for ten seconds. */
internal fun oneThread(name: String, atStart: () -> Unit = {}): Executor =
    ThreadPoolExecutor(1, 1, 10, TimeUnit.SECONDS, LinkedBlockingQueue()) { work ->
        Thread({
            atStart()
            work.run()
        }, name)
    }.apply { allowCoreThreadTimeOut(true) }

internal object MainThread : Executor {
    private val handler = Handler(Looper.getMainLooper())

    /** Never at once, also when it's the main thread that calls. So nobody hears of a recording before they have it. */
    override fun execute(work: Runnable) {
        handler.post(work)
    }

    fun later(milliseconds: Long, work: Runnable) {
        handler.postDelayed(work, milliseconds)
    }
}

internal class AndroidMicrophone(private val context: Context) : Microphone {
    override fun open(): OpenMicrophone {
        if (!context.packageManager.hasSystemFeature(PackageManager.FEATURE_MICROPHONE)) throw Hindrance(Why.NoMicrophone)
        if (context.checkSelfPermission(Manifest.permission.RECORD_AUDIO) != PackageManager.PERMISSION_GRANTED) {
            throw Hindrance(Why.NotAllowed)
        }
        val record = make()
        try {
            return AndroidOpenMicrophone(record)
        } catch (e: Throwable) {
            record.release()
            throw e
        }
    }

    @SuppressLint("MissingPermission") // It was looked at one line before the only call.
    private fun make(): AudioRecord {
        val format = AudioFormat.Builder()
            .setSampleRate(SAMPLES_A_SECOND)
            .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
            .setChannelMask(AudioFormat.CHANNEL_IN_MONO)
            .build()
        val least = AudioRecord.getMinBufferSize(SAMPLES_A_SECOND, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_16BIT)
        return try {
            AudioRecord.Builder()
                // Android then leaves out what makes a voice pleasant for people and hard for an engine.
                .setAudioSource(MediaRecorder.AudioSource.VOICE_RECOGNITION)
                .setAudioFormat(format)
                .setBufferSizeInBytes(maxOf(least, SECONDS_KEPT * SAMPLES_A_SECOND * BYTES_A_SAMPLE))
                .build()
        } catch (_: UnsupportedOperationException) {
            // Android's word for every microphone that can't be opened.
            throw Hindrance(Why.MicrophoneFails)
        }
    }
}

private class AndroidOpenMicrophone(private val record: AudioRecord) : OpenMicrophone {
    @Volatile override var isSilenced = false
        private set

    private val changes = object : AudioManager.AudioRecordingCallback() {
        override fun onRecordingConfigChanged(configurations: List<AudioRecordingConfiguration>) {
            val ours = configurations.find { it.clientAudioSessionId == record.audioSessionId } ?: return
            isSilenced = ours.isClientSilenced
        }
    }

    init {
        // Since Android 10, whoever loses the microphone isn't told so by reading. The sound goes on, but as silence.
        record.registerAudioRecordingCallback(Runnable::run, changes)
        try {
            record.startRecording()
            if (record.recordingState != AudioRecord.RECORDSTATE_RECORDING) throw Hindrance(Why.MicrophoneFails)
        } catch (e: Throwable) {
            record.unregisterAudioRecordingCallback(changes)
            throw e
        }
    }

    override fun read(sound: ByteArray): Int {
        val count = record.read(sound, 0, sound.size, AudioRecord.READ_NON_BLOCKING)
        if (count < 0) throw Hindrance(Why.MicrophoneFails)
        return count
    }

    override fun close() {
        record.unregisterAudioRecordingCallback(changes)
        // Stops it first.
        record.release()
    }
}

internal class AndroidQuiet(private val audio: AudioManager) : Quiet {
    override fun ask(onTaken: () -> Unit): Closeable {
        // "Exclusive" also keeps the sounds of notifications out of the recording. Music stops and goes on afterwards.
        val request = AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN_TRANSIENT_EXCLUSIVE)
            .setAudioAttributes(
                AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_ASSISTANT)
                    .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
                    .build(),
            )
            .setOnAudioFocusChangeListener({ change ->
                // The third loss, where one may go on more quietly, is for a short announcement. Nobody's speech has to end for that.
                if (change == AudioManager.AUDIOFOCUS_LOSS || change == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT) onTaken()
            }, Handler(Looper.getMainLooper()))
            .build()
        audio.requestAudioFocus(request)
        return Closeable { audio.abandonAudioFocusRequest(request) }
    }
}
