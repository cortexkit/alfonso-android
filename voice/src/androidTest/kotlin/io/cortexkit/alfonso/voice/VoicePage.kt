package io.cortexkit.alfonso.voice

import android.app.Activity
import android.content.ContentProvider
import android.content.ContentValues
import android.database.Cursor
import android.net.Uri
import android.os.Bundle
import android.os.Process
import java.io.File
import java.util.concurrent.atomic.AtomicInteger

/** An empty page. While it's on the screen, the app may record. */
class VoicePage : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        page = this
    }

    override fun onRequestPermissionsResult(request: Int, permissions: Array<String>, results: IntArray) {
        if (request == MicrophonePermission.REQUEST) answers.incrementAndGet()
    }

    companion object {
        val answers = AtomicInteger()
        @Volatile var page: VoicePage? = null
    }
}

/** Records in a process of its own, which a test can end. */
class OtherProcess : ContentProvider() {
    override fun call(method: String, arg: String?, extras: Bundle?): Bundle {
        val recorder = Recorder(partsOf(context!!), voiceThread, MainThread)
        // The page is in the process of the test, so nobody here would count it.
        recorder.screenIs(true)
        recorder.start(File(arg!!), Told())
        return Bundle().apply { putInt(PROCESS, Process.myPid()) }
    }

    override fun onCreate() = true
    override fun query(uri: Uri, p: Array<String>?, s: String?, a: Array<String>?, o: String?): Cursor? = null
    override fun getType(uri: Uri): String? = null
    override fun insert(uri: Uri, values: ContentValues?): Uri? = null
    override fun delete(uri: Uri, s: String?, a: Array<String>?) = 0
    override fun update(uri: Uri, values: ContentValues?, s: String?, a: Array<String>?) = 0

    companion object {
        const val AUTHORITY = "io.cortexkit.alfonso.voice.test.other"
        const val PROCESS = "process"
    }
}
