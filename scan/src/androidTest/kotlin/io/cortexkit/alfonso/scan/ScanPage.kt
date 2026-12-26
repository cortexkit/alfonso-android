package io.cortexkit.alfonso.scan

import android.app.Activity
import android.os.Bundle
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.atomic.AtomicInteger

/** A page with nothing but the scanner. Like a real page, it only starts it, and tells it nothing when it goes. */
class ScanPage : Activity(), Scanner.Listener {
    lateinit var scanner: Scanner

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        scanner = Scanner(this, this)
        scanner.onPicture = { pictures += it }
        setContentView(scanner.view)
        scanner.start()
        page = this
    }

    override fun onText(text: String) {
        texts += text
    }

    override fun onState(state: ScannerState) {
        states += state
    }

    override fun onRequestPermissionsResult(request: Int, permissions: Array<String>, results: IntArray) {
        if (request == CameraPermission.REQUEST) answers.incrementAndGet()
    }

    companion object {
        val answers = AtomicInteger()
        @Volatile var page: ScanPage? = null
        val states = CopyOnWriteArrayList<ScannerState>()
        val texts = CopyOnWriteArrayList<String>()
        val pictures = CopyOnWriteArrayList<SearchedPicture>()
    }
}
